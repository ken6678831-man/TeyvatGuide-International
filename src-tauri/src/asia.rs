//! HoYoLAB 亚洲服战绩及祈愿。仅允许固定的官方 HTTPS 端点。
//! @since Beta v0.14.2

use crate::hoyo_auth::{Session, WISH_REQUIRED, credentials, wish_credentials};
use md5::{Digest, Md5};
use reqwest::{Client, RequestBuilder, redirect::Policy};
use serde_json::{Value, json};
use std::time::Duration;
use tauri::{State, WebviewWindow};

const RECORD: &str = "https://sg-public-api.hoyolab.com/event/game_record/genshin/api";
const WISH: &str = "https://public-operation-hk4e-sg.hoyoverse.com/gacha_info/api/getGachaLog";
const FORMAT: &str = "国际服返回格式变化，未覆盖本地数据";
const NETWORK: &str = "无法连接国际服，请检查网络后重试";

/// 独立请求客户端，不随重定向转发身份信息。 @since Beta v0.14.2
fn client() -> Result<Client, String> {
  const UA: &str = concat!(
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) ",
    "AppleWebKit/605.1.15 Version/18.0 Safari/605.1.15"
  );
  Client::builder()
    .redirect(Policy::none())
    .timeout(Duration::from_secs(28))
    .user_agent(UA)
    .build()
    .map_err(|_| NETWORK.into())
}

/// 解析业务状态，不转发服务端原文。 @since Beta v0.14.2
fn unpack(mut v: Value) -> Result<Value, String> {
  match v["retcode"].as_i64() {
    Some(0) if v["data"].is_object() => Ok(v["data"].take()),
    Some(-100 | 10001) => Err("授权已过期，请重新登录或更新祈愿链接".into()),
    Some(10102) => Err("请在 HoYoLAB 开启对应战绩或实时便笺权限".into()),
    Some(1034 | 10035) => Err("请在 HoYoLAB 官方网页完成验证后重试".into()),
    Some(code) if code != 0 => Err(format!("国际服请求未成功（{code}）")),
    _ => Err(FORMAT.into()),
  }
}

/// 丢弃可能包含请求网址的底层错误。 @since Beta v0.14.2
async fn request(req: RequestBuilder) -> Result<Value, String> {
  let r = req.send().await.map_err(|_| NETWORK)?;
  if !r.status().is_success() {
    return Err(format!("国际服 HTTP {}", r.status().as_u16()));
  }
  unpack(r.json().await.map_err(|_| FORMAT)?)
}

/// 国际服网页 DS 签名。 @since Beta v0.14.2
fn ds() -> String {
  let t = chrono::Utc::now().timestamp();
  let r: String =
    uuid::Uuid::new_v4().as_bytes().iter().take(6).map(|b| (b'a' + b % 26) as char).collect();
  let digest = Md5::digest(format!("salt=6s25p5ox5y14umn1p61aqyyvbvvl3lrt&t={t}&r={r}"));
  format!("{t},{r},{}", hex::encode(digest))
}

/// 固定高难战绩路由及赛季参数。 @since Beta v0.14.2
fn challenge_route(kind: &str) -> Option<(&'static str, &'static [(&'static str, &'static str)])> {
  match kind {
    "abyss1" => Some(("spiralAbyss", &[("schedule_type", "1")])),
    "abyss2" => Some(("spiralAbyss", &[("schedule_type", "2")])),
    "combat" => Some(("role_combat", &[("active", "1"), ("need_detail", "true")])),
    "challenge" => Some(("hard_challenge", &[("need_detail", "true")])),
    "master" => Some(("char_master", &[])),
    "popularity" => Some(("hard_challenge/popularity", &[])),
    _ => None,
  }
}

