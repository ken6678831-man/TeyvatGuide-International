//! HoYoLAB 亚洲服登录。仅向主窗口提供已验证的角色，凭据可选择保存在 macOS 登录钥匙串。
//! @since Beta v0.14.2

use reqwest::{
  header::{COOKIE, HeaderValue},
  redirect::Policy,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, time::Duration};
use tauri::{
  Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, webview::NewWindowResponse,
};
use tokio::sync::Mutex;
use url::Url;

/// 专用窗口不能复用通用脚本与导航命令。
pub const LOGIN_LABEL: &str = "hoyolab-login";
pub const WISH_LABEL: &str = "asia-wish-login";
pub const WISH_REQUIRED: &str = "当前会话缺少祈愿授权，请点击复制祈愿链接完成单独授权";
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
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Role {
  uid: String,
  nickname: String,
  level: u64,
}

/// 内存中的登录状态，序号防止退出后旧请求重新写入。@since Beta v0.14.2
#[derive(Default)]
struct Login {
  generation: u64,
  slot: Option<String>,
  header: String,
  wish_session: Option<String>,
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
#[cfg(not(test))]
fn service() -> &'static str {
  "local.tg.international.hoyolab"
}
#[cfg(test)]
fn service() -> &'static str {
  static TEST_SERVICE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
  TEST_SERVICE.get_or_init(|| format!("local.tg.international.test.{}", uuid::Uuid::new_v4()))
}
const ACCOUNT: &str = "Asia";
const LOCKED: &str = "无法访问登录钥匙串，请允许访问或取消保持登录";

/// 目录只含角色摘要和随机槽位，旧版 Asia 条目原地保留。 @since Beta v0.14.2
#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
  id: String,
  roles: Vec<Role>,
}
const INDEX: &str = "Asia.profiles.v1";
const DAMAGED: &str = "账号目录无法读取，已保留原有登录数据";

fn read_slot(id: &str) -> Result<Option<Vec<u8>>, String> {
  #[cfg(target_os = "macos")]
  match get_generic_password(service(), id) {
    Ok(bytes) => return Ok(Some(bytes)),
    Err(e) if e.code() != -25300 => return Err(LOCKED.into()),
    _ => {}
  }
  Ok(None)
}

