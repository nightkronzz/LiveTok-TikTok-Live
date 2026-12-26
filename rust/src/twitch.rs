//! Conexión a Twitch.
//! - Sin cuenta: chat IRC anónimo (wss://irc-ws.chat.twitch.tv) → chat, bits, subs, subs regaladas, raids.
//! - Con la cuenta del canal vinculada (código de dispositivo, sin contraseña ni secreto): además puntos del canal
//!   y follows por EventSub (wss://eventsub.wss.twitch.tv/ws), y el bot puede escribir en el chat.
//! El token se guarda solo en este PC (twitch-auth.json en la carpeta de datos); nunca va a la nube.
use crate::platforms::{self as pf};
use crate::state::log;
use crate::util::*;
use futures_util::{SinkExt, StreamExt};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

const P: &str = "twitch";
/// Client ID público de la aplicación de LiveTok en Twitch (se puede cambiar en Ajustes → Twitch).
pub const DEFAULT_CLIENT_ID: &str = "";
const SCOPES: &str = "chat:read chat:edit channel:read:redemptions moderator:read:followers bits:read channel:read:subscriptions moderator:manage:banned_users moderator:manage:chat_messages";

struct T { seq: u64, tasks: Vec<tokio::task::JoinHandle<()>>, irc_tx: Option<tokio::sync::mpsc::UnboundedSender<String>>, channel: String,
           auth: Value, pending: Value, login_seq: u64, eventsub_redeems: bool }
static TW: Lazy<Mutex<T>> = Lazy::new(|| Mutex::new(T { seq: 0, tasks: vec![], irc_tx: None, channel: String::new(), auth: Value::Null, pending: Value::Null, login_seq: 0, eventsub_redeems: false }));
fn current(id: u64) -> bool { TW.lock().seq == id }

// ---------- cuenta (token guardado solo en local) ----------
fn auth_path() -> std::path::PathBuf { crate::store::data_dir().join("twitch-auth.json") }
pub fn load_auth() { if let Ok(s) = std::fs::read_to_string(auth_path()) { if let Ok(v) = serde_json::from_str::<Value>(&s) { TW.lock().auth = v; } } }
fn save_auth(v: &Value) { TW.lock().auth = v.clone(); let _ = std::fs::write(auth_path(), serde_json::to_string_pretty(v).unwrap_or_default()); }
pub fn client_id() -> String {
    let c = { let st = crate::state::ST.lock(); so(&st.cfg["settings"]["twitch"]["clientId"], "") };
    if c.trim().is_empty() { DEFAULT_CLIENT_ID.to_string() } else { c.trim().to_string() }
}
pub fn auth_view() -> Value {
    let (has, modera) = (!client_id().is_empty(), modera());
    let t = TW.lock();
    json!({ "modera": modera, "account": if truthy(&t.auth["login"]) { t.auth["login"].clone() } else { Value::Null }, "pending": t.pending.clone(), "hasClientId": has })
}
fn push_auth() { let s = pf::status(P); crate::server::on_platform_status(P, s); }