/// 请求亚洲服战绩。 @since Beta v0.14.2
async fn fetch(
  client: &Client,
  ck: &str,
  uid: &str,
  kind: &str,
  ids: &[u64],
) -> Result<Value, String> {
  let (endpoint, extra) = challenge_route(kind).unwrap_or((kind, &[]));
  let url = format!("{RECORD}/{endpoint}");
  let payload = json!({"server":"os_asia","role_id":uid});
  let req = match kind {
    "character/detail" => {
      client.post(url).json(&json!({"role_id":uid,"server":"os_asia","character_ids":ids}))
    }
    "character/list" => client.post(url).json(&payload),
    "index" | "dailyNote" => client.get(url).query(&[("server", "os_asia"), ("role_id", uid)]),
    k if challenge_route(k).is_some() => {
      client.get(url).query(&[("server", "os_asia"), ("role_id", uid)]).query(extra)
    }
    _ => return Err(FORMAT.into()),
  };
  request(
    req
      .header("Cookie", ck)
      .header("Referer", "https://act.hoyolab.com/")
      .header("Origin", "https://act.hoyolab.com")
      .header("x-rpc-app_version", "1.5.0")
      .header("x-rpc-client_type", "5")
      .header("x-rpc-language", "zh-cn")
      .header("x-rpc-lang", "zh-cn")
      .header("DS", ds()),
  )
  .await
}

/// 缺省可选数组。格式不兼容时拒绝写入。 @since Beta v0.14.2
fn arrays(v: &mut Value, fields: &[&str]) -> Result<(), String> {
  if !v.is_object() {
    return Err(FORMAT.into());
  }
  for k in fields {
    if v[*k].is_null() {
      v[*k] = json!([]);
    }
    if !v[*k].is_array() {
      return Err(FORMAT.into());
    }
  }
  Ok(())
}

/// 适配战绩地区展示和可选字段。 @since Beta v0.14.2
fn normalize_index(mut v: Value) -> Result<Value, String> {
  if !v["role"].is_object() || !v["stats"].is_object() {
    return Err(FORMAT.into());
  }
  arrays(&mut v, &["world_explorations", "avatars", "homes"])?;
  let mut fallback = vec![];
  for area in v["world_explorations"].as_array_mut().ok_or(FORMAT)? {
    arrays(area, &["offerings"])?;
    if area["parent_id"].as_u64().unwrap_or(0) == 0 {
      fallback.push(json!({"exploration_id":area["id"],"group":{"items":[]}}));
    }
  }
  if v["world_explore_display"].is_null() {
    v["world_explore_display"] = v["world_exploration_display"].take();
  }
  if v["world_explore_display"].is_null() {
    v["world_explore_display"] = Value::Array(fallback);
  }
  for group in v["world_explore_display"].as_array_mut().ok_or(FORMAT)? {
    if !group.is_object() {
      return Err(FORMAT.into());
    }
    if group["group"].is_null() {
      group["group"] = json!({});
    }
    arrays(&mut group["group"], &["items"])?;
    for item in group["group"]["items"].as_array_mut().ok_or(FORMAT)? {
      arrays(item, &["area_ids"])?;
    }
  }
  Ok(v)
}

/// 角色详情转换为原有 SQLite 角色表所需结构。 @since Beta v0.14.2
fn normalize_avatar(v: &mut Value) -> Result<(), String> {
  if !v["base"]["id"].is_u64()
    || !v["weapon"]["id"].is_u64()
    || !v["weapon"]["main_property"].is_object()
  {
    return Err(FORMAT.into());
  }
  arrays(
    v,
    &[
      "relics",
      "constellations",
      "skills",
      "costumes",
      "selected_properties",
      "base_properties",
      "extra_properties",
      "element_properties",
    ],
  )?;
  for relic in v["relics"].as_array_mut().ok_or(FORMAT)? {
    if !relic["main_property"].is_object() {
      return Err(FORMAT.into());
    }
    arrays(relic, &["sub_property_list"])?;
  }
  if v["recommend_relic_property"].is_null() {
    v["recommend_relic_property"] =
      json!({"has_set_recommend_prop":false,"custom_properties":null});
  }
  let rec = &mut v["recommend_relic_property"];
  if !rec.is_object() {
    return Err(FORMAT.into());
  }
  if rec["recommend_properties"].is_null() {
    rec["recommend_properties"] = json!({});
  }
  arrays(
    &mut rec["recommend_properties"],
    &[
      "sand_main_property_list",
      "goblet_main_property_list",
      "circlet_main_property_list",
      "sub_property_list",
    ],
  )?;
  Ok(())
}

