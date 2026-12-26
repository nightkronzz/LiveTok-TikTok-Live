//! Conexión a TikTok LIVE y normalización de eventos.
//! Adaptado a Rust de TikTok-Live-Connector 2.6 (© zerodytrash, AGPL-3.0 con permisos adicionales): ver THIRD-PARTY-NOTICES.md.
//! Formato normalizado: { type: gift|like|follow|share|chat|join|viewers|subscribe, user: { id, nick, avatar }, … }
//! Flujo: id de sala (HTML → API → Euler) → regalos de la sala → WebSocket firmado por Euler Stream →
//!        entrar a la sala, latido cada 10 s, ACK, mensajes protobuf (webcast v3) → eventos de LiveTok.
use crate::state::{log, ST};
use crate::util::*;
use futures_util::{SinkExt, StreamExt};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use prost::Message as _;
use serde_json::{json, Value};
use std::io::Read;
use std::time::Duration;
use tokio_tungstenite::tungstenite::{client::IntoClientRequest, Message};

pub mod pb { include!(concat!(env!("OUT_DIR"), "/webcast.rs")); }

const UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/129.0.0.0 Safari/537.36 Edg/128.0.2739.79";
const EULER: &str = "https://api.eulerstream.com";
const SESSION_COOKIES: [&str; 4] = ["sessionid", "sessionid_ss", "sid_tt", "sid_guard"];

struct Conn { id: u64, room_id: String, cookies: Vec<(String, String)>, api_key: String, task: Option<tokio::task::JoinHandle<()>>, follow_task: Option<tokio::task::JoinHandle<()>>, ws_tx: Option<tokio::sync::mpsc::UnboundedSender<()>> }
struct T { status: String, conn: Option<Conn>, seq: u64, gifts: Vec<Value>, can_chat: bool }
static TT: Lazy<Mutex<T>> = Lazy::new(|| Mutex::new(T { status: "desconectado".into(), conn: None, seq: 0, gifts: vec![], can_chat: false }));

pub fn status() -> String { TT.lock().status.clone() }
pub fn can_chat() -> bool { TT.lock().can_chat }
fn set_status(s: &str, extra: Value) { TT.lock().status = s.to_string(); crate::server::on_tiktok_status(spread(&json!({ "status": s }), extra)); }
fn current(id: u64) -> bool { TT.lock().conn.as_ref().map_or(false, |c| c.id == id) }

// ---------- parámetros de cliente (mismo perfil que la librería original) ----------
fn device_id() -> String { (0..19).map(|_| char::from(b'0' + (rand_f() * 10.0) as u8 % 10)).collect() }
fn http_params(did: &str) -> Vec<(&'static str, String)> {
    let bv = &UA[UA.find('/').unwrap() + 1..];
    vec![("aid", "1988".into()), ("app_language", "en".into()), ("app_name", "tiktok_web".into()), ("browser_language", "en-DE".into()), ("browser_name", "Mozilla".into()),
        ("browser_online", "true".into()), ("browser_platform", "MacIntel".into()), ("browser_version", bv.into()), ("cookie_enabled", "true".into()), ("device_platform", "web_pc".into()),
        ("focus_state", "true".into()), ("from_page", "user".into()), ("history_len", "10".into()), ("is_fullscreen", "false".into()), ("is_page_visible", "true".into()),
        ("screen_height", "1080".into()), ("screen_width", "1920".into()), ("tz_name", "Europe/Berlin".into()), ("referer", "https://www.tiktok.com/".into()),
        ("root_referer", "https://www.tiktok.com/".into()), ("channel", "tiktok_web".into()), ("data_collection_enabled", "true".into()), ("os", "mac".into()),
        ("priority_region", "DE".into()), ("region", "DE".into()), ("user_is_login", "true".into()), ("webcast_language", "en".into()), ("device_id", did.into())]
}
fn cookie_string(c: &[(String, String)], anonymous: bool) -> String {
    c.iter().filter(|(k, _)| !anonymous || (!SESSION_COOKIES.contains(&k.as_str()) && k != "tt-target-idc"))
        .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v))).collect::<Vec<_>>().join("; ")
}
fn set_cookie(c: &mut Vec<(String, String)>, k: &str, v: &str) { if let Some(x) = c.iter_mut().find(|x| x.0 == k) { x.1 = v.into() } else { c.push((k.into(), v.into())) } }
fn web_get(url: &str, params: &[(&str, String)], cookies: &[(String, String)]) -> reqwest::RequestBuilder {
    http().get(url).query(params).timeout(Duration::from_secs(10))
        .header("Cookie", cookie_string(cookies, false)).header("Cache-Control", "max-age=0").header("User-Agent", UA)
        .header("Accept", "text/html,application/json,application/protobuf").header("Referer", "https://www.tiktok.com/").header("Origin", "https://www.tiktok.com")
        .header("Accept-Language", "en-US,en;q=0.9").header("Sec-Fetch-Site", "same-site").header("Sec-Fetch-Mode", "cors").header("Sec-Fetch-Dest", "empty").header("Sec-Fetch-Ua-Mobile", "?0")
}
fn euler(req: reqwest::RequestBuilder, key: &str) -> reqwest::RequestBuilder {
    if key.is_empty() { req } else { req.query(&[("apiKey", key)]).header("x-api-key", key) }
}

/// ¿Está transmitiendo ahora? None = TikTok no lo dice, y entonces se intenta conectar igual.
pub async fn hay_live(user: &str) -> Option<bool> {
    let mut p = http_params(&device_id()); p.push(("uniqueId", user.trim_start_matches('@').into())); p.push(("sourceType", "54".into()));
    let j: Value = web_get(&format!("{}/api-live/user/room/", sitio()), &p, &[("tt-target-idc".into(), "useast1a".into())]).send().await.ok()?.json().await.ok()?;
    estado_live(&j)
}
/// 2 = en directo, 4 = sin directo. Solo es un «no» si lo dicen la cuenta y la sala.
fn estado_live(j: &Value) -> Option<bool> {
    let (u, r) = (j["data"]["user"]["status"].as_i64()?, j["data"]["liveRoom"]["status"].as_i64());
    Some(!(u == 4 && r.map_or(true, |r| r == 4)))
}
/// Avisa de un cambio que no viene de TikTok (esperando a que haya live, o ya no se espera más).
pub fn avisa(s: &str) { set_status(s, json!({})); }
/// La copia de prueba habla con un TikTok de mentira y no espera tanto.
fn de_prueba(real: &str) -> String { if cfg!(feature = "prueba") { if let Ok(u) = std::env::var("LIVETOK_TIKTOK") { return u; } } real.into() }
fn sitio() -> String { de_prueba("https://www.tiktok.com") }
pub fn prisa() -> u64 { if std::env::var("LIVETOK_TIKTOK").is_ok() { 20 } else { 1 } }