fn store_slot(id: &str, bytes: &[u8]) -> Result<(), String> {
  #[cfg(target_os = "macos")]
  return set_generic_password(service(), id, bytes).map_err(|_| LOCKED.into());
  #[cfg(not(target_os = "macos"))]
  Err("仅 macOS 支持保持登录".into())
}
fn erase_slot(id: &str) -> Result<(), String> {
  #[cfg(target_os = "macos")]
  if let Err(e) = delete_generic_password(service(), id) {
    if e.code() != -25300 {
      return Err("钥匙串清除失败，请允许访问后重试".into());
    }
  }
  Ok(())
}
fn profiles() -> Result<Vec<Profile>, String> {
  if let Some(bytes) = read_slot(INDEX)? {
    let list: Vec<Profile> = serde_json::from_slice(&bytes).map_err(|_| DAMAGED)?;
    if list.iter().any(|p| p.id != ACCOUNT && uuid::Uuid::parse_str(&p.id).is_err()) {
      return Err(DAMAGED.into());
    }
    return Ok(list);
  }
  if read_slot(ACCOUNT)?.is_some() {
    return Ok(vec![Profile { id: ACCOUNT.into(), roles: vec![] }]);
  }
  Ok(vec![])
}
fn save_profiles(list: &[Profile]) -> Result<(), String> {
  store_slot(INDEX, &serde_json::to_vec(list).map_err(|_| DAMAGED)?)
}
fn saved_login(id: &str) -> Result<String, String> {
  let bytes = read_slot(id)?.ok_or("该账号需要重新登录")?;
  normalize(std::str::from_utf8(&bytes).map_err(|_| BAD_COOKIE)?)
}
fn owner(header: &str) -> Option<&str> {
  let pairs =
    header.split(';').filter_map(|p| p.trim().split_once('=')).collect::<BTreeMap<_, _>>();
  ["ltuid_v2", "account_id_v2", "ltuid", "account_id"]
    .iter()
    .find_map(|key| pairs.get(key).copied())
}
fn matching_slot(list: &[Profile], roles: &[Role]) -> Option<usize> {
  list.iter().position(|p| p.roles.iter().any(|a| roles.iter().any(|b| a.uid == b.uid)))
}
fn save_login(header: &str, roles: &[Role]) -> Result<String, String> {
  let mut list = profiles()?;
  let mut existing = matching_slot(&list, roles);
  if existing.is_none() {
    for (i, p) in list.iter().enumerate() {
      if p.roles.is_empty() && owner(&saved_login(&p.id)?) == owner(header) {
        existing = Some(i);
        break;
      }
    }
  }
  let id = existing.map(|i| list[i].id.clone()).unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
  let profile = Profile { id: id.clone(), roles: roles.to_vec() };
  if let Some(i) = existing {
    list[i] = profile;
  } else {
    list.push(profile);
  }
  store_slot(&id, header.as_bytes())?;
  if let Err(e) = save_profiles(&list) {
    if existing.is_none() {
      let _ = erase_slot(&id);
    }
    return Err(e);
  }
  Ok(id)
}
fn forget_login(id: &str) -> Result<(), String> {
  let mut list = profiles()?;
  let idx = list.iter().position(|a| a.id == id).ok_or("账号已移除")?;
  let old = list.remove(idx);
  save_profiles(&list)?;
  if let Err(e) = erase_slot(id) {
    list.insert(idx, old);
    save_profiles(&list)?;
    return Err(e);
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
  let slot = if remember { Some(save_login(&header, &roles)?) } else { None };
  *current = Login { generation, slot, header, roles: roles.clone(), wish_session: None };
  Ok(roles)
}

/// 仅向本地主窗口提供角色摘要。 @since Beta v0.14.2
#[tauri::command]
pub async fn hoyo_profiles(
  window: WebviewWindow,
  state: State<'_, Session>,
) -> Result<Vec<Profile>, String> {
  main_only(&window)?;
  let _guard = state.0.lock().await;
  profiles()
}

/// 切换前重新验证绑定，校验失败不替换当前登录。 @since Beta v0.14.2
async fn activate(
  current: &mut Login,
  mut list: Vec<Profile>,
  idx: usize,
  uid: Option<&str>,
) -> Result<Vec<Role>, String> {
  let id = list[idx].id.clone();
  let header = saved_login(&id)?;
  let roles = validate(&header).await?;
  if uid.is_some_and(|wanted| !roles.iter().any(|r| r.uid == wanted)) {
    return Err("该账号不再绑定所选角色，请重新登录".into());
  }
  if list[idx].roles.is_empty()
    || !list[idx]
      .roles
      .iter()
      .map(|r| (&r.uid, &r.nickname))
      .eq(roles.iter().map(|r| (&r.uid, &r.nickname)))
  {
    list[idx].roles = roles.clone();
    save_profiles(&list)?;
  }
  *current = Login {
    generation: current.generation + 1,
    slot: Some(id),
    header,
    roles: roles.clone(),
    wish_session: None,
  };
  Ok(roles)
}

#[tauri::command]
pub async fn hoyo_switch(
  window: WebviewWindow,
  state: State<'_, Session>,
  id: String,
  uid: Option<String>,
) -> Result<Vec<Role>, String> {
  main_only(&window)?;
  let mut session = state.0.lock().await;
  let list = profiles()?;
  let idx = list.iter().position(|p| p.id == id).ok_or("账号已移除")?;
  activate(&mut session, list, idx, uid.as_deref()).await
}

/// 不对未找到的指定角色自动切换其他账号。 @since Beta v0.14.2
#[tauri::command]
pub async fn hoyo_status(
  window: WebviewWindow,
  state: State<'_, Session>,
  preferred: Option<String>,
) -> Result<Vec<Role>, String> {
  main_only(&window)?;
  let mut current = state.0.lock().await;
  if !current.roles.is_empty() {
    return Ok(current.roles.clone());
  }
  let list = profiles()?;
  let idx = match preferred.as_deref() {
    Some(uid) => list
      .iter()
      .position(|p| p.roles.iter().any(|r| r.uid == uid))
      .or_else(|| list.iter().position(|p| p.roles.is_empty())),
    None => {
      if list.len() == 1 {
        Some(0)
      } else {
        None
      }
    }
  };
  if let Some(i) = idx {
    return activate(&mut current, list, i, preferred.as_deref()).await;
  }
  Ok(vec![])
}

#[tauri::command]
pub async fn hoyo_cancel(window: WebviewWindow, state: State<'_, Session>) -> Result<(), String> {
  main_only(&window)?;
  state.0.lock().await.generation += 1;
  crate::commands::destroy_window_by_label(window.app_handle(), LOGIN_LABEL)
    .await
    .map_err(|_| "请手动关闭登录窗口".into())
}

#[tauri::command]
pub async fn hoyo_remove(
  window: WebviewWindow,
  state: State<'_, Session>,
  id: String,
) -> Result<bool, String> {
  main_only(&window)?;
  let mut current = state.0.lock().await;
  forget_login(&id)?;
  if current.slot.as_ref() != Some(&id) {
    return Ok(false);
  }
  *current = Login { generation: current.generation + 1, ..Login::default() };
  Ok(true)
}

/// 仅移除当前账号，临时会话不改变已保存账号。 @since Beta v0.14.2
#[tauri::command]
pub async fn hoyo_logout(window: WebviewWindow, state: State<'_, Session>) -> Result<(), String> {
  main_only(&window)?;
  {
    let mut current = state.0.lock().await;
    if let Some(id) = &current.slot {
      forget_login(id)?;
    }
    *current = Login { generation: current.generation + 1, ..Login::default() };
  }
  wish_close(window.clone()).await?;
  hoyo_cancel(window, state).await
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

/// 单独的官方账号窗口，不影响角色会话。 @since Beta v0.14.2
#[tauri::command]
pub async fn wish_open(window: WebviewWindow) -> Result<(), String> {
  main_only(&window)?;
  crate::commands::with_window_label_lock(WISH_LABEL, || {
    if let Some(w) = window.get_webview_window(WISH_LABEL) {
      w.unminimize().map_err(|_| "无法还原账号授权窗口")?;
      return w.set_focus().map_err(|_| "无法显示账号授权窗口".into());
    }
    let url = Url::parse("https://account.hoyoverse.com/").map_err(|_| "账号地址无效")?;
    WebviewWindowBuilder::new(window.app_handle(), WISH_LABEL, WebviewUrl::External(url))
      .incognito(true)
      .devtools(false)
      .title("HoYoverse 账号授权 · 登录同一账号后，保持窗口打开并返回确认")
      .inner_size(1000., 740.)
      .center()
      .on_navigation(allowed_navigation)
      .on_new_window(|_, _| NewWindowResponse::Deny)
      .build()
      .map_err(|_| "无法打开账号授权窗口")?;
    Ok(())
  })
  .await
}

/// 关闭独立祈愿窗口。 @since Beta v0.14.2
#[tauri::command]
pub async fn wish_close(window: WebviewWindow) -> Result<(), String> {
  main_only(&window)?;
  crate::commands::destroy_window_by_label(window.app_handle(), WISH_LABEL)
    .await
    .map_err(|_| "请手动关闭账号授权窗口".into())
}

/// 仅允许同一账号的配套字段，不把角色查询凭据转发给祈愿接口。 @since Beta v0.14.2
fn wish_header(login: &str, source: &str) -> Result<String, String> {
  let parse = |s: &str| {
    s.split(';')
      .filter_map(|p| p.trim().split_once('='))
      .map(|(k, v)| (k.to_owned(), v.to_owned()))
      .collect::<BTreeMap<_, _>>()
  };
  let base = parse(login);
  let fields = parse(source);
  let owner = ["ltuid_v2", "account_id_v2", "ltuid", "account_id"]
    .iter()
    .find_map(|k| base.get(*k))
    .ok_or(WISH_REQUIRED)?;
  for suffix in ["_v2", ""] {
    let Some(token) = fields.get(&format!("cookie_token{suffix}")) else { continue };
    let Some(id) =
      fields.get(&format!("account_id{suffix}")).or_else(|| fields.get(&format!("ltuid{suffix}")))
    else {
      continue;
    };
    if id != owner {
      return Err("授权账号与当前 HoYoLAB 账号不同，请切换账号".into());
    }
    if token.is_empty() || !token.bytes().all(|v| v.is_ascii_graphic()) {
      continue;
    }
    let mut header = format!("account_id{suffix}={id}; cookie_token{suffix}={token}");
    if let Some(mid) = fields.get(&format!("account_mid{suffix}")) {
      header.push_str(&format!("; account_mid{suffix}={mid}"));
    }
    return Ok(header);
  }
  Err(WISH_REQUIRED.into())
}

/// 仅在用户确认授权后读取专用窗口中适用于官方接口的会话。 @since Beta v0.14.2
pub async fn wish_credentials(
  window: &WebviewWindow,
  state: &Session,
  ck: &str,
  confirm: bool,
) -> Result<String, String> {
  main_only(window)?;
  let mut current = state.0.lock().await;
  if current.header != ck {
    return Err("登录状态已变化，请重试".into());
  }
  if !confirm {
    return current.wish_session.clone().map(Ok).unwrap_or_else(|| wish_header(ck, ck));
  }
  let w = window.get_webview_window(WISH_LABEL).ok_or("请保持账号授权窗口打开")?;
  let mut pairs = BTreeMap::new();
  for host in ["hoyoverse.com", "api-account-os.hoyoverse.com"] {
    let url = Url::parse(&format!("https://{host}/binding/api/genAuthKeyByCookieToken"))
      .map_err(|_| "授权地址无效")?;
    for c in w.cookies_for_url(url).map_err(|_| "账号窗口未就绪")? {
      if !c.domain().is_some_and(|d| d.trim_start_matches('.') == host)
        || !matches!(
          c.name(),
          "account_id" | "account_id_v2" | "cookie_token" | "cookie_token_v2" | "account_mid_v2"
        )
        || c.value().is_empty()
      {
        continue;
      }
      if c.value().contains(';') || c.value().chars().any(char::is_control) {
        return Err("授权会话格式异常".into());
      }
      pairs.insert(c.name().to_owned(), c.value().to_owned());
    }
  }
  let source = pairs.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ");
  let header = wish_header(ck, &source).map_err(|e| {
    if e == WISH_REQUIRED {
      "官方账号页未提供有效授权，请确认登录完成".to_owned()
    } else {
      e
    }
  })?;
  current.wish_session = Some(header.clone());
  Ok(header)
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  /// 检查域边界及协议。@since Beta v0.14.2
  #[test]
  #[cfg(target_os = "macos")]
  fn multi_keychain() {
    let a = normalize("ltuid_v2=100; ltoken_v2=demo").unwrap();
    let b = normalize("ltuid_v2=200; ltoken_v2=sample").unwrap();
    let role = |uid: &str| Role { uid: uid.into(), nickname: "测试".into(), level: 1 };
    assert!(profiles().unwrap().is_empty());
    store_slot(ACCOUNT, a.as_bytes()).unwrap();
    assert_eq!(profiles().unwrap()[0].id, ACCOUNT);
    let second = save_login(&b, &[role("B")]).unwrap();
    assert_eq!(saved_login(ACCOUNT).unwrap(), a);
    assert_eq!(save_login(&a, &[role("A")]).unwrap(), ACCOUNT);
    assert_eq!(save_login(&b, &[role("B")]).unwrap(), second);
    assert_eq!(profiles().unwrap().len(), 2);
    assert!(forget_login("invalid").is_err());
    forget_login(&second).unwrap();
    assert!(read_slot(&second).unwrap().is_none());
    assert_eq!(saved_login(ACCOUNT).unwrap(), a);
    assert_eq!(profiles().unwrap().len(), 1);
    forget_login(ACCOUNT).unwrap();
    assert!(profiles().unwrap().is_empty());
    erase_slot(INDEX).unwrap();
  }
  #[test]
  fn profile_isolation() {
    let role = |uid: &str| Role { uid: uid.into(), nickname: "demo".into(), level: 1 };
    let list = vec![
      Profile { id: ACCOUNT.into(), roles: vec![role("A"), role("B")] },
      Profile { id: "slot2".into(), roles: vec![role("C")] },
    ];
    assert_eq!(matching_slot(&list, &[role("B")]), Some(0));
    assert_eq!(matching_slot(&list, &[role("C")]), Some(1));
    assert_eq!(matching_slot(&list, &[role("D")]), None);
    assert_eq!(owner("ltuid_v2=123; ltoken_v2=demo"), Some("123"));
    assert!(!serde_json::to_string(&list).unwrap().contains("header"));
  }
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
  fn wish_scope() {
    let base = "ltuid_v2=1; ltoken_v2=sample";
    assert!(wish_header(base, base).is_err());
    assert!(wish_header(base, "account_id_v2=2; cookie_token_v2=test").is_err());
    let result =
      wish_header(base, "account_id_v2=1; cookie_token_v2=test; ltoken_v2=ignored").unwrap();
    assert_eq!(result, "account_id_v2=1; cookie_token_v2=test");
    assert!(wish_header(base, "account_id=1; cookie_token_v2=test").is_err());
  }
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
