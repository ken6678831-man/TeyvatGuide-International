//! HoYoLAB 亚洲服登录。仅向主窗口提供已验证的角色，凭据可选择保存在 macOS 登录钥匙串。
//! @since Beta v0.14.2

use reqwest::{
  header::{COOKIE, HeaderValue},
  redirect::Policy,
};
use serde::Serialize;
use serde_json::Value;
use std::{collections::BTreeMap, time::Duration};
use tauri::{
  Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, webview::NewWindowResponse,
};
use tokio::sync::Mutex;
use url::Url;

/// 专用窗口不能复用通用脚本与导航命令。
pub const LOGIN_LABEL: &str = "hoyolab-login";
const HOME: &str = "https://www.hoyolab.com/";
const ROLES: &str =
  "https://api-account-os.hoyolab.com/binding/api/getUserGameRolesByLtoken?game_biz=hk4e_global";
const BAD_COOKIE: &str = "HoYoLAB Cookie 无效，请完成官网登录或重新粘贴 Cookie";
const BAD_RESPONSE: &str = "HoYoLAB 返回的角色数据格式异常";
const COOKIE_KEYS: &[&str] = &[
  "ltoken_v2",
  "ltuid_v2",
  "ltmid_v2",
  "account_id_v2",
  "account_mid_v2",
  "cookie_token_v2",
  "ltoken",
  "ltuid",
  "account_id",
  "cookie_token",
];

/// 已验证的亚洲服游戏角色。@since Beta v0.14.2
#[derive(Clone, Debug, Serialize)]
pub struct Role {
  uid: String,
  nickname: String,
  level: u64,
}

/// 内存中的登录状态，序号防止退出后旧请求重新写入。@since Beta v0.14.2
#[derive(Default)]
struct Login {
  generation: u64,
  header: String,
  roles: Vec<Role>,
}

/// 独立于国服账号及持久化存储的会话。@since Beta v0.14.2
#[derive(Default)]
pub struct Session(Mutex<Login>);

/// 仅接受本地主窗口发起的操作。@since Beta v0.14.2
fn main_only(window: &WebviewWindow) -> Result<(), String> {
  if window.label() != "TeyvatGuide" {
    return Err("只允许从主窗口操作".into());
  }
  Ok(())
}

/// 仅允许 HTTPS 官方页面及官方账号登录框。@since Beta v0.14.2
fn allowed_navigation(url: &Url) -> bool {
  url.scheme() == "https"
    && url.port_or_known_default() == Some(443)
    && url.username().is_empty()
    && url.password().is_none()
    && url.host_str().is_some_and(|host| {
      ["hoyolab.com", "hoyoverse.com"]
        .iter()
        .any(|base| host == *base || host.ends_with(&format!(".{base}")))
    })
}

/// 打开独立无痕窗口，重复操作只聚焦现有窗口。@since Beta v0.14.2
#[tauri::command]
pub async fn hoyo_open(window: WebviewWindow) -> Result<(), String> {
  main_only(&window)?;
  crate::commands::with_window_label_lock(LOGIN_LABEL, || {
    if let Some(login) = window.get_webview_window(LOGIN_LABEL) {
      login.unminimize().map_err(|_| "无法还原登录窗口")?;
      return login.set_focus().map_err(|_| "无法切换到登录窗口".into());
    }
    let url = Url::parse(HOME).map_err(|_| "登录地址无效")?;
    WebviewWindowBuilder::new(window.app_handle(), LOGIN_LABEL, WebviewUrl::External(url))
      .incognito(true)
      .devtools(false)
      .title("HoYoLAB 官方登录 · 登录成功后请返回 TG International 确认")
      .inner_size(1080., 760.)
      .center()
      .on_navigation(allowed_navigation)
      .on_new_window(|_, _| NewWindowResponse::Deny)
      .build()
      .map_err(|_| "无法打开 HoYoLAB 登录窗口")?;
    Ok(())
  })
  .await
}