pub async fn login_start() -> anyhow::Result<Value> {
    let cid = client_id();
    if cid.is_empty() { anyhow::bail!("Falta el Client ID de Twitch (Ajustes → Twitch)"); }
    let r = http().post(permisos("device")).form(&[("client_id", cid.as_str()), ("scopes", SCOPES)]).send().await?;
    let j: Value = r.json().await?;
    if !truthy(&j["device_code"]) { anyhow::bail!("Twitch no dio el código: {}", so(&j["message"], "error desconocido")); }
    let id = { let mut t = TW.lock(); t.login_seq += 1; t.pending = json!({ "code": j["user_code"], "uri": j["verification_uri"], "expires": now_ms() + (n0(&j["expires_in"]) * 1000.0) as i64 }); t.login_seq };
    push_auth();
    let dc = js(&j["device_code"]); let every = nd(&j["interval"], 5.0) as u64;
    tokio::spawn(async move {
        let deadline = now_ms() + (n0(&j["expires_in"]).max(60.0) * 1000.0) as i64;
        while now_ms() < deadline && TW.lock().login_seq == id {
            tokio::time::sleep(Duration::from_secs(every.max(2))).await;
            let r = http().post(permisos("token")).form(&[("client_id", cid.as_str()), ("scopes", SCOPES), ("device_code", dc.as_str()), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code")]).send().await;
            let Ok(r) = r else { continue };
            let ok = r.status().is_success(); let v: Value = r.json().await.unwrap_or(Value::Null);
            if ok && truthy(&v["access_token"]) {
                match validate(&js(&v["access_token"])).await {
                    Ok(info) => {
                        save_auth(&json!({ "access_token": v["access_token"], "refresh_token": v["refresh_token"], "login": info["login"], "user_id": info["user_id"], "client_id": cid, "scopes": v["scope"] }));
                        TW.lock().pending = Value::Null; push_auth(); crate::respuestas::enciende(P);
                        log(format!("Twitch: cuenta vinculada ({})", js(&info["login"])));
                        // Si ya estaba conectado a un canal, se reconecta para activar puntos del canal y follows.
                        let ch = TW.lock().channel.clone();
                        if !ch.is_empty() { let _ = connect(&ch).await; }
                    }
                    Err(e) => log(format!("Twitch: {e}")),
                }
                return;
            }
            let m = js(&v["message"]);
            if m != "authorization_pending" && m != "slow_down" { log(format!("Twitch: no se vinculó la cuenta ({m})")); break; }
        }
        let mut t = TW.lock(); if t.login_seq == id { t.pending = Value::Null; } drop(t); push_auth();
    });
    Ok(auth_view())
}
pub fn logout() { { let mut t = TW.lock(); t.auth = Value::Null; t.pending = Value::Null; t.login_seq += 1; } let _ = std::fs::remove_file(auth_path()); push_auth(); crate::respuestas::avisa(); }

async fn validate(tok: &str) -> anyhow::Result<Value> {
    let r = http().get(permisos("validate")).header("Authorization", format!("OAuth {tok}")).send().await?;
    if r.status().as_u16() == 401 { anyhow::bail!("token caducado"); }
    Ok(r.json().await?)
}
/// Token válido (lo renueva si caducó). None = sin cuenta vinculada.
async fn token() -> Option<(String, Value)> {
    let a = TW.lock().auth.clone();
    if !truthy(&a["access_token"]) { return None; }
    if validate(&js(&a["access_token"])).await.is_ok() { return Some((js(&a["access_token"]), a)); }
    let cid = so(&a["client_id"], &client_id());
    let r = http().post(permisos("token")).form(&[("client_id", cid.as_str()), ("grant_type", "refresh_token"), ("refresh_token", js(&a["refresh_token"]).as_str())]).send().await.ok()?;
    let v: Value = r.json().await.ok()?;
    if !truthy(&v["access_token"]) { log("Twitch: la cuenta vinculada caducó; vuelve a vincularla"); logout(); return None; }
    let mut n = a.clone(); n["access_token"] = v["access_token"].clone(); if truthy(&v["refresh_token"]) { n["refresh_token"] = v["refresh_token"].clone(); }
    save_auth(&n);
    Some((js(&n["access_token"]), n))
}

/// Espectadores y hora de inicio (hace falta la cuenta vinculada: Twitch no lo da sin ella).
pub async fn poll_stream() {
    let ch = TW.lock().channel.clone();
    let a = TW.lock().auth.clone();
    if ch.is_empty() || !truthy(&a["access_token"]) { return; }
    let cid = so(&a["client_id"], &client_id());
    let Ok(r) = http().get("https://api.twitch.tv/helix/streams").query(&[("user_login", ch.as_str())]).header("Client-Id", cid)
        .header("Authorization", format!("Bearer {}", js(&a["access_token"]))).timeout(std::time::Duration::from_secs(12)).send().await else { return };
    if r.status().as_u16() == 401 { let _ = token().await; return; }
    let Ok(j) = r.json::<Value>().await else { return };
    let Some(d) = arr(&j["data"]).first().cloned() else { if j["data"].is_array() { if pf::status(P)["live"] != json!(false) { pf::set_live(P, false); } crate::vivo::clear(P); } return };
    if pf::status(P)["live"] != json!(true) { pf::set_live(P, true); }
    crate::vivo::set(P, iso_ms(&js(&d["started_at"])), Some(n0(&d["viewer_count"])));
}

// ---------- conexión ----------
pub async fn connect(channel: &str) -> anyhow::Result<Value> {
    disconnect(true).await;
    let ch = channel.trim().trim_start_matches('@').trim_start_matches("https://www.twitch.tv/").trim_start_matches("https://twitch.tv/").trim_end_matches('/').to_lowercase();
    if ch.is_empty() || !ch.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { anyhow::bail!("Escribe tu canal de Twitch (solo letras, números y _)"); }
    let id = { let mut t = TW.lock(); t.seq += 1; t.channel = ch.clone(); t.eventsub_redeems = false; t.seq };
    pf::set_status(P, "conectando", json!({ "channel": ch }));
    let tok = token().await;
    let irc = tokio::spawn(run_irc(id, ch.clone(), tok.clone()));
    let mut tasks = vec![irc];
    let mine = tok.as_ref().map_or(false, |(_, a)| js(&a["login"]) == ch);
    if mine { tasks.push(tokio::spawn(run_eventsub(id, ch.clone()))); }
    else if tok.is_some() { log("Twitch: la cuenta vinculada no es la de este canal; puntos del canal y seguidores solo funcionan en tu propio canal"); }
    TW.lock().tasks = tasks;
    Ok(json!({ "channel": ch, "extras": mine }))
}

pub async fn disconnect(silent: bool) {
    let tasks = { let mut t = TW.lock(); t.seq += 1; t.irc_tx = None; std::mem::take(&mut t.tasks) };
    for h in tasks { h.abort(); }
    if !silent { pf::set_status(P, "desconectado", json!({})); }
}

pub fn send_chat(text: &str) -> anyhow::Result<()> {
    let t = TW.lock();
    let Some(tx) = t.irc_tx.as_ref() else { anyhow::bail!("vincula tu cuenta y conéctate a tu canal") };
    let line: String = cut(text, 450).chars().map(|c| if c == '\r' || c == '\n' { ' ' } else { c }).collect();
    tx.send(format!("PRIVMSG #{} :{line}", t.channel)).map_err(|_| anyhow::anyhow!("el chat no está conectado"))
}

async fn run_irc(id: u64, ch: String, tok: Option<(String, Value)>) {
    let mut fails = 0u32;
    while current(id) {
        match irc_session(id, &ch, &tok).await { Ok(()) => fails = 0, Err(e) => { fails += 1; log(format!("Twitch: {e}")); } }
        if !current(id) { break; }
        TW.lock().irc_tx = None;
        pf::set_status(P, "reconectando", json!({ "channel": ch }));
        tokio::time::sleep(pf::backoff(fails)).await;
    }
}

async fn irc_session(id: u64, ch: &str, tok: &Option<(String, Value)>) -> anyhow::Result<()> {
    let (ws, _) = tokio::time::timeout(Duration::from_secs(20), tokio_tungstenite::connect_async(de_mentira().map_or("wss://irc-ws.chat.twitch.tv:443".into(), |b| b.replace("http", "ws")))).await
        .map_err(|_| anyhow::anyhow!("Tiempo de espera agotado con el chat de Twitch"))??;
    let (mut w, mut r) = ws.split();
    w.send(Message::text("CAP REQ :twitch.tv/tags twitch.tv/commands")).await?;
    let authed = match tok {
        Some((t, a)) if truthy(&a["login"]) => { w.send(Message::text(format!("PASS oauth:{t}"))).await?; w.send(Message::text(format!("NICK {}", js(&a["login"])))).await?; true }
        _ => { w.send(Message::text("PASS SCHMOOPIIE")).await?; w.send(Message::text(format!("NICK justinfan{}", 10000 + rand_idx(80000)))).await?; false }
    };
    w.send(Message::text(format!("JOIN #{ch}"))).await?;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let mut joined = false;
    let mut ping = tokio::time::interval(Duration::from_secs(60)); ping.tick().await;
    let mut last = std::time::Instant::now();
    loop {
        tokio::select! {
            out = rx.recv() => { if let Some(l) = out { w.send(Message::text(l)).await?; } }
            _ = ping.tick() => {
                if !current(id) { let _ = w.send(Message::Close(None)).await; return Ok(()); }
                if last.elapsed() > Duration::from_secs(400) { anyhow::bail!("el chat de Twitch dejó de responder"); }
                w.send(Message::text("PING :tmi.twitch.tv")).await?;
            }
            m = r.next() => {
                let txt = match m {
                    Some(Ok(Message::Text(t))) => t.to_string(),
                    Some(Ok(Message::Close(_))) | None => anyhow::bail!("Twitch cerró la conexión del chat"),
                    Some(Err(e)) => anyhow::bail!("conexión perdida: {e}"),
                    _ => continue,
                };
                last = std::time::Instant::now();
                for line in txt.split("\r\n").filter(|l| !l.is_empty()) {
                    let m = parse(line);
                    match m.cmd.as_str() {
                        "PING" => { w.send(Message::text(format!("PONG :{}", m.trailing))).await?; }
                        "NOTICE" if m.trailing.contains("authentication failed") || m.trailing.contains("Improperly formatted auth") => anyhow::bail!("Twitch rechazó la cuenta vinculada; vuelve a vincularla"),
                        "RECONNECT" => anyhow::bail!("Twitch pidió reconectar"),
                        // Alguien moderó desde Twitch: lo borrado se quita también de LiveTok.
                        "CLEARMSG" => crate::moderar::borra(m.tags.get("target-msg-id").map(|s| s.as_str()).unwrap_or(""), ""),
                        "CLEARCHAT" if !m.trailing.is_empty() => crate::moderar::borra("", &format!("{P}:{}", m.trailing.to_lowercase())),
                        "ROOMSTATE" | "366" if !joined => {
                            joined = true;
                            if authed { TW.lock().irc_tx = Some(tx.clone()); }
                            pf::set_status(P, "conectado", json!({ "channel": ch, "canChat": authed }));
                        }
                        _ => { let es = TW.lock().eventsub_redeems; if let Some(ev) = normalize(&m, es) { pf::emit(P, ev); } }
                    }
                }
            }
        }
    }
}

// ---------- IRC ----------
#[derive(Default, Debug)]
pub struct Irc { pub tags: HashMap<String, String>, pub nick: String, pub cmd: String, pub params: Vec<String>, pub trailing: String }
fn unescape(s: &str) -> String {
    let mut o = String::new(); let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' { match it.next() { Some('s') => o.push(' '), Some(':') => o.push(';'), Some('\\') => o.push('\\'), Some('r') => o.push('\r'), Some('n') => o.push('\n'), Some(x) => o.push(x), None => {} } } else { o.push(c) }
    }
    o
}
pub fn parse(line: &str) -> Irc {
    let mut m = Irc::default(); let mut rest = line;
    if let Some(r) = rest.strip_prefix('@') {
        let (t, r2) = r.split_once(' ').unwrap_or((r, ""));
        for kv in t.split(';') { let (k, v) = kv.split_once('=').unwrap_or((kv, "")); m.tags.insert(k.into(), unescape(v)); }
        rest = r2;
    }
    if let Some(r) = rest.strip_prefix(':') { let (p, r2) = r.split_once(' ').unwrap_or((r, "")); m.nick = p.split('!').next().unwrap_or("").into(); rest = r2; }
    let (head, trailing) = match rest.split_once(" :") { Some((h, t)) => (h, t), None => (rest, "") };
    let mut parts = head.split_whitespace();
    m.cmd = parts.next().unwrap_or("").into();
    m.params = parts.map(String::from).collect();
    m.trailing = trailing.into();
    m
}

static CHEER: Lazy<regex::Regex> = Lazy::new(|| regex::Regex::new(r"(?i)(^|\s)(cheer|biblethump|cheerwhal|corgo|uni|showlove|party|seemsgood|pride|kappa|frankerz|heyguys|dansgame|elegiggle|trihard|kreygasm|4head|swiftrage|notlikethis|failfish|vohiyo|pjsalt|mrdestructoid|bday|ripcheer|shamrock|streamlabs|muxy|holidaycheer|goal|anon|charity)\d+(\s|$)").unwrap());
fn cheer_img(bits: f64) -> String {
    let tier = if bits >= 10000.0 { 10000 } else if bits >= 5000.0 { 5000 } else if bits >= 1000.0 { 1000 } else if bits >= 100.0 { 100 } else { 1 };
    format!("https://d3aqoihi2n8ty8.cloudfront.net/actions/cheer/dark/animated/{tier}/4.gif")
}
fn irc_user(m: &Irc, login_tag: &str) -> Value {
    let login = m.tags.get(login_tag).cloned().filter(|s| !s.is_empty()).unwrap_or_else(|| m.nick.clone());
    let mut u = pf::user(P, &login, m.tags.get("display-name").map(|s| s.as_str()).unwrap_or(""), "");
    let b = m.tags.get("badges").cloned().unwrap_or_default();
    let has = |k: &str| b.split(',').any(|x| x.split('/').next() == Some(k));
    u["subscriber"] = json!(has("subscriber") || has("founder"));
    u["moderator"] = json!(has("moderator") || has("broadcaster"));
    if has("vip") { u["vip"] = json!(true); }
    if has("broadcaster") { u["owner"] = json!(true); }
    if has("sub-gifter") { u["gifter"] = json!(true); }
    // La insignia de sub lleva el nivel en los miles: 12 = nivel 1, 2012 = nivel 2, 3012 = nivel 3.
    let ver = b.split(',').find_map(|x| x.strip_prefix("subscriber/")).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    if truthy(&u["subscriber"]) { u["subTier"] = json!((ver / 1000).clamp(1, 3)); }
    if let Some(id) = m.tags.get("user-id").filter(|s| !s.is_empty()) { u["uid"] = json!(id); }
    u
}

/// ¿Sigue este usuario al canal? Solo con la cuenta del canal vinculada. Err = Twitch no dejó consultarlo.
pub async fn follows(u: &Value) -> anyhow::Result<bool> {
    let (a, ch) = { let t = TW.lock(); (t.auth.clone(), t.channel.clone()) };
    if !truthy(&a["access_token"]) || js(&a["login"]) != ch { anyhow::bail!("vincula tu cuenta de Twitch para saber quién te sigue"); }
    if !truthy(&u["uid"]) { anyhow::bail!("falta el número de usuario"); }
    let r = http().get("https://api.twitch.tv/helix/channels/followers").query(&[("broadcaster_id", js(&a["user_id"])), ("user_id", js(&u["uid"]))]).header("Client-Id", so(&a["client_id"], &client_id()))
        .header("Authorization", format!("Bearer {}", js(&a["access_token"]))).timeout(Duration::from_secs(12)).send().await?;
    if r.status().as_u16() == 401 { let _ = token().await; }
    if r.status().as_u16() != 200 { anyhow::bail!("Twitch respondió {}", r.status().as_u16()); }
    Ok(!arr(&r.json::<Value>().await?["data"]).is_empty())
}

// ---------- moderar (con la cuenta vinculada: la del canal o la de un moderador) ----------
/// La cuenta vinculada, con la que se puede escribir en el chat.
pub fn cuenta() -> Option<String> { let t = TW.lock(); if truthy(&t.auth["access_token"]) { Some(js(&t.auth["login"])) } else { None } }
/// «si», «permiso» (la cuenta se vinculó antes de que se pidiera el permiso) o «no» (sin cuenta).
pub fn modera() -> &'static str {
    let t = TW.lock();
    if !truthy(&t.auth["access_token"]) { return "no"; }
    let tiene = |s: &str| arr(&t.auth["scopes"]).iter().any(|x| js(x) == s);
    if tiene("moderator:manage:banned_users") && tiene("moderator:manage:chat_messages") { "si" } else { "permiso" }
}
/// En las pruebas se puede usar un Twitch de mentira en este PC.
fn de_mentira() -> Option<String> { if cfg!(feature = "prueba") { std::env::var("LIVETOK_TWITCH").ok() } else { None } }
fn api(ruta: &str) -> String { format!("{}/{ruta}", de_mentira().unwrap_or_else(|| "https://api.twitch.tv/helix".into())) }
fn permisos(ruta: &str) -> String { format!("{}/oauth2/{ruta}", de_mentira().unwrap_or_else(|| "https://id.twitch.tv".into())) }
async fn helix(metodo: reqwest::Method, ruta: &str, q: &[(&str, &str)], cuerpo: Option<Value>) -> anyhow::Result<Value> {
    let mut a = TW.lock().auth.clone();
    for intento in 0..2 {
        let mut r = http().request(metodo.clone(), api(ruta)).query(q).header("Client-Id", so(&a["client_id"], &client_id())).bearer_auth(js(&a["access_token"])).timeout(Duration::from_secs(12));
        if let Some(c) = &cuerpo { r = r.json(c); }
        let r = r.send().await.map_err(|_| anyhow::anyhow!("no hay conexión con Twitch"))?;
        let n = r.status().as_u16(); let v: Value = r.json().await.unwrap_or(Value::Null);
        if n == 401 && intento == 0 { match token().await { Some((_, nueva)) => { a = nueva; continue; } None => anyhow::bail!("vuelve a vincular tu cuenta") } }
        if n < 300 { return Ok(v); }
        let m = js(&v["message"]).to_lowercase();
        // Ya estaba hecho: no es un fallo.
        if m.contains("already banned") || m.contains("is not banned") || (n == 404 && ruta == "moderation/chat") { return Ok(Value::Null); }
        if m.contains("may not be banned") || m.contains("cannot be banned") { anyhow::bail!("Twitch no deja sancionar a esa persona"); }
        if n == 401 || n == 403 { anyhow::bail!("tu cuenta no es moderadora de ese canal"); }
        anyhow::bail!("{}", so(&v["message"], &format!("respondió {n}")));
    }
    anyhow::bail!("vuelve a vincular tu cuenta")
}
async fn numero(login: &str) -> anyhow::Result<String> {
    let v = helix(reqwest::Method::GET, "users", &[("login", login)], None).await?;
    let id = so(&v["data"][0]["id"], ""); if id.is_empty() { anyhow::bail!("no se encontró a «{login}»"); } Ok(id)
}
/// (número del canal, número de quien modera)
async fn canal_y_yo() -> anyhow::Result<(String, String)> {
    let (a, ch) = { let t = TW.lock(); (t.auth.clone(), t.channel.clone()) }; let yo = js(&a["user_id"]);
    Ok((if ch.is_empty() || js(&a["login"]).to_lowercase() == ch { yo.clone() } else { numero(&ch).await? }, yo))
}
async fn uid_de(u: &Value) -> anyhow::Result<String> {
    if truthy(&u["uid"]) { return Ok(js(&u["uid"])); }
    numero(js(&u["id"]).trim_start_matches("twitch:")).await
}
/// Silencia unos segundos o, sin tiempo, expulsa del chat hasta que se le perdone.
pub async fn sanciona(u: &Value, segundos: Option<u64>) -> anyhow::Result<()> {
    let ((canal, yo), quien) = (canal_y_yo().await?, uid_de(u).await?);
    let mut d = json!({ "user_id": quien }); if let Some(s) = segundos { d["duration"] = json!(s); }
    helix(reqwest::Method::POST, "moderation/bans", &[("broadcaster_id", &canal), ("moderator_id", &yo)], Some(json!({ "data": d }))).await.map(|_| ())
}
pub async fn perdona(u: &Value) -> anyhow::Result<()> {
    let ((canal, yo), quien) = (canal_y_yo().await?, uid_de(u).await?);
    helix(reqwest::Method::DELETE, "moderation/bans", &[("broadcaster_id", &canal), ("moderator_id", &yo), ("user_id", &quien)], None).await.map(|_| ())
}
pub async fn borra(mid: &str) -> anyhow::Result<()> {
    if mid.starts_with("lt") { anyhow::bail!("ese mensaje no venía de Twitch"); }
    let (canal, yo) = canal_y_yo().await?;
    helix(reqwest::Method::DELETE, "moderation/chat", &[("broadcaster_id", &canal), ("moderator_id", &yo), ("message_id", mid)], None).await.map(|_| ())
}