/// 仅在所有角色分批同步完成后交给前端一次写入。 @since Beta v0.14.2
#[tauri::command]
pub async fn asia_data(
  window: WebviewWindow,
  state: State<'_, Session>,
  uid: String,
  kind: String,
) -> Result<Value, String> {
  let ck = credentials(&window, &state, &uid).await?;
  let c = client()?;
  match kind.as_str() {
    "index" => normalize_index(fetch(&c, &ck, &uid, "index", &[]).await?),
    "dailyNote" => {
      let mut v = fetch(&c, &ck, &uid, "dailyNote", &[]).await?;
      if !v["current_resin"].is_number() || !v["max_resin"].is_number() {
        return Err(FORMAT.into());
      }
      arrays(&mut v, &["expeditions"])?;
      Ok(v)
    }
    k if challenge_route(k).is_some() => fetch(&c, &ck, &uid, k, &[]).await,
    "characters" => {
      let list = fetch(&c, &ck, &uid, "character/list", &[]).await?;
      let ids: Vec<_> = list["list"]
        .as_array()
        .ok_or(FORMAT)?
        .iter()
        .map(|v| v["id"].as_u64().ok_or(FORMAT))
        .collect::<Result<_, _>>()?;
      if ids.is_empty() {
        return Err("角色列表为空，请检查 HoYoLAB 的角色展示权限".into());
      }
      let mut all = vec![];
      for chunk in ids.chunks(20) {
        let mut res = fetch(&c, &ck, &uid, "character/detail", chunk).await?;
        let mut pending = chunk.to_vec();
        for item in res["list"].as_array_mut().ok_or(FORMAT)? {
          normalize_avatar(item)?;
          let i =
            pending.iter().position(|id| Some(*id) == item["base"]["id"].as_u64()).ok_or(FORMAT)?;
          pending.swap_remove(i);
          all.push(item.take());
        }
        if !pending.is_empty() {
          return Err("角色详情不完整，已保留上次数据".into());
        }
      }
      Ok(Value::Array(all))
    }
    _ => Err(FORMAT.into()),
  }
}

/// 只提取官方历史链接中的参数，永不向用户提供的地址发请求。 @since Beta v0.14.2
fn wish_key(link: &str) -> Result<String, String> {
  let bad = "请使用原神国际服亚洲服务器的完整祈愿记录链接";
  let url = url::Url::parse(link.trim()).map_err(|_| bad)?;
  if url.scheme() != "https"
    || !url.domain().is_some_and(|d| d.ends_with(".hoyoverse.com") || d.ends_with(".hoyolab.com"))
  {
    return Err(bad.into());
  }
  let mut key = None;
  for (k, v) in url.query_pairs() {
    match k.as_ref() {
      "region" if v != "os_asia" => return Err(bad.into()),
      "game_biz" if v != "hk4e_global" => return Err(bad.into()),
      "authkey" if !v.is_empty() => key = Some(v.into_owned()),
      _ => {}
    }
  }
  key.ok_or_else(|| bad.into())
}

/// 校验祈愿归属和长整型记录编号，白名单输出 UIGF 字段。 @since Beta v0.14.2
fn wish_row(v: &Value, uid: &str) -> Result<Value, String> {
  if v["uid"] != uid {
    return Err("祈愿记录与当前亚洲服 UID 不匹配，未导入".into());
  }
  let id = v["id"].as_str().ok_or(FORMAT)?;
  let pool = v["gacha_type"].as_str().ok_or(FORMAT)?;
  if id.is_empty()
    || !id.bytes().all(|b| b.is_ascii_digit())
    || !v["name"].is_string()
    || !v["time"].is_string()
  {
    return Err(FORMAT.into());
  }
  Ok(
    json!({"id":id,"gacha_type":pool,"uigf_gacha_type":if pool=="400"{"301"}else{pool},"item_id":v["item_id"].as_str().unwrap_or(""),"count":v["count"],"time":v["time"],"name":v["name"],"item_type":v["item_type"],"rank_type":v["rank_type"]}),
  )
}