/// 拒绝不属于 HoYoLAB 的 Cookie，避免混用账户站点凭据。@since Beta v0.14.2
fn cookie_domain(domain: Option<&str>) -> bool {
  matches!(domain.map(|s| s.trim_start_matches('.')), Some("hoyolab.com" | "www.hoyolab.com"))
}

/// 只在用户确认时读取专用窗口。macOS Wry 对父域和 www 域分别做精确匹配。@since Beta v0.14.2
fn read_login(window: &WebviewWindow) -> Result<String, String> {
  let login =
    window.get_webview_window(LOGIN_LABEL).ok_or("请先打开 HoYoLAB 并保持登录窗口开启")?;
  let mut fields = Vec::new();
  for origin in ["https://hoyolab.com/", HOME] {
    let cookies = login
      .cookies_for_url(Url::parse(origin).map_err(|_| "登录地址无效")?)
      .map_err(|_| "登录窗口尚未就绪，请稍后再试")?;
    for c in cookies {
      if cookie_domain(c.domain()) && COOKIE_KEYS.contains(&c.name()) && !c.value().is_empty() {
        fields.push(format!("{}={}", c.name(), c.value()));
      }
    }
  }
  normalize(&fields.join("; "))
}

/// 仅保留国际服接口使用的字段，拒绝控制字符、冲突值及缺少绑定身份的输入。@since Beta v0.14.2
fn normalize(raw: &str) -> Result<String, String> {
  if raw.len() > 32768 || raw.chars().any(char::is_control) {
    return Err(BAD_COOKIE.into());
  }
  let raw = raw.trim();
  let raw = raw.strip_prefix("Cookie:").or_else(|| raw.strip_prefix("cookie:")).unwrap_or(raw);
  let mut fields = BTreeMap::new();
  for part in raw.split(';') {
    let Some((key, val)) = part.trim().split_once('=') else { continue };
    if !COOKIE_KEYS.contains(&key) || val.is_empty() {
      continue;
    }
    if !val.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b',' | b'"' | b'\\'))
      || fields.insert(key, val).is_some_and(|old| old != val)
    {
      return Err(BAD_COOKIE.into());
    }
  }
  let mut found = false;
  for suffix in ["_v2", ""] {
    if !fields.contains_key(format!("ltoken{suffix}").as_str()) {
      continue;
    }
    let uid = fields
      .get(format!("ltuid{suffix}").as_str())
      .or_else(|| fields.get(format!("account_id{suffix}").as_str()));
    if uid.is_some_and(|id| id.bytes().all(|b| b.is_ascii_digit())) {
      found = true;
    }
  }
  if !found {
    return Err(BAD_COOKIE.into());
  }
  Ok(fields.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; "))
}

/// 检查业务码与亚洲服绑定关系，避免回传服务端错误原文。@since Beta v0.14.2
fn parse_roles(response: &Value) -> Result<Vec<Role>, String> {
  match response["retcode"].as_i64().ok_or(BAD_RESPONSE)? {
    0 => {}
    -100 | -101 => return Err("HoYoLAB 登录已过期，请重新登录".into()),
    code => return Err(format!("HoYoLAB 角色校验失败（{code}），请在官网完成验证后再试")),
  }
  let mut roles = Vec::new();
  for role in response["data"]["list"].as_array().ok_or(BAD_RESPONSE)? {
    if role["region"].as_str().ok_or(BAD_RESPONSE)? != "os_asia"
      || role.get("game_biz").is_some_and(|biz| biz != "hk4e_global")
    {
      continue;
    }
    let uid = role["game_uid"].as_str().ok_or(BAD_RESPONSE)?;
    if !(9..=10).contains(&uid.len()) || !uid.bytes().all(|b| b.is_ascii_digit()) {
      return Err(BAD_RESPONSE.into());
    }
    roles.push(Role {
      uid: uid.into(),
      nickname: role["nickname"].as_str().ok_or(BAD_RESPONSE)?.into(),
      level: role["level"]
        .as_u64()
        .or_else(|| role["level"].as_str()?.parse().ok())
        .ok_or(BAD_RESPONSE)?,
    });
  }
  if roles.is_empty() {
    return Err("该 HoYoLAB 账号未绑定原神亚洲服角色".into());
  }
  Ok(roles)
}