/// Emotes de un mensaje («25:0-4,12-16/1902:6-10», contando letras): en qué letras va cada uno y su imagen.
fn emotes(tag: &str, texto: &str) -> Vec<Value> {
    let c: Vec<char> = texto.chars().collect(); let mide = |a: usize, b: usize| c[a..b].iter().map(|x| x.len_utf16()).sum::<usize>();
    let mut l: Vec<(usize, usize, &str)> = tag.split('/').filter_map(|e| e.split_once(':')).filter(|(id, _)| id.chars().all(|x| x.is_ascii_alphanumeric() || x == '_'))
        .flat_map(|(id, s)| s.split(',').filter_map(move |r| { let (a, b) = r.split_once('-')?; Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?, id)) })).filter(|(a, b, _)| a <= b && *b < c.len()).collect();
    l.sort(); l.truncate(20);
    l.into_iter().map(|(a, b, id)| json!({ "i": mide(0, a), "n": mide(a, b + 1), "img": format!("https://static-cdn.jtvnw.net/emoticons/v2/{id}/default/dark/2.0") })).collect()
}

/// Traduce una línea de IRC al evento de LiveTok (función pura).
pub fn normalize(m: &Irc, eventsub_redeems: bool) -> Option<Value> {
    match m.cmd.as_str() {
        "PRIVMSG" => {
            let u = irc_user(m, "login");
            let mut text = m.trailing.clone();
            if let Some(a) = text.strip_prefix("\u{1}ACTION ") { text = a.trim_end_matches('\u{1}').to_string(); }
            let bits: f64 = m.tags.get("bits").and_then(|b| b.parse().ok()).unwrap_or(0.0);
            if bits > 0.0 {
                let clean = CHEER.replace_all(&text, " ").split_whitespace().collect::<Vec<_>>().join(" ");
                return Some(json!({ "type": "gift", "user": u, "gift": { "id": "twitch:bits", "name": "Bits", "coins": jn(bits), "count": 1, "image": cheer_img(bits), "currency": "bits" }, "comment": clean }));
            }
            if let Some(rid) = m.tags.get("custom-reward-id").filter(|s| !s.is_empty()) {
                // Con EventSub activo la recompensa llega por allí (con nombre y coste); aquí se ignora para no duplicarla.
                if eventsub_redeems { return None; }
                return Some(json!({ "type": "redeem", "user": u, "reward": { "id": rid, "title": "", "cost": 0, "input": text }, "comment": text }));
            }
            let l = m.tags.get("emotes").map(|t| emotes(t, &text)).unwrap_or_default();
            let mut e = json!({ "type": "chat", "user": u, "comment": text, "mid": m.tags.get("id").cloned().unwrap_or_default() }); if !l.is_empty() { e["emotes"] = json!(l); }
            Some(e)
        }
        "USERNOTICE" => {
            let id = m.tags.get("msg-id").map(|s| s.as_str()).unwrap_or("");
            let p = |k: &str| m.tags.get(&format!("msg-param-{k}")).cloned().unwrap_or_default();
            let u = irc_user(m, "login");
            match id {
                "sub" | "resub" => Some(json!({ "type": "subscribe", "user": u, "months": p("cumulative-months").parse::<f64>().unwrap_or(1.0), "count": 1, "comment": m.trailing })),
                "submysterygift" => Some(json!({ "type": "subscribe", "user": u, "count": p("mass-gift-count").parse::<f64>().unwrap_or(1.0), "gifted": true })),
                // Las subs de un regalo múltiple ya se contaron en «submysterygift».
                "subgift" if p("community-gift-id").is_empty() => Some(json!({ "type": "subscribe", "user": u, "count": 1, "gifted": true })),
                "raid" => Some(json!({ "type": "raid", "user": pf::user(P, &p("login"), &p("displayName"), ""), "viewers": p("viewerCount").parse::<f64>().unwrap_or(0.0) })),
                _ => None,
            }
        }
        _ => None,
    }
}