/// 授权过期与网络、验证及其他业务错误分开处理。 @since Beta v0.14.2
fn wish_response(v: Value) -> Result<Value, String> {
  if matches!(v["retcode"].as_i64(), Some(-100 | 10001)) {
    return Err(WISH_REQUIRED.into());
  }
  unpack(v)
}

/// 仅使用当前亚服会话申请祈愿授权。 @since Beta v0.14.2
async fn issue_wish_key(c: &Client, ck: &str, uid: &str) -> Result<String, String> {
  let body = json!({
    "game_uid": uid, "game_biz": "hk4e_global", "region": "os_asia",
    "auth_appid": "webview_gacha"
  });
  let endpoint = "https://api-account-os.hoyoverse.com/binding/api/genAuthKeyByCookieToken";
  let response =
    c.post(endpoint).header("Cookie", ck).json(&body).send().await.map_err(|_| NETWORK)?;
  if !response.status().is_success() {
    return Err(format!("祈愿授权 HTTP {}", response.status().as_u16()));
  }
  let res = wish_response(response.json().await.map_err(|_| FORMAT)?)?;
  let raw = res["authkey"].as_str().ok_or(FORMAT)?;
  let key = url::form_urlencoded::parse(format!("a={}", raw.replace('+', "%2B")).as_bytes())
    .next()
    .ok_or(FORMAT)?
    .1
    .into_owned();
  if key.trim().is_empty() {
    return Err(FORMAT.into());
  }
  Ok(key)
}

/// 同步和复制共用官方查询地址，参数仅编码一次。 @since Beta v0.14.2
fn wish_url(key: &str, pool: &str, end: &str) -> Result<url::Url, String> {
  let mut url = url::Url::parse(WISH).map_err(|_| FORMAT)?;
  url.query_pairs_mut().extend_pairs([
    ("authkey", key),
    ("authkey_ver", "1"),
    ("lang", "zh-cn"),
    ("game_biz", "hk4e_global"),
    ("region", "os_asia"),
    ("gacha_type", pool),
    ("real_gacha_type", pool),
    ("size", "20"),
    ("end_id", end),
  ]);
  Ok(url)
}

/// 仅在官方查询成功且当前会话未变化时写入系统剪贴板。 @since Beta v0.14.2
#[tauri::command]
pub async fn asia_copy_wish_link(
  window: WebviewWindow,
  state: State<'_, Session>,
  uid: String,
  confirm: bool,
) -> Result<(), String> {
  let ck = credentials(&window, &state, &uid).await?;
  let auth = wish_credentials(&window, &state, &ck, confirm).await?;
  let c = client()?;
  let key = issue_wish_key(&c, &auth, &uid).await?;
  let url = wish_url(&key, "301", "0")?;
  let data = request(c.get(url.clone())).await?;
  for item in data["list"].as_array().ok_or(FORMAT)? {
    if item["uid"] != uid {
      return Err("祈愿角色不匹配，未复制".into());
    }
  }
  if credentials(&window, &state, &uid).await? != ck {
    return Err("登录状态已变更，未复制".into());
  }
  #[cfg(target_os = "macos")]
  {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    window.clipboard().write_text(url.as_str().to_owned()).map_err(|_| "无法写入剪贴板".to_owned())
  }
  #[cfg(not(target_os = "macos"))]
  Err("仅支持 macOS".into())
}