async fn room_id(user: &str, params: &[(&str, String)], cookies: &[(String, String)], key: &str) -> anyhow::Result<String> {
    let mut errs = vec![];
    // 1. HTML (SIGI_STATE)
    match async {
        let html = web_get(&format!("{}/@{user}/live", sitio()), params, cookies).send().await?.text().await?;
        let re = regex::Regex::new(r#"<script id="SIGI_STATE" type="application/json">(.*?)</script>"#).unwrap();
        let m = re.captures(&html).ok_or_else(|| anyhow::anyhow!("Failed to extract the SIGI_STATE HTML tag, you might be blocked by TikTok."))?;
        let j: Value = serde_json::from_str(&m[1]).map_err(|_| anyhow::anyhow!("Failed to parse SIGI_STATE into JSON. Are you captcha-blocked by TikTok?"))?;
        let r = &j["LiveRoom"]["liveRoomUserInfo"]["user"]["roomId"];
        if !truthy(r) { anyhow::bail!("Failed to extract Room ID from HTML."); }
        Ok(js(r))
    }.await { Ok(r) => return Ok(r), Err(e) => errs.push(e.to_string()) }
    // 2. API live
    let mut p = params.to_vec(); p.push(("uniqueId", user.into())); p.push(("sourceType", "54".into()));
    match async {
        let j: Value = web_get(&format!("{}/api-live/user/room/", sitio()), &p, cookies).send().await?.json().await?;
        if truthy(&j["statusCode"]) { anyhow::bail!("API Error {} ({})", js(&j["statusCode"]), so(&j["message"], "Unknown Error")); }
        let r = &j["data"]["user"]["roomId"];
        if !truthy(r) { anyhow::bail!("Failed to extract Room ID from API."); }
        Ok(js(r))
    }.await { Ok(r) => return Ok(r), Err(e) => errs.push(e.to_string()) }
    // 3. Euler Stream
    match async {
        let j: Value = euler(http().get(format!("{}/webcast/anchors/{}/room_id", de_prueba(EULER), urlencoding::encode(user))), key).send().await?.json().await?;
        let code = n0(&j["code"]) as i64;
        if [401, 402, 403].contains(&code) { anyhow::bail!("Euler Stream HTTP {code}: hace falta una clave de API con un plan que lo incluya"); }
        if !truthy(&j["ok"]) { anyhow::bail!("Failed to retrieve Room ID from Euler due to an error: {}", js(&j["message"])); }
        if !truthy(&j["room_id"]) { anyhow::bail!("Failed to extract Room ID from Euler."); }
        Ok(js(&j["room_id"]))
    }.await { Ok(r) => return Ok(r), Err(e) => errs.push(e.to_string()) }
    anyhow::bail!("No se encontró el live de @{user} (¿está en directo?). {}", errs.join(" · "))
}

async fn room_gifts(room: &str, params: &[(&str, String)], cookies: &[(String, String)]) -> anyhow::Result<Vec<Value>> {
    let mut p = params.to_vec(); p.push(("room_id", room.into()));
    let j: Value = web_get(&format!("{}/webcast/gift/list/", de_prueba("https://webcast.tiktok.com")), &p, cookies).send().await?.json().await?;
    Ok(arr(&j["data"]["gifts"]).to_vec())
}

// ---------- conexión ----------
/// `vuelta`: es un reintento automático, así que un fallo no se enseña como error.
pub async fn connect(username: &str, api_key: &str, chat: &Value, vuelta: bool) -> anyhow::Result<Value> {
    disconnect(true).await;
    if username.is_empty() { anyhow::bail!("Falta el usuario de TikTok"); }
    let user = username.trim_start_matches('@').to_string();
    let mut cookies = vec![("tt-target-idc".to_string(), "useast1a".to_string())];
    // Sesión opcional (cookie sessionid + tt-target-idc del streamer) para que el bot escriba en el chat.
    let can_chat = truthy(&chat["sessionId"]) && truthy(&chat["ttTargetIdc"]);
    if can_chat { for k in SESSION_COOKIES { set_cookie(&mut cookies, k, &js(&chat["sessionId"])); } set_cookie(&mut cookies, "tt-target-idc", &js(&chat["ttTargetIdc"])); }
    let id = { let mut t = TT.lock(); t.seq += 1; t.can_chat = can_chat; let id = t.seq;
        t.conn = Some(Conn { id, room_id: String::new(), cookies: cookies.clone(), api_key: api_key.into(), task: None, follow_task: None, ws_tx: None }); id };
    set_status(if vuelta { "reconectando" } else { "conectando" }, json!({}));
    match connect_inner(id, &user, api_key, cookies).await {
        Ok(room) => {
            set_status("conectado", json!({ "roomId": room }));
            tokio::spawn(load_gifts());
            // Seguidores: al conectar y cada 2 minutos.
            let h = tokio::spawn(async move { loop { if !current(id) { break; } poll_followers().await; tokio::time::sleep(Duration::from_secs(120)).await; } });
            if let Some(c) = TT.lock().conn.as_mut() { c.follow_task = Some(h); }
            Ok(json!({ "roomId": room }))
        }
        Err(e) => {
            { let mut t = TT.lock(); if t.conn.as_ref().map_or(false, |c| c.id == id) { t.conn = None; } }
            if vuelta { log(format!("TikTok: {e}")); } else { set_status("error", json!({ "error": e.to_string() })); }
            Err(e)
        }
    }
}

async fn connect_inner(id: u64, user: &str, api_key: &str, mut cookies: Vec<(String, String)>) -> anyhow::Result<String> {
    let did = device_id();
    let params = http_params(&did);
    let mut room = room_id(user, &params, &cookies, api_key).await?;
    if !current(id) { anyhow::bail!("La conexión se canceló"); }
    if let Ok(g) = room_gifts(&room, &params, &cookies).await { TT.lock().gifts = g; }
    // WebSocket firmado (Euler Stream)
    let r = euler(http().get(format!("{}/webcast/rooms/{}/connect", de_prueba(EULER), urlencoding::encode(&room))), api_key)
        .query(&[("client", "ttlive-node"), ("user_agent", UA), ("client_enter", "true"), ("platform", "web")])
        .header("Accept", "application/protobuf,application/json").timeout(Duration::from_secs(20)).send().await
        .map_err(|e| anyhow::anyhow!("No se pudo conectar con el servidor de firmas: {e}"))?;
    let st = r.status().as_u16();
    let h = r.headers().clone();
    let body = r.bytes().await?;
    let msg = |b: &[u8]| serde_json::from_slice::<Value>(b).ok().map(|j| js(&j["message"])).unwrap_or_default();
    if st == 429 { anyhow::bail!("Demasiadas conexiones seguidas al servidor de firmas, prueba en un rato. {}", msg(&body)); }
    if st == 402 { anyhow::bail!("El servidor de firmas pide un plan de pago para esto. {}", msg(&body)); }
    if st != 200 { anyhow::bail!("El servidor de firmas respondió {st}: {}", cut(&String::from_utf8_lossy(&body), 300)); }
    let set = h.get("x-set-tt-cookie").and_then(|v| v.to_str().ok()).map(String::from);
    let Some(set) = set else { anyhow::bail!("El servidor de firmas no devolvió cookies{}", h.get("handshake-msg").and_then(|v| v.to_str().ok()).map(|m| format!(" ({m})")).unwrap_or_default()) };
    if let Some((k, v)) = set.split(';').next().and_then(|p| p.split_once('=')) {
        set_cookie(&mut cookies, &urlencoding::decode(k).unwrap_or_default(), &urlencoding::decode(v).unwrap_or_default());
    }
    if let Some(r2) = h.get("x-room-id").and_then(|v| v.to_str().ok()).filter(|s| !s.is_empty()) { room = r2.to_string(); }
    let fetch = pb::ProtoMessageFetchResult::decode(body.as_ref()).map_err(|e| anyhow::anyhow!("Respuesta del servidor de firmas no válida: {e}"))?;
    if fetch.cursor.is_empty() { anyhow::bail!("Missing cursor in initial fetch response."); }
    if !current(id) { anyhow::bail!("La conexión se canceló"); }
    if let Some(c) = TT.lock().conn.as_mut() { c.room_id = room.clone(); c.cookies = cookies.clone(); }

    // URL del WebSocket
    let bv = &UA[UA.find('/').unwrap() + 1..];
    let mut q: Vec<(String, String)> = [("version_code", "180800"), ("aid", "1988"), ("app_language", "en"), ("app_name", "tiktok_web"), ("browser_platform", "MacIntel"),
        ("browser_language", "en-DE"), ("browser_name", "Mozilla"), ("browser_version", bv), ("browser_online", "true"), ("cookie_enabled", "true"), ("tz_name", "Europe/Berlin"),
        ("device_platform", "web"), ("identity", "audience"), ("live_id", "12"), ("webcast_language", "en"), ("ws_direct", "0"), ("sup_ws_ds_opt", "1"),
        ("update_version_code", "2.0.0"), ("did_rule", "3"), ("screen_height", "1080"), ("screen_width", "1920"), ("heartbeat_duration", "0"),
        ("resp_content_type", "protobuf"), ("history_comment_count", "6"), ("client_enter", "1")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    q.push(("last_rtt".into(), fmt_num(rand_f() * 100.0 + 100.0)));
    q.push(("User-Agent".into(), UA.into()));
    let mut put = |k: &str, v: String| { if let Some(x) = q.iter_mut().find(|x| x.0 == k) { x.1 = v } else { q.push((k.into(), v)) } };
    put("compress", "gzip".into()); put("room_id", room.clone()); put("internal_ext", fetch.internal_ext.clone()); put("cursor", fetch.cursor.clone());
    for (k, v) in &fetch.route_params { if !v.is_empty() { put(k, v.clone()); } }
    let qs = url::form_urlencoded::Serializer::new(String::new()).extend_pairs(q.iter()).finish();
    let url = format!("{}?{qs}&version_code=270000", fetch.push_server);
    let mut req = url.into_client_request()?;
    req.headers_mut().insert("User-Agent", UA.parse()?);
    req.headers_mut().insert("Cookie", cookie_string(&cookies, true).parse()?);
    let (ws, _) = tokio::time::timeout(Duration::from_secs(20), tokio_tungstenite::connect_async(req)).await
        .map_err(|_| anyhow::anyhow!("Tiempo de espera agotado al conectar con TikTok"))?
        .map_err(|e| match &e {
            tokio_tungstenite::tungstenite::Error::Http(r) => anyhow::anyhow!("TikTok no abrió la conexión del live ({}): {}", r.status().as_u16(),
                r.headers().get("handshake-msg").and_then(|v| v.to_str().ok()).unwrap_or("¿la cuenta está en directo ahora mismo?")),
            _ => anyhow::anyhow!("Error al conectar con el WebSocket de TikTok: {e}"),
        })?;
    let (stop_tx, stop_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
    let room_n: i64 = room.parse().unwrap_or(0);
    crate::sesion::directo("tiktok", user, Some(&room));
    let task = tokio::spawn(ws_loop(id, ws, room_n, stop_rx));
    if let Some(c) = TT.lock().conn.as_mut() { c.task = Some(task); c.ws_tx = Some(stop_tx); }
    Ok(room)
}

fn frame(payload_type: &str, payload: Vec<u8>, log_id: i64) -> Vec<u8> {
    pb::WebcastPushFrame { seq_id: 0, log_id, service: 0, method: 0, headers: vec![], payload_encoding: "pb".into(), payload_type: payload_type.into(), payload }.encode_to_vec()
}

async fn ws_loop(id: u64, ws: tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>, room: i64, mut stop: tokio::sync::mpsc::UnboundedReceiver<()>) {
    let (mut w, mut r) = ws.split();
    // Entrar a la sala
    let mut uniq = (rand::random::<u64>() & 0x7fff_ffff_ffff_ffff) as i64; if uniq == 0 { uniq = 1; }
    let enter = pb::WebcastImEnterRoomMessage { room_id: room, room_tag: String::new(), live_region: String::new(), live_id: 12, identity: "audience".into(), cursor: String::new(), account_type: 0, enter_unique_id: uniq, filter_welcome_msg: "0".into(), is_anchor_continue_keep_msg: false };
    let _ = w.send(Message::binary(frame("im_enter_room", enter.encode_to_vec(), 0))).await;
    let mut hb = tokio::time::interval(Duration::from_secs(10)); hb.tick().await;
    let mut seq: i64 = 1;
    let mut last = std::time::Instant::now();
    let mut ended = false;
    loop {
        tokio::select! {
            _ = stop.recv() => { let _ = w.send(Message::Close(None)).await; break; }
            _ = hb.tick() => {
                // Sin datos en 35 s: la conexión murió en silencio.
                if last.elapsed() > Duration::from_secs(35) { log("TikTok error: No llegan datos del WebSocket desde hace 35 s. Se cierra la conexión."); break; }
                let m = pb::HeartBeatMessage { room_id: room, send_packet_seq_id: seq }.encode_to_vec();
                if w.send(Message::binary(frame("hb", m, 0))).await.is_err() { break; }
                seq += 1;
            }
            m = r.next() => match m {
                Some(Ok(Message::Binary(b))) => {
                    last = std::time::Instant::now();
                    match decode(&b) {
                        Ok(Some((f, res))) => {
                            if res.need_ack && f.log_id != 0 && !res.internal_ext.is_empty() {
                                let _ = w.send(Message::binary(frame("ack", res.internal_ext.as_bytes().to_vec(), f.log_id))).await;
                            }
                            for msg in res.messages { if dispatch(&msg) { ended = true; } }
                            if ended { let _ = w.send(Message::Close(None)).await; break; }
                        }
                        Ok(None) => {}
                        Err(e) => log(format!("TikTok error: Websocket message decoding failed: {e}")),
                    }
                }
                Some(Ok(Message::Ping(p))) => { last = std::time::Instant::now(); let _ = w.send(Message::Pong(p)).await; }
                Some(Ok(_)) => { last = std::time::Instant::now(); }
                _ => break,
            }
        }
    }
    let mine = { let mut t = TT.lock(); if t.conn.as_ref().map_or(false, |c| c.id == id) { if let Some(c) = t.conn.take() { if let Some(h) = c.follow_task { h.abort(); } } true } else { false } };
    // Tras «live terminado» llega también «desconectado», y server.rs decide si se vuelve a conectar.
    if mine { set_status("desconectado", json!({})); }
}

fn decode(b: &[u8]) -> anyhow::Result<Option<(pb::WebcastPushFrame, pb::ProtoMessageFetchResult)>> {
    let mut f = pb::WebcastPushFrame::decode(b)?;
    // Solo los «msg» traen mensajes del live; las respuestas de entrada a la sala y de latido se ignoran (como la librería original).
    if f.payload_encoding != "pb" || f.payload.is_empty() || !(f.payload_type == "msg" || f.payload_type.is_empty()) { return Ok(None); }
    let mut payload = std::mem::take(&mut f.payload);
    if payload.len() > 2 && payload[0] == 31 && payload[1] == 139 && payload[2] == 8 {
        let mut out = vec![]; flate2::read::GzDecoder::new(&payload[..]).read_to_end(&mut out)?; payload = out;
    }
    let res = pb::ProtoMessageFetchResult::decode(payload.as_slice())?;
    Ok(Some((f, res)))
}

// ---------- traducción de mensajes v3 al formato de LiveTok ----------
fn img(i: &Option<pb::ImageModel>) -> String { i.as_ref().and_then(|x| x.url_list.first().cloned()).unwrap_or_default() }
fn norm_user(u: &Option<pb::User>, ident: &Option<pb::UserIdentity>) -> Value {
    let Some(u) = u else { return json!({ "id": "anonimo", "nick": "Anónimo", "avatar": "" }) };
    let numeric = if !u.id_str.is_empty() { u.id_str.clone() } else if u.id != 0 { u.id.to_string() } else { String::new() };
    let handle = u.display_id.clone(); let uid = numeric.clone();
    let id = if !handle.is_empty() { handle.clone() } else if !numeric.is_empty() { numeric } else { "anonimo".into() };
    let nick = if !u.nickname.is_empty() { u.nickname.clone() } else if !handle.is_empty() { handle } else { "Anónimo".into() };
    let avatar = [&u.avatar_thumb, &u.avatar_medium, &u.avatar_large].iter().map(|x| img(x)).find(|s| !s.is_empty()).unwrap_or_default();
    let mut out = json!({ "id": id, "nick": nick, "avatar": avatar });
    if !uid.is_empty() { out["uid"] = json!(uid); }
    // Insignias: solo si TikTok las manda (si no, se deja lo que haya en la base de datos).
    if let Some(i) = ident {
        out["follower"] = json!(i.is_follower_of_anchor); out["subscriber"] = json!(i.is_subscriber_of_anchor); out["moderator"] = json!(i.is_moderator_of_anchor);
    }
    let fs = u.follow_info.as_ref().map_or(0, |f| f.follow_status);
    if out.get("follower").is_none() && fs != 0 { out["follower"] = json!(fs >= 1); }
    if u.verified { out["verified"] = json!(true); }
    // Club de fans («Quiéreme»): el nivel viene en la insignia o en los datos del club.
    let club = pb::FansClubInfo::decode(u.fans_club_info.as_slice()).unwrap_or_default();
    let (mut fan, mut fan_gris) = (club.fans_level, club.is_sleeping);
    let l: Vec<pb::BadgeStruct> = u.badge_list.iter().filter_map(|b| pb::BadgeStruct::decode(b.as_slice()).ok()).collect();
    // Las que la persona esconde llegan sin «display»; las que son solo una imagen nunca lo traen, y si no lo lleva ninguna valen todas.
    let marca = l.iter().any(|b| b.display);
    let (mut fotos, mut otras, mut club_dice) = (serde_json::Map::new(), vec![], String::new());
    for b in &l {
        let (foto, textos, nivel) = insignia(b); let texto = textos.first().cloned().unwrap_or_default();
        let (visible, gris) = (b.display || !marca || b.combine.is_empty(), b.display_status == 1);
        let clave = match b.scene_type {
            1 => { out["moderator"] = json!(true); "mod" }
            4 | 7 => { out["subscriber"] = json!(true); "sub" }
            10 => { fan = fan.max(nivel).max(1); fan_gris |= gris; if let Some(t) = textos.into_iter().find(|t| es_nombre(t)) { club_dice = t; } "fan" }
            _ if !visible => continue,
            2 => { out["newGifter"] = json!(true); "nuevo" }
            6 => { let n = puesto(&foto, &texto); if (1..=100).contains(&n) { out["topRank"] = json!(n); } out["topGifter"] = json!(true); "top" }
            8 => { if nivel < 1 { continue; } out["gifterLevel"] = json!(nivel); if gris { out["gifterOff"] = json!(true); } "don" }
            3 | 14 => continue,
            _ => { if otras.len() < 3 && !(foto.is_empty() && texto.is_empty()) { otras.push(json!({ "img": foto, "t": texto })); } continue; }
        };
        if visible && !foto.is_empty() { fotos.insert(clave.into(), json!(foto)); }
    }
    if fan > 0 {
        out["fanLevel"] = json!(fan);
        if fan_gris { out["fanOff"] = json!(true); }
        // El nombre del club llega en sus datos o, casi siempre, escrito en la propia insignia.
        let nombre = Some(cut(club.fans_club_name.trim(), 24)).filter(|s| !s.is_empty()).unwrap_or(club_dice); if !nombre.is_empty() { out["fanClub"] = json!(nombre); }
    }
    if !fotos.is_empty() { out["insignias"] = Value::Object(fotos); }
    if !otras.is_empty() { out["otras"] = json!(otras); }
    if let Some(i) = ident {
        if i.is_mutual_following_with_anchor || fs == 2 { out["friend"] = json!(true); }
        if i.is_gift_giver_of_anchor { out["gifter"] = json!(true); }
        if i.is_anchor { out["owner"] = json!(true); }
    }
    out
}

fn https(i: &Option<pb::ImageModel>) -> String { Some(img(i)).filter(|s| s.starts_with("https://")).unwrap_or_default() }
/// Imagen, textos y nivel de una insignia, venga en la forma que venga.
fn insignia(b: &pb::BadgeStruct) -> (String, Vec<String>, i64) {
    let c = pb::BadgeCombine::decode(b.combine.as_slice()).unwrap_or_default();
    let i = pb::BadgeImage::decode(b.image.as_slice()).unwrap_or_default();
    let foto = [https(&c.icon), https(&i.image)].into_iter().find(|s| !s.is_empty()).unwrap_or_default();
    let [t, tc] = [&b.text, &c.text].map(|x| pb::BadgeTexto::decode(x.as_slice()).unwrap_or_default());
    let textos: Vec<String> = [c.str, pb::BadgeStr::decode(b.str.as_slice()).unwrap_or_default().str, t.default_pattern, tc.default_pattern].into_iter().chain(t.pieces).chain(tc.pieces)
        .map(|s| cut(s.trim(), 24)).filter(|s| !s.is_empty() && !s.contains('{')).collect();
    let nivel = b.extra.as_ref().and_then(|x| x.level.parse().ok()).filter(|n| *n > 0).or_else(|| textos.first().and_then(|t| t.parse().ok())).unwrap_or(0);
    (foto, textos, nivel)
}
/// Lo escrito en la insignia del club es su nombre, y no su nivel («3», «Lv.3»).
fn es_nombre(t: &str) -> bool { let t = t.trim().to_lowercase(); let t = t.strip_prefix("lv").or_else(|| t.strip_prefix("nivel")).unwrap_or(&t); t.chars().any(|c| !(c.is_ascii_digit() || c == '.' || c.is_whitespace())) }
/// Puesto en el top del live: «…ranklist_top_gifter_2.png» o «No. 2». La imagen nueva («new_top_gifter_version_2») no dice el puesto: 0.
fn puesto(foto: &str, texto: &str) -> i64 {
    let n = |s: &str| s.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok();
    foto.split("top_gifter_").nth(1).filter(|s| s.starts_with(|c: char| c.is_ascii_digit())).and_then(n).or_else(|| n(texto)).unwrap_or(0)
}
/// Stickers de un comentario: en qué letra va cada uno y su imagen.
fn stickers(l: &[Vec<u8>]) -> Vec<Value> {
    l.iter().filter_map(|b| pb::EmoteWithIndex::decode(b.as_slice()).ok()).map(|e| (e.index.max(0), https(&e.emote.unwrap_or_default().image))).filter(|x| !x.1.is_empty()).take(20).map(|(i, u)| json!({ "i": i, "img": u })).collect()
}
fn mid(c: &Option<pb::CommonMessageData>) -> Option<Value> { c.as_ref().map(|c| c.msg_id).filter(|n| *n != 0).map(|n| json!(n.to_string())) }
fn comentario(d: &pb::WebcastChatMessage) -> Value {
    let mut e = json!({ "type": "chat", "user": norm_user(&d.user, &d.user_identity), "comment": d.content });
    if let Some(n) = mid(&d.common) { e["mid"] = n; }
    let s = stickers(&d.emotes); if !s.is_empty() { e["emotes"] = json!(s); }
    let a = pb::UserSuelto::decode(d.at_user.as_slice()).unwrap_or_default().nickname;
    if !a.is_empty() { e["para"] = json!(String::from_utf8_lossy(&a)); }
    e
}

/// Extra: lo que solo se enseña en el chat (stickers, subidas de nivel, preguntas y mensaje fijado); no dispara reglas ni suma puntos.
enum Out { Event(Value), Combo(Value), Extra(Value), Borra(Vec<String>, Vec<String>), Ended, Skip }

/// Devuelve true si el directo terminó.
fn dispatch(m: &pb::BaseProtoMessage) -> bool {
    let gifts = TT.lock().gifts.clone();
    match normalize(m, &gifts) {
        Out::Event(ev) => { crate::server::on_tiktok_event(ev); false }
        Out::Extra(x) => { crate::server::on_chat_extra(x); false }
        Out::Combo(ev) => { crate::server::on_combo(ev); false }
        Out::Borra(mensajes, personas) => { for m in &mensajes { crate::moderar::borra(m, ""); } for u in &personas { crate::moderar::borra_uid(u); } false }
        Out::Ended => { set_status("live terminado", json!({})); true }
        Out::Skip => false,
    }
}

/// Traduce un mensaje del live al evento de LiveTok (función pura: no toca nada más).
fn normalize(m: &pb::BaseProtoMessage, room_gifts: &[Value]) -> Out {
    let p = m.payload.as_slice();
    macro_rules! dec { ($t:ty) => { match <$t>::decode(p) { Ok(d) => d, Err(_) => return Out::Skip } } }
    let ev = match m.method.as_str() {
        "WebcastGiftMessage" => { let d = dec!(pb::WebcastGiftMessage);
            let ext = room_gifts.iter().find(|x| js(&x["id"]) == d.gift_id.to_string()).cloned().unwrap_or(Value::Null);
            let gtype = match &d.gift { Some(g) => g.r#type as f64, None => n0(&ext["type"]) };
            // Los regalos en racha (Rosa, etc.) llegan varias veces; se cuentan solo al terminar la racha (la batalla y el overlay del chat los enseñan según llegan).
            let combo = gtype == 1.0 && d.repeat_end == 0;
            let g = d.gift.clone().unwrap_or_default();
            let name = if !g.name.is_empty() { g.name.clone() } else if truthy(&ext["name"]) { js(&ext["name"]) } else { format!("Regalo {}", d.gift_id) };
            let coins = if d.gift.is_some() { g.diamond_count as f64 } else { n0(&ext["diamond_count"]) };
            let image = [img(&g.image), img(&g.icon), so(&ext["image"]["url_list"][0], "")].into_iter().find(|s| !s.is_empty()).unwrap_or_default();
            let mut ev = json!({ "type": "gift", "user": norm_user(&d.user, &d.user_identity), "gift": { "id": if d.gift_id != 0 { d.gift_id } else { g.id }, "name": name, "coins": jn(coins), "image": image, "count": d.repeat_count.max(1) } });
            if gtype == 1.0 { ev["gift"]["grupo"] = json!(d.group_id.to_string()); }
            if combo { return Out::Combo(ev); }
            ev
        }
        "WebcastLikeMessage" => { let d = dec!(pb::WebcastLikeMessage);
            json!({ "type": "like", "user": norm_user(&d.user, &None), "likes": if d.count != 0 { d.count } else { 1 }, "totalLikes": d.total }) }
        "WebcastSocialMessage" => { let d = dec!(pb::WebcastSocialMessage);
            let key = d.common.as_ref().and_then(|c| c.display_text.as_ref()).map(|t| t.key.clone()).unwrap_or_default();
            if key.contains("follow") { let mut u = norm_user(&d.user, &None); u["follower"] = json!(true); json!({ "type": "follow", "user": u }) }
            else if key.contains("share") { json!({ "type": "share", "user": norm_user(&d.user, &None) }) } else { return Out::Skip } }
        "WebcastChatMessage" => match pb::WebcastChatMessage::decode(p) {
            Ok(d) => comentario(&d),
            Err(_) => { let d = dec!(pb::ChatSuelto); let u = pb::UserSuelto::decode(d.user.as_slice()).unwrap_or_default(); let t = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
                json!({ "type": "chat", "user": norm_user(&Some(pb::User { nickname: t(&u.nickname), display_id: t(&u.display_id), ..Default::default() }), &None), "comment": t(&d.content) }) }
        },
        "WebcastEmoteChatMessage" => { let d = dec!(pb::WebcastEmoteChatMessage);
            let l: Vec<Value> = d.emote_list.iter().map(|e| https(&e.image)).filter(|u| !u.is_empty()).take(6).map(|u| json!({ "i": 0, "img": u })).collect();
            if l.is_empty() { return Out::Skip; }
            let mut e = json!({ "type": "sticker", "user": norm_user(&d.user, &d.user_identity), "comment": "", "emotes": l }); if let Some(n) = mid(&d.common) { e["mid"] = n; }
            return Out::Extra(e) }
        "WebcastBarrageMessage" => { let d = dec!(pb::WebcastBarrageMessage);
            let (que, g) = match d.msg_type { 8 => ("don", d.user_grade), 10 => ("fan", d.fans_level), _ => return Out::Skip };
            let g = g.unwrap_or_default(); let u = g.user.or(d.user);
            if g.current_grade < 1 || u.is_none() { return Out::Skip; }
            let mut u = norm_user(&u, &None); u[if que == "don" { "gifterLevel" } else { "fanLevel" }] = json!(g.current_grade);
            return Out::Extra(json!({ "type": "sube", "que": que, "nivel": g.current_grade, "user": u })) }
        "WebcastRoomPinMessage" => { let d = dec!(pb::WebcastRoomPinMessage);
            if d.action == 2 { return Out::Extra(json!({ "type": "fija", "quita": true })); }
            let Some(c) = d.chat_message.filter(|c| !c.content.is_empty()) else { return Out::Skip };
            let mut e = comentario(&c); e["type"] = json!("fija");
            // Puede venir en segundos o en milisegundos; sin duración, hasta que lo quiten.
            if d.display_duration > 0 { e["seg"] = json!(if d.display_duration >= 10_000 { d.display_duration / 1000 } else { d.display_duration }); }
            return Out::Extra(e) }
        "WebcastQuestionNewMessage" => { let d = dec!(pb::WebcastQuestionNewMessage); let q = d.data.unwrap_or_default();
            if q.content.is_empty() || q.user.is_none() { return Out::Skip; }
            return Out::Extra(json!({ "type": "pregunta", "user": norm_user(&q.user, &None), "comment": q.content })) }
        "WebcastImDeleteMessage" => { let d = dec!(pb::WebcastImDeleteMessage); return Out::Borra(d.delete_msg_ids.iter().map(|x| x.to_string()).collect(), d.delete_user_ids.iter().map(|x| x.to_string()).collect()) }
        "WebcastMemberMessage" => { let d = dec!(pb::WebcastMemberMessage); json!({ "type": "join", "user": norm_user(&d.user, &None) }) }
        "WebcastRoomUserSeqMessage" => { let d = dec!(pb::WebcastRoomUserSeqMessage); json!({ "type": "viewers", "user": norm_user(&None, &None), "viewers": d.total }) }
        "WebcastSubNotifyMessage" => { let d = dec!(pb::WebcastSubNotifyMessage); json!({ "type": "subscribe", "user": norm_user(&d.user, &None) }) }
        "WebcastControlMessage" => { let d = dec!(pb::WebcastControlMessage); return if d.action == 3 || d.action == 4 { Out::Ended } else { Out::Skip } }
        // Batalla PK: inicio/fin con los anfitriones, y marcador en vivo con los mejores donantes de cada lado.
        "WebcastLinkMicBattle" => { let d = dec!(pb::WebcastLinkMicBattle);
            let st = d.battle_settings.unwrap_or_default();
            let anchors: Vec<Value> = d.anchors_info.iter().map(|w| { let u = w.value.as_ref().and_then(|v| v.user.clone()).unwrap_or_default();
                json!({ "id": w.key.to_string(), "nick": if u.nick_name.is_empty() { u.display_id.clone() } else { u.nick_name.clone() }, "handle": u.display_id, "avatar": img(&u.avatar_thumb) }) }).collect();
            json!({ "type": "pk", "user": norm_user(&None, &None), "pk": { "battleId": d.battle_id.to_string(), "action": d.action, "startMs": st.start_time_ms, "duration": st.duration, "endMs": st.end_time_ms, "anchors": anchors } }) }
        "WebcastLinkMicArmies" => { let d = dec!(pb::WebcastLinkMicArmies);
            let scores: Vec<Value> = d.armies.iter().map(|(k, a)| json!({ "id": k.to_string(), "score": a.hostscore,
                "top": a.user_armies.iter().take(3).map(|u| json!({ "nick": u.nickname, "avatar": img(&u.avatar_thumb), "score": u.score })).collect::<Vec<_>>() })).collect();
            let st = d.battle_settings.unwrap_or_default();
            json!({ "type": "pk", "user": norm_user(&None, &None), "pk": { "battleId": d.battle_id.to_string(), "scores": scores, "endMs": st.end_time_ms, "duration": st.duration, "startMs": st.start_time_ms } }) }
        _ => return Out::Skip,
    };
    Out::Event(ev)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn user() -> Option<pb::User> { Some(pb::User { id: 7000000000000000001, nickname: "Ana 💜".into(), avatar_thumb: Some(pb::ImageModel { url_list: vec!["https://p16/ana.webp".into()], uri: String::new() }), display_id: "ana.tiktok".into(), id_str: "7000000000000000001".into(), ..Default::default() }) }
    fn msg(method: &str, payload: Vec<u8>) -> pb::BaseProtoMessage { pb::BaseProtoMessage { method: method.into(), payload, ..Default::default() } }
    fn ev(o: Out) -> Value { match o { Out::Event(v) => v, _ => Value::Null } }
    fn gift(id: i64, name: &str, coins: i32, ty: i32, count: i32, end: i32) -> pb::BaseProtoMessage {
        msg("WebcastGiftMessage", pb::WebcastGiftMessage { gift_id: id, repeat_count: count, repeat_end: end, user: user(),
            gift: Some(pb::Gift { id, name: name.into(), diamond_count: coins, r#type: ty, image: Some(pb::ImageModel { url_list: vec![format!("https://p16/{name}.png")], uri: String::new() }), ..Default::default() }),
            user_identity: Some(pb::UserIdentity { is_follower_of_anchor: true, ..Default::default() }), ..Default::default() }.encode_to_vec())
    }
    #[test]
    fn regalos() {
        // Racha de rosas: solo cuenta el final (×5)
        for n in [1, 3] { match normalize(&gift(5655, "Rose", 1, 1, n, 0), &[]) { Out::Combo(e) => { assert_eq!(e["gift"]["count"], n); assert_eq!(e["gift"]["grupo"], "0"); assert_eq!(e["user"]["nick"], "Ana 💜"); } _ => panic!("la racha no llega") } }
        let e = ev(normalize(&gift(5655, "Rose", 1, 1, 5, 1), &[]));
        assert_eq!(e["type"], "gift"); assert_eq!(e["gift"]["name"], "Rose"); assert_eq!(e["gift"]["count"], 5); assert_eq!(e["gift"]["coins"], 1);
        assert_eq!(e["gift"]["id"], 5655); assert_eq!(e["gift"]["image"], "https://p16/Rose.png");
        assert_eq!(e["user"]["id"], "ana.tiktok"); assert_eq!(e["user"]["nick"], "Ana 💜"); assert_eq!(e["user"]["avatar"], "https://p16/ana.webp"); assert_eq!(e["user"]["follower"], true);
        // Regalo grande (no se manda en racha) llega a la primera
        let g = ev(normalize(&gift(6064, "Galaxy", 1000, 2, 1, 0), &[]));
        assert_eq!(g["gift"]["coins"], 1000); assert_eq!(g["gift"]["count"], 1); assert!(g["gift"].get("grupo").is_none());
        // Sin datos del regalo en el mensaje: se completan con la lista de la sala
        let bare = msg("WebcastGiftMessage", pb::WebcastGiftMessage { gift_id: 7934, repeat_count: 2, repeat_end: 1, user: user(), ..Default::default() }.encode_to_vec());
        let room = vec![json!({ "id": 7934, "name": "Heart Me", "diamond_count": 1, "type": 1, "image": { "url_list": ["https://p16/heart.png"] } })];
        let h = ev(normalize(&bare, &room));
        assert_eq!(h["gift"]["name"], "Heart Me"); assert_eq!(h["gift"]["coins"], 1); assert_eq!(h["gift"]["count"], 2); assert_eq!(h["gift"]["image"], "https://p16/heart.png");
    }
    fn foto(u: &str) -> Option<pb::ImageModel> { Some(pb::ImageModel { url_list: vec![u.into()], uri: String::new() }) }
    #[test]
    fn insignias() {
        let con = |scene: i32, icono: &str, texto: &str, nivel: &str, ve: bool, estado: i32| pb::BadgeStruct { scene_type: scene, display: ve, display_status: estado, extra: Some(pb::BadgeExtra { level: nivel.into() }),
            combine: pb::BadgeCombine { icon: foto(icono), str: texto.into(), ..Default::default() }.encode_to_vec(), ..Default::default() }.encode_to_vec();
        let imagen = |scene: i32, url: &str| pb::BadgeStruct { scene_type: scene, display: true, image: pb::BadgeImage { image: foto(url) }.encode_to_vec(), ..Default::default() }.encode_to_vec();
        let dice = |l: Vec<Vec<u8>>, club: Vec<u8>| { let mut u = user().unwrap(); u.badge_list = l; u.fans_club_info = club; norm_user(&Some(u), &None) };
        let u = dice(vec![con(8, "https://p16/don.png", "23", "23", true, 0), con(10, "https://p16/fan.png", "12", "12", true, 1), imagen(6, "https://p16/ranklist_top_gifter_2.png~x.image"), imagen(4, "https://p16/sub.png"), con(1, "https://p16/mod.png", "", "", true, 0), con(11, "", "LIVE Pro", "", true, 0)],
            pb::FansClubInfo { is_sleeping: false, fans_level: 0, fans_club_name: "Las estrellas".into() }.encode_to_vec());
        assert_eq!(u["gifterLevel"], 23); assert_eq!(u["fanLevel"], 12); assert_eq!(u["fanOff"], true); assert_eq!(u["fanClub"], "Las estrellas"); assert_eq!(u["topRank"], 2);
        assert_eq!(u["subscriber"], true); assert_eq!(u["moderator"], true); assert!(u.get("gifterOff").is_none());
        assert_eq!(u["insignias"], json!({ "don": "https://p16/don.png", "fan": "https://p16/fan.png", "top": "https://p16/ranklist_top_gifter_2.png~x.image", "sub": "https://p16/sub.png", "mod": "https://p16/mod.png" }));
        assert_eq!(u["otras"], json!([{ "img": "", "t": "LIVE Pro" }]));
        // Escondida: no se enseña el nivel de donador. Sin «display» en ninguna, valen todas; el nivel sale del texto si falta, y una imagen sin https no pasa.
        let e = dice(vec![con(8, "https://p16/don.png", "23", "23", false, 0), con(1, "", "", "", true, 0)], vec![]); assert!(e.get("gifterLevel").is_none()); assert!(e.get("insignias").is_none());
        let s = dice(vec![con(8, "http://p16/don.png", "7", "", false, 0), con(6, "", "No. 1", "", false, 0)], vec![0xff]); assert_eq!(s["gifterLevel"], 7); assert_eq!(s["topRank"], 1); assert!(s.get("insignias").is_none()); assert!(s.get("fanLevel").is_none());
        // Como llega en un live de verdad: el nivel con «display» y el top solo con su imagen, sin decir el puesto.
        let t = dice(vec![con(8, "https://p16/don.png", "27", "27", true, 0), pb::BadgeStruct { scene_type: 6, image: pb::BadgeImage { image: foto("https://p16/new_top_gifter_version_2.png~x.image") }.encode_to_vec(), ..Default::default() }.encode_to_vec()], vec![]);
        assert_eq!(t["gifterLevel"], 27); assert_eq!(t["topGifter"], true); assert!(t.get("topRank").is_none()); assert_eq!(t["insignias"]["top"], "https://p16/new_top_gifter_version_2.png~x.image");
        // El nombre del club, escrito en su insignia; si pone un número o «Lv.3», eso es el nivel.
        let c = dice(vec![con(10, "https://p16/fan.png", "TROL", "9", true, 0)], vec![]); assert_eq!(c["fanLevel"], 9); assert_eq!(c["fanClub"], "TROL");
        for t in ["9", "Lv.9", "Nivel 9", ""] { let c = dice(vec![con(10, "https://p16/fan.png", t, "9", true, 0)], vec![]); assert_eq!(c["fanLevel"], 9); assert!(c.get("fanClub").is_none(), "{t}"); }
        let c = dice(vec![pb::BadgeStruct { scene_type: 10, combine: pb::BadgeCombine { str: "9".into(), text: pb::BadgeTexto { default_pattern: "{0:string}".into(), pieces: vec!["TROL".into()] }.encode_to_vec(), ..Default::default() }.encode_to_vec(), ..Default::default() }.encode_to_vec()], vec![]);
        assert_eq!(c["fanLevel"], 9); assert_eq!(c["fanClub"], "TROL");
        // Una parte ilegible no estropea el resto.
        let r = dice(vec![pb::BadgeStruct { scene_type: 8, extra: Some(pb::BadgeExtra { level: "31".into() }), combine: vec![0xff, 0xff], ..Default::default() }.encode_to_vec()], vec![]); assert_eq!(r["gifterLevel"], 31);
        assert!(dice(vec![], vec![]).get("insignias").is_none());
    }
    #[test]
    fn extras_del_chat() {
        let x = |o: Out| match o { Out::Extra(v) => v, _ => Value::Null };
        let em = |u: &str| pb::EmoteModel { image: foto(u) };
        let c = ev(normalize(&msg("WebcastChatMessage", pb::WebcastChatMessage { user: user(), content: "hola que tal".into(), at_user: pb::UserSuelto { nickname: "Leo".as_bytes().to_vec(), display_id: vec![] }.encode_to_vec(),
            emotes: vec![pb::EmoteWithIndex { index: 5, emote: Some(em("https://p16/e.webp")) }.encode_to_vec(), vec![0xff, 0xff], pb::EmoteWithIndex { index: 1, emote: Some(em("javascript:x")) }.encode_to_vec()], ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(c["type"], "chat"); assert_eq!(c["emotes"], json!([{ "i": 5, "img": "https://p16/e.webp" }])); assert_eq!(c["para"], "Leo");
        let s = x(normalize(&msg("WebcastEmoteChatMessage", pb::WebcastEmoteChatMessage { user: user(), emote_list: vec![em("https://p16/s.webp")], ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(s["type"], "sticker"); assert_eq!(s["emotes"][0]["img"], "https://p16/s.webp");
        let sube = |t: i32, d: i32, f: i32| x(normalize(&msg("WebcastBarrageMessage", pb::WebcastBarrageMessage { msg_type: t, user: user(), user_grade: Some(pb::BarrageGrado { current_grade: d, user: None }), fans_level: Some(pb::BarrageGrado { current_grade: f, user: user() }), ..Default::default() }.encode_to_vec()), &[]));
        let d = sube(8, 20, 0); assert_eq!(d["que"], "don"); assert_eq!(d["nivel"], 20); assert_eq!(d["user"]["gifterLevel"], 20); assert_eq!(sube(10, 0, 5)["user"]["fanLevel"], 5); assert!(sube(10, 9, 0).is_null()); assert!(sube(9, 20, 5).is_null());
        let fija = |a: i32, t: &str, seg: i64| x(normalize(&msg("WebcastRoomPinMessage", pb::WebcastRoomPinMessage { action: a, display_duration: seg, chat_message: Some(pb::WebcastChatMessage { user: user(), content: t.into(), ..Default::default() }), ..Default::default() }.encode_to_vec()), &[]));
        let f = fija(1, "Normas del chat", 60_000); assert_eq!(f["type"], "fija"); assert_eq!(f["comment"], "Normas del chat"); assert_eq!(f["seg"], 60); assert_eq!(fija(1, "a", 90)["seg"], 90); assert!(fija(1, "a", 0).get("seg").is_none()); assert!(fija(1, "", 5).is_null()); assert_eq!(fija(2, "", 0)["quita"], true);
        let q = x(normalize(&msg("WebcastQuestionNewMessage", pb::WebcastQuestionNewMessage { data: Some(pb::Pregunta { content: "¿A qué juegas?".into(), user: user() }), ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(q["type"], "pregunta"); assert_eq!(q["comment"], "¿A qué juegas?");
    }
    #[test]
    fn resto() {
        let c = ev(normalize(&msg("WebcastChatMessage", pb::WebcastChatMessage { user: user(), content: "!girar hola".into(), user_identity: Some(pb::UserIdentity { is_moderator_of_anchor: true, ..Default::default() }), ..Default::default() }.encode_to_vec()), &[]));
        let n = ev(normalize(&msg("WebcastChatMessage", pb::WebcastChatMessage { common: Some(pb::CommonMessageData { msg_id: 7123456789012345678, ..Default::default() }), user: user(), content: "x".into(), ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(n["mid"], "7123456789012345678"); assert_eq!(n["user"]["uid"], "7000000000000000001"); assert!(c.get("mid").is_none());
        assert!(matches!(normalize(&msg("WebcastImDeleteMessage", pb::WebcastImDeleteMessage { delete_msg_ids: vec![5, 6], delete_user_ids: vec![9], ..Default::default() }.encode_to_vec()), &[]), Out::Borra(m, u) if m == ["5", "6"] && u == ["9"]));
        assert_eq!(c["comment"], "!girar hola"); assert_eq!(c["user"]["moderator"], true); assert_eq!(c["user"]["follower"], false);
        // Club de fans nivel 3 (insignia), sigue y le siguen; una insignia ilegible no estropea el mensaje.
        let mut fan = user().unwrap();
        fan.badge_list = vec![vec![0xff, 0xff], pb::BadgeStruct { scene_type: 10, extra: Some(pb::BadgeExtra { level: "3".into() }), ..Default::default() }.encode_to_vec(), pb::BadgeStruct { scene_type: 7, ..Default::default() }.encode_to_vec()];
        let c = ev(normalize(&msg("WebcastChatMessage", pb::WebcastChatMessage { user: Some(fan), content: "hola".into(), user_identity: Some(pb::UserIdentity { is_follower_of_anchor: true, is_mutual_following_with_anchor: true, ..Default::default() }), ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(c["user"]["fanLevel"], 3); assert_eq!(c["user"]["subscriber"], true); assert_eq!(c["user"]["friend"], true); assert!(c["user"].get("owner").is_none());
        let l = ev(normalize(&msg("WebcastLikeMessage", pb::WebcastLikeMessage { count: 15, total: 1234, user: user(), ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(l["likes"], 15); assert_eq!(l["totalLikes"], 1234); assert!(l["user"].get("follower").is_none());
        let txt = |k: &str| Some(pb::CommonMessageData { display_text: Some(pb::Text { key: k.into(), default_pattern: String::new() }), ..Default::default() });
        let f = ev(normalize(&msg("WebcastSocialMessage", pb::WebcastSocialMessage { common: txt("pm_main_follow_message_viewer_2"), user: user(), ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(f["type"], "follow");
        let s = ev(normalize(&msg("WebcastSocialMessage", pb::WebcastSocialMessage { common: txt("pm_mt_guidance_share"), user: user(), ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(s["type"], "share");
        let v = ev(normalize(&msg("WebcastRoomUserSeqMessage", pb::WebcastRoomUserSeqMessage { total: 321, ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(v["viewers"], 321); assert_eq!(v["user"]["id"], "anonimo");
        let sub = ev(normalize(&msg("WebcastSubNotifyMessage", pb::WebcastSubNotifyMessage { user: user(), ..Default::default() }.encode_to_vec()), &[]));
        assert_eq!(sub["type"], "subscribe");
        assert!(matches!(normalize(&msg("WebcastControlMessage", pb::WebcastControlMessage { action: 3, ..Default::default() }.encode_to_vec()), &[]), Out::Ended));
        assert!(matches!(normalize(&msg("WebcastControlMessage", pb::WebcastControlMessage { action: 1, ..Default::default() }.encode_to_vec()), &[]), Out::Skip));
    }
}

// ---------- extra ----------
async fn load_gifts() {
    let gifts = TT.lock().gifts.clone();
    let mut list: Vec<Value> = gifts.iter().filter(|g| truthy(&g["name"])).map(|g| json!({
        "id": g["id"], "name": g["name"], "coins": if g["diamond_count"].is_null() { if g["diamondCount"].is_null() { json!(0) } else { g["diamondCount"].clone() } } else { g["diamond_count"].clone() },
        "image": so(&g["image"]["url_list"][0], &so(&g["icon"]["url_list"][0], ""))
    })).collect();
    list.sort_by(|a, b| n0(&a["coins"]).partial_cmp(&n0(&b["coins"])).unwrap_or(std::cmp::Ordering::Equal));
    let v = Value::Array(list.clone());
    crate::store::save_gifts(&v);
    crate::gifts::set_room(list);
}
async fn poll_followers() {
    let (room, cookies) = { let t = TT.lock(); match t.conn.as_ref() { Some(c) if !c.room_id.is_empty() => (c.room_id.clone(), c.cookies.clone()), _ => return } };
    let mut p = http_params(&device_id()); p.push(("room_id", room));
    let Ok(r) = web_get(&format!("{}/webcast/room/info/", de_prueba("https://webcast.tiktok.com")), &p, &cookies).send().await else { return };
    let Ok(j) = r.json::<Value>().await else { return };
    // Cuándo empezó el directo (en segundos): así el tiempo es el real aunque LiveTok se conecte a mitad.
    let t = n0(&j["data"]["create_time"]);
    if t > 1.5e9 { crate::vivo::set("tiktok", Some((t * 1000.0) as i64), None); }
    let o = if j["data"]["owner"].is_object() { &j["data"]["owner"] } else { &j["owner"] };
    let n = if !o["follow_info"]["follower_count"].is_null() { num(&o["follow_info"]["follower_count"]) } else { num(&o["followInfo"]["followerCount"]) };
    if n.is_finite() && n > 0.0 { ST.lock().set_followers(n); }
}

/// Escribe en el chat del live (requiere sesión configurada y una clave de Euler con plan que lo permita).
pub async fn send_chat(text: &str) -> anyhow::Result<()> {
    let (room, cookies, key, ok) = { let t = TT.lock(); match t.conn.as_ref() { Some(c) => (c.room_id.clone(), c.cookies.clone(), c.api_key.clone(), t.status == "conectado"), None => (String::new(), vec![], String::new(), false) } };
    if !ok { anyhow::bail!("no estás conectado al live"); }
    if !can_chat() { anyhow::bail!("falta la sesión de tu cuenta (Comandos → Chat de TikTok) o reconectar el live después de ponerla"); }
    let r = euler(http().post(format!("{EULER}/webcast/rooms/{}/chat", urlencoding::encode(&room))), &key)
        .header("x-cookie-header", cookie_string(&cookies, false)).json(&json!({ "content": cut(text, 150) })).send().await?;
    let st = r.status().as_u16(); let j: Value = r.json().await.unwrap_or(Value::Null);
    match st {
        200 => Ok(()),
        401 | 403 => anyhow::bail!("hace falta una clave de Euler Stream con un plan de pago que permita escribir"),
        _ => anyhow::bail!("TikTok no aceptó el mensaje ({})", so(&j["message"], &st.to_string())),
    }
}

pub async fn disconnect(silent: bool) {
    let c = TT.lock().conn.take();
    if let Some(c) = c {
        if let Some(h) = c.follow_task { h.abort(); }
        if let Some(tx) = c.ws_tx { let _ = tx.send(()); }
        if let Some(t) = c.task { let _ = tokio::time::timeout(Duration::from_secs(2), t).await; }
    }
    if !silent { set_status("desconectado", json!({})); }
}