// ---------- EventSub (puntos del canal y follows; solo en tu propio canal) ----------
async fn run_eventsub(id: u64, ch: String) {
    let mut fails = 0u32;
    let mut url = "wss://eventsub.wss.twitch.tv/ws".to_string();
    while current(id) {
        match eventsub_session(id, &url).await {
            Ok(Some(next)) => { url = next; continue; }
            Ok(None) => fails = 0,
            Err(e) => { fails += 1; log(format!("Twitch (puntos del canal): {e}")); url = "wss://eventsub.wss.twitch.tv/ws".into(); }
        }
        TW.lock().eventsub_redeems = false;
        if !current(id) { break; }
        let _ = &ch;
        tokio::time::sleep(pf::backoff(fails)).await;
    }
}

async fn subscribe(session: &str) -> anyhow::Result<()> {
    let Some((tok, a)) = token().await else { anyhow::bail!("sin cuenta vinculada") };
    let cid = so(&a["client_id"], &client_id()); let uid = js(&a["user_id"]);
    let subs = [("channel.channel_points_custom_reward_redemption.add", "1", json!({ "broadcaster_user_id": uid })),
                ("channel.follow", "2", json!({ "broadcaster_user_id": uid, "moderator_user_id": uid }))];
    for (ty, ver, cond) in subs {
        let r = http().post("https://api.twitch.tv/helix/eventsub/subscriptions").header("Client-Id", &cid).header("Authorization", format!("Bearer {tok}"))
            .json(&json!({ "type": ty, "version": ver, "condition": cond, "transport": { "method": "websocket", "session_id": session } })).send().await?;
        let st = r.status().as_u16();
        if st == 202 { if ty.contains("redemption") { TW.lock().eventsub_redeems = true; } }
        else { let j: Value = r.json().await.unwrap_or(Value::Null); log(format!("Twitch: no se activó {ty} ({st}: {})", so(&j["message"], "?"))); }
    }
    Ok(())
}