/// 祈愿按池翻页，只在内存中短暂使用授权参数。 @since Beta v0.14.2
#[tauri::command]
pub async fn asia_wishes(
  window: WebviewWindow,
  state: State<'_, Session>,
  uid: String,
  link: Option<String>,
  latest: Option<std::collections::HashMap<String, String>>,
) -> Result<Vec<Value>, String> {
  let ck = credentials(&window, &state, &uid).await?;
  let c = client()?;
  let key = if let Some(link) = link {
    wish_key(&link)?
  } else {
    let auth = wish_credentials(&window, &state, &ck, false).await?;
    issue_wish_key(&c, &auth, &uid).await?
  };
  let mut rows = vec![];
  let mut seen = std::collections::HashSet::new();
  for pool in ["301", "400", "302", "200", "100", "500"] {
    let mut end = "0".to_string();
    for page in 0..500 {
      let data = request(c.get(wish_url(&key, pool, &end)?)).await?;
      let list = data["list"].as_array().ok_or(FORMAT)?;
      let mut reached = false;
      for v in list {
        let row = wish_row(v, &uid)?;
        if latest.as_ref().and_then(|m| m.get(pool)).is_some_and(|id| row["id"] == *id) {
          reached = true;
          break;
        }
        if seen.insert(row["id"].as_str().ok_or(FORMAT)?.to_string()) {
          rows.push(row);
        }
      }
      if reached || list.len() < 20 {
        break;
      }
      let last = list.last().and_then(|v| v["id"].as_str()).ok_or(FORMAT)?;
      if last == end || page == 499 {
        return Err("祈愿分页异常，未导入".into());
      }
      end = last.to_string();
      tokio::time::sleep(Duration::from_millis(350)).await;
    }
    tokio::time::sleep(Duration::from_millis(350)).await;
  }
  Ok(rows)
}

/// 兑换操作可能消耗一次性码，不自动重试。 @since Beta v0.14.2
const GIFT_URL: &str =
  "https://public-operation-hk4e.hoyoverse.com/common/apicdkey/api/webExchangeCdkey";
const GIFT_UNKNOWN: &str = "兑换结果未确认，请先查看游戏邮件再决定是否重试";
static REDEEM: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn valid_gift(code: &str) -> bool {
  (1..=128).contains(&code.chars().count())
    && code.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-'))
}

fn gift_result(value: Value) -> Result<&'static str, String> {
  match value["retcode"].as_i64() {
    Some(0) => Ok("success"),
    Some(-2017 | -2018) => Ok("claimed"),
    Some(-100 | 10001 | -1071 | -1033) => Ok("authorize"),
    Some(-2001) => Err("兑换码已过期".into()),
    Some(-2003 | -2004) => Err("兑换码无效，请核对输入".into()),
    Some(-2006) => Err("兑换码已达到使用上限".into()),
    Some(-2008) => Err("兑换码不适用于当前服务器".into()),
    Some(-2011 | -2021) => Err("冒险等阶未达到要求".into()),
    Some(-2014) => Err("兑换码尚未生效".into()),
    Some(-2016) => Err("兑换过于频繁，请稍后再试".into()),
    Some(1034 | -1035 | 10035) => Err("需要安全验证，请前往官方兑换页完成".into()),
    Some(n) => Err(format!("兑换未成功（业务码 {n}）")),
    None => Err(GIFT_UNKNOWN.into()),
  }
}

/// 使用已验证的亚服角色和同一账号的官方网页会话。 @since Beta v0.14.2
#[tauri::command]
pub async fn asia_redeem(
  window: WebviewWindow,
  state: State<'_, Session>,
  uid: String,
  code: String,
  confirm: bool,
) -> Result<&'static str, String> {
  let _guard = REDEEM.try_lock().map_err(|_| "已有兑换正在处理")?;
  if !valid_gift(&code) {
    return Err("请一次输入一个有效兑换码".into());
  }
  let ck = credentials(&window, &state, &uid).await?;
  let auth = match wish_credentials(&window, &state, &ck, confirm).await {
    Ok(header) => header,
    Err(e) if e == WISH_REQUIRED => return Ok("authorize"),
    Err(e) => return Err(e),
  };
  let mut cookie = reqwest::header::HeaderValue::from_str(&auth).map_err(|_| "授权格式异常")?;
  cookie.set_sensitive(true);
  let client = Client::builder()
    .timeout(Duration::from_secs(25))
    .redirect(Policy::none())
    .retry(reqwest::retry::never())
    .build()
    .map_err(|_| NETWORK)?;
  let query = [
    ("uid", uid.as_str()),
    ("region", "os_asia"),
    ("lang", "zh-cn"),
    ("cdkey", code.as_str()),
    ("game_biz", "hk4e_global"),
  ];
  if credentials(&window, &state, &uid).await? != ck {
    return Err("登录状态已变更，未提交兑换".into());
  }
  let response = client
    .get(GIFT_URL)
    .query(&query)
    .header(reqwest::header::COOKIE, cookie)
    .header("Origin", "https://genshin.hoyoverse.com")
    .header("Referer", "https://genshin.hoyoverse.com/")
    .send()
    .await
    .map_err(|_| GIFT_UNKNOWN)?;
  if !response.status().is_success() {
    return Err(GIFT_UNKNOWN.into());
  }
  gift_result(response.json().await.map_err(|_| GIFT_UNKNOWN)?)
}