#[cfg(target_os = "macos")]
use security_framework::passwords::{
  delete_generic_password, get_generic_password, set_generic_password,
};
const SERVICE: &str = "local.tg.international.hoyolab";
const ACCOUNT: &str = "Asia";
const LOCKED: &str = "无法访问登录钥匙串，请允许访问或取消保持登录";

/// 可选持久化，仅使用当前用户的系统钥匙串。 @since Beta v0.14.2
fn save_login(header: &str) -> Result<(), String> {
  #[cfg(target_os = "macos")]
  return set_generic_password(SERVICE, ACCOUNT, header.as_bytes()).map_err(|_| LOCKED.into());
  #[cfg(not(target_os = "macos"))]
  Err("仅 macOS 支持保持登录".into())
}

/// 缺少凭据视作首次运行，拒绝访问与未登录分别提示。 @since Beta v0.14.2
fn saved_login() -> Result<Option<String>, String> {
  #[cfg(target_os = "macos")]
  match get_generic_password(SERVICE, ACCOUNT) {
    Ok(bytes) => return normalize(std::str::from_utf8(&bytes).map_err(|_| BAD_COOKIE)?).map(Some),
    Err(e) if e.code() != -25300 => return Err(LOCKED.into()),
    _ => {}
  }
  Ok(None)
}

/// 退出时抹除保存的登录项。 @since Beta v0.14.2
fn forget_login() -> Result<(), String> {
  #[cfg(target_os = "macos")]
  if let Err(e) = delete_generic_password(SERVICE, ACCOUNT) {
    if e.code() != -25300 {
      return Err("钥匙串清除失败，请允许访问后再次退出".into());
    }
  }
  Ok(())
}

/// 每次启动重新校验绑定，过期会话不能访问数据。 @since Beta v0.14.2
async fn validate(header: &str) -> Result<Vec<Role>, String> {
  let mut value = HeaderValue::from_str(header).map_err(|_| BAD_COOKIE)?;
  value.set_sensitive(true);
  let response = reqwest::Client::builder()
    .redirect(Policy::none())
    .timeout(Duration::from_secs(20))
    .build()
    .map_err(|_| "无法初始化 HoYoLAB 请求")?
    .get(ROLES)
    .header(COOKIE, value)
    .header("Referer", HOME)
    .header("x-rpc-language", "zh-cn")
    .send()
    .await
    .and_then(|r| r.error_for_status())
    .map_err(|_| "连接 HoYoLAB 失败，请检查网络后重试")?
    .json::<Value>()
    .await
    .map_err(|_| BAD_RESPONSE)?;
  parse_roles(&response)
}

/// 验证网页登录或手动 Cookie，成功后只返回角色摘要。@since Beta v0.14.2
#[tauri::command]
pub async fn hoyo_login(
  window: WebviewWindow,
  state: State<'_, Session>,
  cookie: Option<String>,
  remember: bool,
) -> Result<Vec<Role>, String> {
  main_only(&window)?;
  let generation = {
    let mut current = state.inner().0.lock().await;
    current.generation += 1;
    current.generation
  };
  let header = match cookie {
    Some(raw) => normalize(&raw)?,
    None => read_login(&window)?,
  };
  let roles = validate(&header).await?;
  let mut current = state.inner().0.lock().await;
  if generation != current.generation {
    return Err("登录请求已取消".into());
  }
  crate::commands::destroy_window_by_label(window.app_handle(), LOGIN_LABEL)
    .await
    .map_err(|_| "无法关闭登录窗口，请手动关闭后重试")?;
  if remember {
    save_login(&header)?;
  } else {
    forget_login()?;
  }
  current.header = header;
  current.roles = roles.clone();
  Ok(roles)
}

/// 返回当前进程内已验证角色，无登录时返回空列表。@since Beta v0.14.2
#[tauri::command]
pub async fn hoyo_status(
  window: WebviewWindow,
  state: State<'_, Session>,
) -> Result<Vec<Role>, String> {
  main_only(&window)?;
  let mut current = state.inner().0.lock().await;
  if current.roles.is_empty()
    && let Some(header) = saved_login()?
  {
    let roles = validate(&header).await?;
    current.header = header;
    current.roles = roles;
  }
  Ok(current.roles.clone())
}