/// Ok(Some(url)) = Twitch pidió pasar a otro servidor (las suscripciones se conservan).
async fn eventsub_session(id: u64, url: &str) -> anyhow::Result<Option<String>> {
    let (ws, _) = tokio::time::timeout(Duration::from_secs(20), tokio_tungstenite::connect_async(url)).await.map_err(|_| anyhow::anyhow!("tiempo de espera agotado"))??;
    let (mut w, mut r) = ws.split();
    let mut keep = 30u64; let mut last = std::time::Instant::now();
    let mut tick = tokio::time::interval(Duration::from_secs(5)); tick.tick().await;
    loop {
        tokio::select! {
            _ = tick.tick() => {
                if !current(id) { let _ = w.send(Message::Close(None)).await; return Ok(None); }
                if last.elapsed() > Duration::from_secs(keep + 15) { anyhow::bail!("sin señal de Twitch"); }
            }
            m = r.next() => {
                let txt = match m {
                    Some(Ok(Message::Text(t))) => t.to_string(),
                    Some(Ok(Message::Ping(p))) => { let _ = w.send(Message::Pong(p)).await; continue; }
                    Some(Ok(Message::Close(_))) | None => anyhow::bail!("Twitch cerró la conexión"),
                    Some(Err(e)) => anyhow::bail!("conexión perdida: {e}"),
                    _ => continue,
                };
                last = std::time::Instant::now();
                let Ok(v) = serde_json::from_str::<Value>(&txt) else { continue };
                match js(&v["metadata"]["message_type"]).as_str() {
                    "session_welcome" => {
                        keep = n0(&v["payload"]["session"]["keepalive_timeout_seconds"]).max(10.0) as u64;
                        if url.ends_with("/ws") { subscribe(&js(&v["payload"]["session"]["id"])).await?; }
                    }
                    "session_reconnect" => return Ok(Some(js(&v["payload"]["session"]["reconnect_url"]))),
                    "notification" => { if let Some(ev) = eventsub_event(&js(&v["payload"]["subscription"]["type"]), &v["payload"]["event"]) { pf::emit(P, ev); } }
                    "revocation" => log(format!("Twitch: se retiró el permiso de {}", js(&v["payload"]["subscription"]["type"]))),
                    _ => {}
                }
            }
        }
    }
}