/// 同一时刻只允许一个签到流程，避免启动与手动操作重复提交。
/// @since Beta v0.14.2
static CHECKIN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const DAILY: &str = "https://sg-hk4e-api.hoyolab.com/event/sol";
const ACT: &str = "e202102251931481";
const VERIFY: &str = "请前往 HoYoLAB 官方签到页面完成验证";

/// HoYoLAB 按账号签到，UID 仅用于本地会话校验。
/// @since Beta v0.14.2
fn daily_request(c: &Client, ck: &str, submit: bool) -> RequestBuilder {
  let req = if submit {
    c.post(format!("{DAILY}/sign")).json(&json!({"act_id":ACT,"lang":"zh-cn"}))
  } else {
    c.get(format!("{DAILY}/info"))
  };
  req
    .query(&[("act_id", ACT), ("lang", "zh-cn")])
    .header("Cookie", ck)
    .header("x-rpc-signgame", "hk4e")
    .header("Origin", "https://act.hoyolab.com")
    .header("Referer", "https://act.hoyolab.com/")
}

/// 业务码成功仍可能触发验证，禁止自动重试。
/// @since Beta v0.14.2
fn checkin_response(v: Value) -> Result<(), String> {
  if v["retcode"] == -5003 {
    return Ok(());
  }
  if matches!(v["retcode"].as_i64(), Some(1034 | 10035)) {
    return Err(VERIFY.into());
  }
  let data = unpack(v)?;
  for item in [&data, &data["gt_result"]] {
    if item["is_risk"] == true
      || item["risk_code"].as_i64().unwrap_or(0) != 0
      || item["gt"].as_str().is_some_and(|s| !s.is_empty())
    {
      return Err(VERIFY.into());
    }
  }
  Ok(())
}