/// 退出会话，同时取消正在验证的请求并销毁登录窗口。@since Beta v0.14.2
#[tauri::command]
pub async fn hoyo_logout(window: WebviewWindow, state: State<'_, Session>) -> Result<(), String> {
  main_only(&window)?;
  {
    let mut current = state.inner().0.lock().await;
    forget_login()?;
    *current = Login { generation: current.generation + 1, ..Login::default() };
  }
  crate::commands::destroy_window_by_label(window.app_handle(), LOGIN_LABEL)
    .await
    .map_err(|_| "请手动关闭登录窗口".into())
}

/// 仅供 Rust 固定接口使用，严禁注册为 IPC 命令。@since Beta v0.14.2
pub async fn credentials(
  window: &WebviewWindow,
  state: &Session,
  uid: &str,
) -> Result<String, String> {
  main_only(window)?;
  let current = state.0.lock().await;
  if !current.roles.iter().any(|r| r.uid == uid) {
    return Err("请先登录绑定该亚洲服角色的 HoYoLAB 账号".into());
  }
  Ok(current.header.clone())
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  /// 检查域边界及协议。@since Beta v0.14.2
  #[test]
  fn domains() {
    assert!(cookie_domain(Some(".hoyolab.com")));
    assert!(cookie_domain(Some("www.hoyolab.com")));
    assert!(!cookie_domain(Some("account.hoyoverse.com")));
    assert!(!cookie_domain(None));
    assert!(allowed_navigation(&Url::parse(HOME).unwrap()));
    for url in [
      "http://hoyolab.com/",
      "https://fakehoyolab.com/",
      "https://hoyolab.com.invalid/",
      "https://hoyolab.com:444/",
    ] {
      assert!(!allowed_navigation(&Url::parse(url).unwrap()));
    }
  }

  #[cfg(target_os = "macos")]
  #[test]
  fn keychain_roundtrip() {
    let key = uuid::Uuid::new_v4().to_string();
    let sample = b"non-secret-test";
    set_generic_password("local.tg.international.test", &key, sample).unwrap();
    let read = get_generic_password("local.tg.international.test", &key);
    delete_generic_password("local.tg.international.test", &key).unwrap();
    assert_eq!(read.unwrap(), sample);
    assert_eq!(
      get_generic_password("local.tg.international.test", &key).unwrap_err().code(),
      -25300
    );
  }
  /// 使用占位字符验证白名单与异常输入。@since Beta v0.14.2
  #[test]
  fn cookies() {
    let raw = "ltuid_v2=1; ltoken_v2=x==";
    let accepted = normalize(&format!("Cookie: {raw}; ignored=1; stoken=x")).unwrap();
    assert_eq!(accepted, "ltoken_v2=x==; ltuid_v2=1");
    assert!(normalize(&format!("{raw}; ltuid_v2=2")).is_err());
    assert!(normalize(&format!("{raw}\r\nX: value")).is_err());
    assert!(normalize("ltuid_v2=1").is_err());
    assert!(normalize("ltuid=1; ltoken=x").is_ok());
  }

  /// 测试多区筛选、业务错误和缺失字段。@since Beta v0.14.2
  #[test]
  fn bindings() {
    let role = json!({"region":"os_asia","game_uid":"800000001","nickname":"旅行者","level":"50"});
    let mut reply = json!({"retcode":0,"data":{"list":[role,{"region":"os_euro"}]}});
    let parsed = parse_roles(&reply).unwrap();
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].level, 50);
    reply["data"]["list"][0]["region"] = json!("os_usa");
    assert!(parse_roles(&reply).is_err());
    assert!(
      parse_roles(&json!({"retcode":-100,"message":"private"}))
        .unwrap_err()
        .find("private")
        .is_none()
    );
    assert!(parse_roles(&json!({"retcode":0,"data":{"list":{}}})).is_err());
  }
}