pub fn eventsub_event(ty: &str, e: &Value) -> Option<Value> {
    let u = pf::user(P, &js(&e["user_login"]), &so(&e["user_name"], ""), "");
    match ty {
        "channel.channel_points_custom_reward_redemption.add" => {
            let input = so(&e["user_input"], "");
            Some(json!({ "type": "redeem", "user": u, "reward": { "id": e["reward"]["id"], "title": e["reward"]["title"], "cost": e["reward"]["cost"], "input": input }, "comment": input }))
        }
        "channel.follow" => Some(json!({ "type": "follow", "user": u })),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn irc() {
        let m = parse("@badges=subscriber/12,vip/1;bits=100;display-name=Ana;login=ana :ana!ana@ana.tmi.twitch.tv PRIVMSG #canal :Cheer100 buen stream");
        let e = normalize(&m, false).unwrap();
        assert_eq!(e["type"], "gift"); assert_eq!(e["gift"]["coins"], 100); assert_eq!(e["comment"], "buen stream"); assert_eq!(e["user"]["id"], "twitch:ana"); assert_eq!(e["user"]["subscriber"], true); assert_eq!(e["user"]["subTier"], 1);
        let t3 = normalize(&parse("@badges=subscriber/3006;login=leo;user-id=77 :leo!leo@leo.tmi.twitch.tv PRIVMSG #canal :hola"), false).unwrap();
        assert_eq!(t3["user"]["subTier"], 3); assert_eq!(t3["user"]["uid"], "77");
        let em = normalize(&parse("@emotes=25:2-6,10-14/emotesv2_ab:8-8;login=leo :leo!leo@x PRIVMSG #canal :😀 Kappa x Kappa"), false).unwrap();
        assert_eq!(em["comment"], "😀 Kappa x Kappa"); assert_eq!(em["emotes"], json!([{ "i": 3, "n": 5, "img": "https://static-cdn.jtvnw.net/emoticons/v2/25/default/dark/2.0" }, { "i": 9, "n": 1, "img": "https://static-cdn.jtvnw.net/emoticons/v2/emotesv2_ab/default/dark/2.0" }, { "i": 11, "n": 5, "img": "https://static-cdn.jtvnw.net/emoticons/v2/25/default/dark/2.0" }]));
        assert!(emotes("25:0-99,x-2/a.b:0-1", "hola").is_empty());
        let c = normalize(&parse("@display-name=Luis :luis!luis@luis.tmi.twitch.tv PRIVMSG #canal :!tnt"), false).unwrap();
        assert_eq!(normalize(&parse("@id=b34ccfc7-4977;login=ana :ana!ana@x PRIVMSG #canal :hola"), false).unwrap()["mid"], "b34ccfc7-4977");
        assert_eq!(c["type"], "chat"); assert_eq!(c["comment"], "!tnt"); assert_eq!(c["user"]["nick"], "Luis");
        let s = normalize(&parse("@msg-id=submysterygift;login=vale;display-name=Vale;msg-param-mass-gift-count=5 :tmi.twitch.tv USERNOTICE #canal"), false).unwrap();
        assert_eq!(s["type"], "subscribe"); assert_eq!(s["count"], 5.0);
        assert!(normalize(&parse("@msg-id=subgift;login=vale;msg-param-community-gift-id=123 :tmi.twitch.tv USERNOTICE #canal"), false).is_none());
        let r = normalize(&parse("@msg-id=raid;login=mateo;msg-param-login=mateo;msg-param-displayName=Mateo;msg-param-viewerCount=77 :tmi.twitch.tv USERNOTICE #canal"), false).unwrap();
        assert_eq!(r["type"], "raid"); assert_eq!(r["viewers"], 77.0);
        let rw = parse("@custom-reward-id=abc;login=sofi :sofi!sofi@x PRIVMSG #canal :hola");
        assert_eq!(normalize(&rw, false).unwrap()["type"], "redeem"); assert!(normalize(&rw, true).is_none());
        let es = eventsub_event("channel.channel_points_custom_reward_redemption.add", &json!({ "user_login": "dani", "user_name": "Dani", "user_input": "", "reward": { "id": "x", "title": "Hidratarse", "cost": 500 } })).unwrap();
        assert_eq!(es["reward"]["title"], "Hidratarse"); assert_eq!(es["reward"]["cost"], 500);
    }
}