/// 先检查今日状态，提交后再次从官方读取结果。
/// @since Beta v0.14.2
#[tauri::command]
pub async fn asia_checkin(
  window: WebviewWindow,
  state: State<'_, Session>,
  uid: String,
) -> Result<String, String> {
  let _guard = CHECKIN.try_lock().map_err(|_| "正在签到，请稍候")?;
  let ck = credentials(&window, &state, &uid).await?;
  let c = client()?;
  let info = request(daily_request(&c, &ck, false)).await?;
  match info["is_sign"].as_bool() {
    Some(true) => return Ok("今天已经签到".into()),
    Some(false) => {}
    None => return Err("无法确认今日状态，未提交签到".into()),
  }
  if credentials(&window, &state, &uid).await? != ck {
    return Err("登录状态已变更".into());
  }
  let response = daily_request(&c, &ck, true)
    .send()
    .await
    .map_err(|_| NETWORK)?
    .error_for_status()
    .map_err(|_| NETWORK)?
    .json()
    .await
    .map_err(|_| "签到响应异常")?;
  checkin_response(response)?;
  let after = request(daily_request(&c, &ck, false)).await?;
  if after["is_sign"] != true {
    return Err("签到尚未确认，请稍后查看 HoYoLAB".into());
  }
  Ok("今日签到成功".into())
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn gift_codes() {
    assert!(valid_gift("DEMO-code_1"));
    for bad in ["", "a b", "a&uid=b", "a/b", "a?b", "a\nb", &"a".repeat(129)] {
      assert!(!valid_gift(bad));
    }
    assert_eq!(gift_result(json!({"retcode":0})).unwrap(), "success");
    for n in [-2017, -2018] {
      assert_eq!(gift_result(json!({"retcode":n})).unwrap(), "claimed");
    }
    assert_eq!(gift_result(json!({"retcode":-100})).unwrap(), "authorize");
    for n in [-2001, -2003, -2016, 1034, -8877] {
      let message = gift_result(json!({"retcode":n,"message":"private"})).unwrap_err();
      assert!(!message.contains("private"));
    }
    assert!(gift_result(json!({"retcode":"0"})).is_err());
  }
  #[test]
  fn daily_status() {
    assert!(checkin_response(json!({"retcode":-5003})).is_ok());
    assert!(checkin_response(json!({"retcode":0,"data":{"risk_code":0}})).is_ok());
    assert!(checkin_response(json!({"retcode":0,"data":{"gt_result":{"is_risk":true}}})).is_err());
    assert!(checkin_response(json!({"retcode":-100})).is_err());
    assert!(checkin_response(json!({"retcode":0})).is_err());
  }
  #[test]
  fn challenge_params() {
    assert_eq!(challenge_route("abyss2").unwrap().1, [("schedule_type", "2")]);
    assert_eq!(challenge_route("combat").unwrap().0, "role_combat");
    assert_eq!(challenge_route("challenge").unwrap().0, "hard_challenge");
    assert!(challenge_route("untrusted").is_none());
  }
  #[test]
  fn error_boundary() {
    assert!(unpack(json!({"retcode":0,"data":{"ok":true}})).is_ok());
    assert!(unpack(json!({"retcode":0,"data":null})).is_err());
    assert!(!unpack(json!({"retcode":-100,"message":"echo"})).unwrap_err().contains("echo"));
  }
  #[test]
  fn record_shape() {
    let v = normalize_index(json!({"role":{},"stats":{},"world_explorations":[{"id":7}]})).unwrap();
    assert_eq!(v["world_explore_display"][0]["exploration_id"], 7);
    assert!(normalize_index(json!({"role":{},"stats":{},"homes":3})).is_err());
  }
  #[test]
  fn equipped_gear() {
    let mut v = json!({"base":{"id":12},"weapon":{"id":6,"main_property":{}},"relics":[{"main_property":{}}]});
    normalize_avatar(&mut v).unwrap();
    assert!(v["skills"].is_array());
    assert!(v["relics"][0]["sub_property_list"].is_array());
    assert!(normalize_avatar(&mut json!({"base":{}})).is_err());
  }
  #[test]
  fn wish_errors() {
    assert_eq!(wish_response(json!({"retcode":-100})).unwrap_err(), WISH_REQUIRED);
    assert!(wish_response(json!({"retcode":1034})).unwrap_err().contains("验证"));
    assert!(
      wish_response(json!({"retcode":-321,"message":"secret"})).unwrap_err().contains("-321")
    );
  }
  #[test]
  fn wish_link_round_trip() {
    let key = "sample+/=&%";
    let link = wish_url(key, "301", "0").unwrap();
    assert_eq!(link.as_str().split('?').next(), Some(WISH));
    assert_eq!(wish_key(link.as_str()).unwrap(), key);
    assert_eq!(link.query_pairs().count(), 9);
    assert!(!link.as_str().contains("cookie"));
  }
  #[test]
  fn wishes() {
    assert!(wish_key("https://hoyoverse.com.invalid/?authkey=x").is_err());
    assert!(wish_key("https://a.hoyoverse.com/?region=os_euro&authkey=x").is_err());
    let row = json!({"id":"99999999999999999999","name":"物品","gacha_type":"400","time":"2026-01-01 01:00:00","uid":"800000001"});
    assert!(wish_row(&row, "800000002").is_err());
    let v = wish_row(&row, "800000001").unwrap();
    assert_eq!(v["id"], row["id"]);
    assert_eq!(v["uigf_gacha_type"], "301");
  }
}
