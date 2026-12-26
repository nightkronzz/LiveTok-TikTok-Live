//! Servidor local con panel, overlays, API y WebSocket.
use crate::state::{broadcast, log, logs, BUS, ST};
use crate::util::*;
use crate::{access, agents, bedrock, engine, eventapi, features, gifts, mcmundo, mcserver, nowplaying, obs, sounds, spotify, store, streamerbot, system, tiktok};
use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Query, Request};
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use once_cell::sync::{Lazy, OnceCell};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::net::SocketAddr;
use std::path::PathBuf;
use tokio::sync::broadcast as bc;

pub static PORT: OnceCell<u16> = OnceCell::new();
pub fn port() -> u16 { *PORT.get().unwrap_or(&8787) }
fn media() -> PathBuf { store::data_dir().join("media") }
fn version() -> String { env!("CARGO_PKG_VERSION").into() }
pub fn app_version() -> String { version() }
pub static KICK: Lazy<bc::Sender<bool>> = Lazy::new(|| bc::channel(16).0); // true = solo remotos/agentes, false = todos

// ---------- utilidades de respuesta ----------
pub type R = Result<Response, Response>;
pub fn ok(v: Value) -> R { Ok(Json(if v.is_null() { json!({ "ok": true }) } else { v }).into_response()) }
pub fn err(e: impl std::fmt::Display) -> Response { (StatusCode::BAD_REQUEST, Json(json!({ "error": claro(&e.to_string()) }))).into_response() }
/// Los fallos de red llegan en inglés y con la dirección interna: se cambian por algo que se entienda.
fn claro(e: &str) -> String {
    if e.contains("error sending request") || e.contains("operation timed out") || e.contains("dns error") || e.contains("error decoding response") {
        "No se pudo conectar. Revisa tu internet y vuelve a intentarlo.".into()
    } else { e.to_string() }
}
pub fn body(b: &Bytes) -> Value { let b = b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(b); serde_json::from_slice(b).unwrap_or(Value::Null) } // ignora la marca BOM
pub fn q(m: &HashMap<String, String>, k: &str) -> String { m.get(k).cloned().unwrap_or_default() }

// ---------- red local ----------
pub fn is_lan_ip(ip: &str) -> bool {
    let re = regex::Regex::new(r"^(10|192\.168|172\.(1[6-9]|2\d|3[01]))\.\d{1,3}\.\d{1,3}(\.\d{1,3})?$").unwrap();
    re.is_match(ip) && ip.split('.').count() == 4 && ip.split('.').all(|n| n.parse::<u32>().map_or(false, |x| x <= 255))
}
fn preferred_ip() -> Option<String> { let ip = js(&ST.lock().cfg["settings"]["lan"]["ip"]); if is_lan_ip(&ip) { Some(ip) } else { access::lan_ips().into_iter().next() } }
fn ordered_ips() -> Vec<String> { let all = access::lan_ips(); match preferred_ip() { Some(p) => std::iter::once(p.clone()).chain(all.into_iter().filter(|x| *x != p)).collect(), None => all } }
fn lan_enabled() -> bool { truthy(&ST.lock().cfg["settings"]["lan"]["enabled"]) }
fn bind_host() -> &'static str { if lan_enabled() { "0.0.0.0" } else { "127.0.0.1" } }
static BOUND: Mutex<Option<&'static str>> = Mutex::new(None);
static SHUTDOWN: Lazy<Mutex<Option<tokio::sync::oneshot::Sender<()>>>> = Lazy::new(|| Mutex::new(None));

fn list_media() -> Value {
    let re = regex::Regex::new(r"(?i)\.(png|jpe?g|gif|webp|mp4|webm|mp3|wav|ogg)$").unwrap();
    let mut v: Vec<String> = std::fs::read_dir(media()).map(|d| d.flatten().filter_map(|e| e.file_name().to_str().map(String::from)).filter(|n| re.is_match(n)).collect()).unwrap_or_default();
    v.sort(); json!(v)
}
fn profile_list(cfg: &Value) -> Value { Value::Array(arr(&cfg["profiles"]).iter().map(|p| json!({ "id": p["id"], "name": p["name"], "color": p["color"], "count": arr(&p["rules"]).len() })).collect()) }
fn find_profile(cfg: &Value, id: &str) -> Result<usize, Response> { arr(&cfg["profiles"]).iter().position(|p| js(&p["id"]) == id).ok_or_else(|| err("Perfil no encontrado")) }

// =====================================================================
// TikTok: eventos, estado, reconexión, chat dentro de Minecraft, canciones
// =====================================================================
/// `acabo`: no hay live (terminó o aún no empieza) y se está esperando a que haya uno.
struct Retry { want: bool, timer: Option<tokio::task::JoinHandle<()>>, acabo: bool, vuelta: bool }
static RETRY: Lazy<Mutex<Retry>> = Lazy::new(|| Mutex::new(Retry { want: false, timer: None, acabo: false, vuelta: false }));

pub fn on_tiktok_event(mut ev: Value) {
    if !truthy(&ev["platform"]) { ev["platform"] = json!("tiktok"); if ev["user"].is_object() { ev["user"]["platform"] = json!("tiktok"); } }
    if crate::respuestas::eco(&ev) { return; }
    if js(&ev["type"]) == "gift" && ev["gift"].is_object() { gifts::apply_custom(&mut ev["gift"]); }
    // Cada mensaje lleva un número para poder borrarlo (el de la plataforma, si lo da).
    if js(&ev["type"]) == "chat" && !truthy(&ev["mid"]) { static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0); ev["mid"] = json!(format!("lt{}_{}", to36(now_ms()), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))); }
    let blocked = { let mut st = ST.lock(); st.niveles(&mut ev); st.handle(&ev); st.fuera(&ev) };
    if !blocked { crate::vivo::on_event(&ev); }
    mc_relay(&ev);
    if !blocked { tokio::spawn(song_commands(ev)); }
}
/// Una racha de regalos en marcha: la batalla y el duelo ya la suman y el overlay del chat enseña cómo sube. Las reglas, los puntos y las monedas esperan a que termine.
pub fn on_combo(mut ev: Value) {
    ev["platform"] = json!("tiktok"); ev["user"]["platform"] = json!("tiktok");
    gifts::apply_custom(&mut ev["gift"]);
    let mut st = ST.lock();
    if st.fuera(&ev) { return; }
    st.niveles(&mut ev); st.battle_gift(&ev, false); st.duelo_evento(&ev, false);
    broadcast(json!({ "kind": "combo", "event": ev }));
}
/// Lo que solo se enseña en el chat: stickers, subidas de nivel, preguntas y el mensaje fijado. No cuenta para reglas, puntos ni voz.
pub fn on_chat_extra(mut x: Value) {
    if x["user"].is_object() {
        x["platform"] = json!("tiktok"); x["user"]["platform"] = json!("tiktok");
        let mut como = x.clone(); como["type"] = json!("chat"); // quien está silenciado o bloqueado tampoco sale aquí
        if ST.lock().fuera(&como) { return; }
    }
    if js(&x["type"]) == "fija" { crate::vivo::fija(&mut x); } else { crate::vivo::on_event(&x); }
    broadcast(json!({ "kind": "chatx", "e": x }));
}
/// Estado de Kick o Twitch (para el panel y los overlays).
pub fn on_platform_status(p: &str, s: Value) {
    let s = if p == "twitch" { spread(&s, crate::twitch::auth_view()) } else { s };
    broadcast(json!({ "kind": "pstatus", "platform": p, "status": s }));
    let st = js(&s["status"]);
    match st.as_str() { "conectando" => crate::sesion::espera(p), "conectado" => crate::sesion::conecta(p), _ => {} }
    // Al volver de un corte no se abre otra vez el chat que se haya cerrado.
    static SEGUIDAS: Mutex<Vec<String>> = Mutex::new(vec![]);
    let nueva = { let mut c = SEGUIDAS.lock(); match st.as_str() { "conectado" if !c.iter().any(|x| x == p) => { c.push(p.into()); true } "desconectado" => { c.retain(|x| x != p); false } _ => false } };
    if nueva { crate::flotante::al_conectar(p); }
    if ["conectado", "error", "desconectado"].contains(&st.as_str()) {
        let name = if p == "kick" { "Kick" } else { "Twitch" };
        log(format!("{name}: {st}{}{}", if truthy(&s["channel"]) { format!(" ({})", js(&s["channel"])) } else { String::new() }, if truthy(&s["error"]) { format!(" – {}", js(&s["error"])) } else { String::new() }));
    }
}
/// Se cortó el directo de TikTok y va a volver a conectar solo.
pub fn reconecta() -> bool { let r = RETRY.lock(); r.timer.is_some() && !r.acabo }
pub fn on_tiktok_status(s: Value) {
    broadcast(spread(&json!({ "kind": "status" }), s.clone()));
    let st = js(&s["status"]);
    log(format!("TikTok: {st}{}{}", if truthy(&s["error"]) { format!(" – {}", js(&s["error"])) } else { String::new() }, if truthy(&s["roomId"]) { format!(" (sala {})", js(&s["roomId"])) } else { String::new() }));
    ST.lock().live = st == "conectado";
    if st == "live terminado" && crate::vivo::fijo().is_some() { on_chat_extra(json!({ "type": "fija", "quita": true })); }
    let mut r = RETRY.lock();
    if st == "conectado" { if !r.vuelta { tokio::spawn(async { crate::flotante::al_conectar("tiktok") }); } r.vuelta = true; }
    if st == "live terminado" { r.acabo = true; }
    // Si se corta mientras el usuario quería estar conectado, LiveTok vuelve solo.
    if r.want && st == "desconectado" && r.timer.is_none() { let espera = r.acabo; r.timer = Some(tokio::spawn(vuelve(espera, 20 * 60))); }
    let sigue = r.want; drop(r);
    match st.as_str() { "conectado" => crate::platforms::acompana(), "live terminado" | "esperando" => crate::platforms::suelta(), "desconectado" if !sigue => crate::platforms::suelta(), _ => {} }
}
/// Segundos hasta el próximo intento. Un corte se reintenta enseguida; a que haya live se espera con calma.
fn pausa_de(espera: bool, n: u64) -> u64 { if espera { if n <= 20 { 30 } else { 60 } } else { (5 * n).min(30) } }
/// Vuelve a conectar con TikTok. Con `espera` no hay live: se mira de vez en cuando (hasta `tope` segundos) si empezó uno.
async fn vuelve(mut espera: bool, tope: u64) {
    let (mut n, mut lleva) = (0u64, 0u64);
    let ajustes = || { let st = ST.lock(); (js(&st.cfg["settings"]["username"]), js(&st.cfg["settings"]["apiKey"]), st.cfg["features"]["chatbot"].clone()) };
    loop {
        if espera && n == 0 { RETRY.lock().acabo = true; tiktok::avisa("esperando"); }
        n += 1;
        let s = pausa_de(espera, n);
        if if espera { lleva + s > tope } else { n > 20 } {
            { let mut r = RETRY.lock(); r.want = false; r.timer = None; }
            log(if espera { "TikTok: no ha empezado ningún live. Pulsa Conectar cuando empieces." } else { "TikTok: no se pudo volver a conectar. Pulsa Conectar para probar otra vez." });
            return tiktok::avisa("desconectado");
        }
        tokio::time::sleep(std::time::Duration::from_millis(s * 1000 / if cfg!(feature = "prueba") { crate::tiktok::prisa() } else { 1 })).await; lleva += s;
        let (u, k, c) = ajustes();
        match tiktok::hay_live(&u).await {
            Some(false) => { if !espera { espera = true; n = 0; lleva = 0; } continue; }
            None if espera => continue, // TikTok no contesta: no se insiste
            _ => {}
        }
        RETRY.lock().acabo = false;
        log(if espera { "TikTok: empezó el live, conectando…".into() } else { format!("TikTok: reintentando conexión ({n})…") });
        if tiktok::connect(&u, &k, &c, true).await.is_err() { continue; }
        RETRY.lock().timer = None;
        // Si se volvió a cortar mientras terminaba, el aviso llegó con este intento todavía en marcha.
        if tiktok::status() == "conectado" || !RETRY.lock().want { return; }
        let acabo = { let mut r = RETRY.lock(); if r.timer.is_some() { return; } r.timer = Some(tokio::spawn(std::future::pending())); r.acabo };
        espera = acabo; n = 0; lleva = 0;
    }
}
/// Lo pide el usuario: se olvida cualquier intento anterior. Si aún no hay live, LiveTok espera y se conecta solo.
async fn conecta_tiktok(u: &str, k: &str, c: &Value) -> anyhow::Result<Value> {
    { let mut r = RETRY.lock(); r.want = true; r.acabo = false; r.vuelta = false; if let Some(t) = r.timer.take() { t.abort(); } }
    if tiktok::hay_live(u).await == Some(false) {
        tiktok::disconnect(true).await;
        let mut r = RETRY.lock(); if r.want && r.timer.is_none() { r.timer = Some(tokio::spawn(vuelve(true, 4 * 3600))); }
        return Ok(json!({ "esperando": true }));
    }
    tiktok::connect(u, k, c, false).await
}

// Chat de TikTok dentro de Minecraft (con el nombre de cada usuario). Cola limitada para no saturar RCON.
struct McQ { q: VecDeque<String>, busy: bool, pause_until: i64 }
static MCQ: Lazy<Mutex<McQ>> = Lazy::new(|| Mutex::new(McQ { q: VecDeque::new(), busy: false, pause_until: 0 }));
/// El servidor vuelve a estar listo: el chat no espera a que pase el descanso.
pub fn mc_despierta() { MCQ.lock().pause_until = 0; }
fn mc_clean(s: &Value) -> String {
    let t = if s.is_null() { String::new() } else { js(s) };
    let t: String = t.chars().map(|c| if (c as u32) < 0x20 || c == '§' { ' ' } else { c }).collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn mc_relay(ev: &Value) {
    let (o, blocked, bedrock_mode) = { let st = ST.lock(); (st.cfg["settings"]["mcChat"].clone(), st.fuera(ev), js(&st.cfg["settings"]["mcMode"]) == "bedrock") };
    if !truthy(&o["enabled"]) || blocked || now_ms() < MCQ.lock().pause_until { return; }
    if bedrock_mode && !bedrock::connected() { return; }
    let who_v = if truthy(&ev["user"]["nick"]) { ev["user"]["nick"].clone() } else if truthy(&ev["user"]["id"]) { ev["user"]["id"].clone() } else { json!("?") };
    let who = cut(&mc_clean(&who_v), 24);
    let msg = match js(&ev["type"]).as_str() {
        "chat" => cut(&mc_clean(&ev["comment"]), 180),
        "gift" if o["gifts"] != json!(false) => format!("🎁 envió {}× {}", so(&ev["gift"]["count"], "1"), mc_clean(&ev["gift"]["name"])),
        "follow" if o["follows"] != json!(false) => "❤ ¡te sigue!".into(),
        "share" if o["follows"] != json!(false) => "↗ compartió el directo".into(),
        _ => String::new(),
    };
    if msg.is_empty() { return; }
    let cmd = if bedrock_mode { format!("tellraw @a {}", json!({ "rawtext": [{ "text": format!("§8[§d♪ TikTok§8] §b{who}§8: §f{msg}") }] })) } else { format!("lt chat {} {msg}", who.split_whitespace().collect::<Vec<_>>().join("_")) };
    let start = { let mut m = MCQ.lock(); if m.q.len() > 20 { m.q.pop_front(); } m.q.push_back(cmd); if m.busy { false } else { m.busy = true; true } };
    if start {
        tokio::spawn(async {
            loop {
                let Some(c) = ({ let mut m = MCQ.lock(); let c = m.q.pop_front(); if c.is_none() { m.busy = false; } c }) else { break };
                if engine::minecraft(&c).await.is_err() { let mut m = MCQ.lock(); m.q.clear(); m.pause_until = now_ms() + 30000; m.busy = false; break; } // sin servidor: reintenta en 30 s
                tokio::time::sleep(std::time::Duration::from_millis(120)).await;
            }
        });
    }
}
// Comandos de canciones (Spotify).
async fn song_commands(ev: Value) {
    if js(&ev["type"]) != "chat" { return; }
    let c = ST.lock().cfg["features"]["commands"].clone();
    let (k, rest) = crate::respuestas::parte(&crate::respuestas::limpio(&js(&ev["comment"]), &so(&ev["para"], "")));
    let is = |n: &str| crate::respuestas::es(&k, &c[n]);
    let u = &ev["user"];
    let result: Option<String> = if is("songPlay") { spotify::play(u, &rest).await.unwrap_or_else(|e| Some(e.to_string())) }
        else if is("songRevoke") { spotify::revoke_chat(u) }
        else if is("songSkip") { spotify::skip(u).await.unwrap_or_else(|e| Some(e.to_string())) } else { None };
    if let Some(r) = result { ST.lock().bot("song", json!({ "result": r }), u); }
}

// =====================================================================
// Acceso y WebSocket
// =====================================================================
async fn guard(ConnectInfo(addr): ConnectInfo<SocketAddr>, req: Request, next: Next) -> Response {
    let lan = ST.lock().cfg["settings"]["lan"].clone();
    let a = access::check(req.headers(), req.uri(), addr.ip(), port(), &lan);
    if !a.ok { return (StatusCode::FORBIDDEN, Html(access::denied_html(a.reason))).into_response(); }
    let mut res = next.run(req).await;
    // La clave llega una vez en la URL (?key=…) y se guarda en una cookie para el resto de peticiones de esa página.
    if a.remote && a.key_from_query {
        if let Ok(v) = format!("lt_key={}; Path=/; HttpOnly; SameSite=Strict; Max-Age=31536000", urlencoding::encode(&js(&lan["token"]))).parse() { res.headers_mut().append(header::SET_COOKIE, v); }
    }
    res
}

async fn ws_route(up: WebSocketUpgrade, ConnectInfo(addr): ConnectInfo<SocketAddr>, uri: Uri, headers: HeaderMap) -> Response {
    if access::query_param(&uri, "role") == "musica" { return if addr.ip().is_loopback() { up.max_message_size(16 * 1024).on_upgrade(crate::youtube::conexion) } else { StatusCode::FORBIDDEN.into_response() }; }
    if access::query_param(&uri, "role") == "minecraft" { return crate::mcenlace::entra(up, addr.ip(), &headers); }
    let agent = access::query_param(&uri, "role") == "agent";
    let lan = ST.lock().cfg["settings"]["lan"].clone();
    let remote = access::check(&headers, &uri, addr.ip(), port(), &lan).remote;
    let overlay = access::query_param(&uri, "ov");
    let name = { let n: String = access::query_param(&uri, "name").chars().filter(|c| c.is_ascii_alphanumeric() || " _.-".contains(*c)).collect(); let n = cut(&n, 40); if n.is_empty() { "PC".to_string() } else { n } };
    up.on_upgrade(move |ws| async move { if agent { agent_socket(ws, name, access::ip_text(addr.ip())).await } else { client_socket(ws, remote, overlay).await } })
}

/// `overlay`: qué overlay es (vacío = panel). Recibe su diseño al conectar y cada vez que se edita.
async fn client_socket(mut ws: WebSocket, remote: bool, overlay: String) {
    let mut rx = BUS.subscribe();
    let mut kick = KICK.subscribe();
    if !overlay.is_empty() && ws.send(Message::text(crate::overlays::hello(&overlay).to_string())).await.is_err() { return; }
    let first = [json!({ "kind": "status", "status": tiktok::status() }), json!({ "kind": "mcstatus", "status": mcserver::status() }),
        json!({ "kind": "bedrock", "connected": bedrock::connected() }), spread(&json!({ "kind": "songs" }), spotify::songs_state()),
        json!({ "kind": "extras", "extras": ST.lock().extras_view() }), { let st = ST.lock(); json!({ "kind": "timer", "remaining": jn(st.timer_remaining.ceil()), "running": st.timer_running }) }, json!({ "kind": "days", "days": ST.lock().cfg["features"]["days"] }), json!({ "kind": "destaca", "d": ST.lock().destacado() }), { let st = ST.lock(); st.energia_vista() }, json!({ "kind": "pstatus", "platform": "kick", "status": crate::platforms::status("kick") }),
        json!({ "kind": "pstatus", "platform": "twitch", "status": spread(&crate::platforms::status("twitch"), crate::twitch::auth_view()) })];
    let mas = { let st = ST.lock(); let mut l = vec![st.battle_view()]; l.extend(crate::escena::primero(&st, &overlay)); l.extend(crate::vivo::fijo().map(|e| json!({ "kind": "chatx", "e": e }))); l };
    let _open = crate::overlays::opened(&overlay);
    for m in first.into_iter().chain(mas) { if ws.send(Message::text(m.to_string())).await.is_err() { return; } }
    ST.lock().push_stats();
    // Latido: si deja de llegar (el otro PC se durmió, se cayó la red), el overlay lo nota y vuelve a conectar.
    let mut beat = tokio::time::interval(std::time::Duration::from_secs(8));
    loop {
        tokio::select! {
            _ = beat.tick() => if ws.send(Message::text(r#"{"kind":"latido"}"#)).await.is_err() { break },
            m = rx.recv() => match m { Ok(s) if !overlay.is_empty() && s.starts_with(r#"{"kind":"diseno""#) => if ws.send(Message::text(crate::overlays::changed(&overlay).to_string())).await.is_err() { break },
                Ok(s) => if ws.send(Message::text(s.to_string())).await.is_err() { break }, Err(bc::error::RecvError::Lagged(_)) => {}, Err(_) => break },
            r = ws.recv() => match r { Some(Ok(_)) => {}, _ => break },
            k = kick.recv() => if let Ok(only_remote) = k { if !only_remote || remote { break } },
        }
    }
}

async fn agent_socket(mut ws: WebSocket, name: String, ip: String) {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let id = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    agents::AGENTS.lock().push(agents::Agent { id, name: name.clone(), ip: ip.clone(), voices: vec![], tx });
    log(format!("🖥 Agente conectado: {name} ({ip})"));
    agents::push();
    let mut kick = KICK.subscribe();
    loop {
        tokio::select! {
            out = rx.recv() => match out { Some(s) => if ws.send(Message::text(s)).await.is_err() { break }, None => break },
            r = ws.recv() => match r {
                Some(Ok(Message::Text(t))) => {
                    if let Ok(m) = serde_json::from_str::<Value>(&t) {
                        if js(&m["kind"]) == "agentHello" && m["voices"].is_array() {
                            if let Some(a) = agents::AGENTS.lock().iter_mut().find(|a| a.id == id) { a.voices = arr(&m["voices"]).iter().map(js).take(100).collect(); }
                        }
                    }
                    agents::push();
                }
                Some(Ok(_)) => {}, _ => break,
            },
            _ = kick.recv() => break,
        }
    }
    agents::AGENTS.lock().retain(|a| a.id != id);
    log(format!("🖥 Agente desconectado: {name}"));
    agents::push();
}

// =====================================================================
// Rutas
// =====================================================================
macro_rules! h { ($e:expr) => { match (async { $e }).await { Ok(v) => ok(v), Err(e) => Err(err(e)) } } }
pub(crate) use h;

fn sync_bedrock() { let (mode, p) = { let st = ST.lock(); (js(&st.cfg["settings"]["mcMode"]), nd(&st.cfg["settings"]["bedrockPort"], 19131.0) as u16) }; if mode == "bedrock" { bedrock::listen(p) } else { bedrock::close() } }
fn sync_event_api() { let (on, p, lan) = { let st = ST.lock(); (truthy(&st.cfg["features"]["eventApi"]["enabled"]), n0(&st.cfg["features"]["eventApi"]["port"]) as u16, truthy(&st.cfg["settings"]["lan"]["enabled"])) }; if on { eventapi::listen(p, lan, port()) } else { eventapi::close() } }

pub fn router() -> Router {
    let api = Router::new()
        .route("/api/state", get(state))
        .route("/api/settings", put(settings))
        .route("/api/rules", put(rules))
        .route("/api/profiles", post(profile_new))
        .route("/api/profiles/{id}", put(profile_edit).delete(profile_del))
        .route("/api/profiles/{id}/activate", post(profile_activate))
        .route("/api/presets/{id}/apply", post(preset_apply))
        .route("/api/presets/{id}/setup", post(preset_setup))
        .route("/api/inicio", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::inicio::estado().await) })
            .put(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move { here(a)?; h!(crate::inicio::pon(truthy(&body(&b)["activo"])).await) }))
        .route("/api/overlays/recarga", post(|b: Bytes| async move { h!(crate::overlays::recarga(&so(&body(&b)["id"], "")).await) }))
        .route("/api/overlays", put(|b: Bytes| async move { h!(crate::overlays::save(&body(&b)).map(|_| Value::Null)) }))
        .route("/api/goals", put(goals))
        .route("/api/wheels", put(wheels))
        .route("/api/copias", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; ok(crate::copias::vista()) }).post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move { here(a)?; h!(crate::copias::op(&body(&b))) }))
        .route("/api/luces", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; ok(crate::luces::vista()) }).post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move { here(a)?; h!(crate::luces::op(&body(&b)).await) }))
        .route("/api/luces/busca", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::luces::busca().await) }))
        .route("/api/destaca", post(|b: Bytes| async move { ST.lock().destaca(&body(&b)); ok(Value::Null) }))
        .route("/api/regla/{id}/prueba", post(regla_prueba))
        .route("/api/mc/voto", post(|b: Bytes| async move { h!(ST.lock().modo_vota(&body(&b)).map(|_| Value::Null)) }))
        .route("/api/usuarios.csv", get(usuarios_csv))
        .route("/api/export", get(export))
        .route("/api/import", post(import))
        .route("/api/connect", post(connect))
        .route("/api/disconnect", post(disconnect))
        .route("/api/platforms", get(|| async { ok(crate::platforms::all_status()) }))
        .route("/api/kick/connect", post(|b: Bytes| async move { crate::platforms::a_mano("kick", true); kick_connect(b).await }))
        .route("/api/kick/disconnect", post(|| async { crate::platforms::a_mano("kick", false); crate::kick::disconnect(false).await; ok(Value::Null) }))
        .route("/api/twitch/connect", post(|b: Bytes| async move { crate::platforms::a_mano("twitch", true); twitch_connect(b).await }))
        .route("/api/twitch/disconnect", post(|| async { crate::platforms::a_mano("twitch", false); crate::twitch::disconnect(false).await; ok(Value::Null) }))
        .route("/api/twitch/login", post(|| async { h!(crate::twitch::login_start().await) }))
        .route("/api/twitch/logout", post(|| async { crate::twitch::logout(); ok(Value::Null) }))
        .route("/api/connect-all", post(connect_all))
        .route("/api/moderar", get(|| async { ok(crate::moderar::vista()) }).post(|b: Bytes| async move { h!(crate::moderar::haz(&body(&b)).await) }))
        // La ventana del chat flotante solo se maneja desde el PC en el que está.
        .route("/api/flotante", get(|| async { ok(crate::flotante::estado()) }).post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move {
            if !a.ip().is_loopback() { return Err(err("El chat flotante se abre desde el PC donde está LiveTok")); }
            h!(crate::flotante::op(&body(&b)))
        }))
        .route("/api/duelo", get(|| async { ok(crate::duelo::estado()) }).post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move { here(a)?; h!(crate::duelo::op(&body(&b))) }))
        .route("/api/live", get(|| async { ok(crate::vivo::view()) }))
        .route("/api/lives", get(|| async { h!(crate::presencia::lives().await) }))
        .route("/api/anuncios", get(|| async { h!(crate::presencia::anuncios().await) })
            .post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move { here(a)?; h!(crate::presencia::anuncio_pon(&body(&b)).await) }))
        .route("/api/anuncios/{id}", delete(|ConnectInfo(a): ConnectInfo<SocketAddr>, Path(id): Path<i64>| async move { here(a)?; h!(crate::presencia::anuncio_quita(id).await) }))
        .route("/api/panel", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::presencia::panel().await) }))
        .route("/api/privacidad", post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move {
            here(a)?;
            let v = body(&b);
            let out = { let mut st = ST.lock(); let p = spread(&st.cfg["settings"]["privacidad"], json!({}));
                let mut p = if p.is_object() { p } else { json!({}) };
                for k in ["lives", "uso"] { if v[k].is_boolean() { p[k] = v[k].clone(); } }
                if v["condiciones"].is_number() { p["condiciones"] = v["condiciones"].clone(); }
                st.cfg["settings"]["privacidad"] = p.clone(); store::save_now(&st); p };
            crate::presencia::changed();
            ok(out)
        }))
        .route("/api/gifts", get(|| async { ok(gifts::list()) }))
        .route("/api/gifts/refresh", post(gifts_refresh))
        .route("/api/simulate", post(simulate))
        .route("/api/test-action", post(test_action))
        .route("/api/queue/clear", post(|| async { ok(json!({ "cleared": ST.lock().clear_queue() })) }))
        .route("/api/minecraft/test", post(|| async { h!(engine::minecraft("list").await.map(|r| json!({ "result": r }))) }))
        .route("/api/minecraft/command", post(|b: Bytes| async move { let c = so(&body(&b)["command"], ""); h!(engine::minecraft(&c).await.map(|r| json!({ "result": r }))) }))
        .route("/api/mc/status", get(|| async { ok(spread(&mcserver::status(), json!({ "log": mcserver::lines(400) }))) }))
        .route("/api/mc/install", post(mc_install))
        .route("/api/mc/eula", post(|b: Bytes| async move { if body(&b)["accept"] != json!(true) { return Err(err("Debes aceptar el EULA")); } mcserver::accept_eula(); ok(Value::Null) }))
        .route("/api/mc/config", put(mc_config))
        .route("/api/mc/start", post(mc_start))
        .route("/api/mc/stop", post(|| async { mcserver::stop().await; ok(Value::Null) }))
        .route("/api/mc/command", post(|b: Bytes| async move { let c = so(&body(&b)["command"], ""); h!(mcserver::command(&c).await.map(|_| Value::Null)) }))
        .route("/api/mc/op", post(mc_op))
        .route("/api/mc/plugins/search", get(|Query(m): Query<HashMap<String, String>>| async move { h!(mcserver::search_plugins(&q(&m, "q")).await) }))
        .route("/api/mc/plugins/install", post(|b: Bytes| async move { let id = so(&body(&b)["id"], ""); h!(mcserver::install_plugin(&id).await.map(|n| json!(n))) }))
        .route("/api/mc/plugins/{name}", delete(|Path(n): Path<String>| async move { h!(mcserver::remove_plugin(&n).map(|_| Value::Null)) }))
        .route("/api/mc/open-folder", post(|| async { mcserver::open_folder(); ok(Value::Null) }))
        .route("/api/mc/mundo", get(|| async { let s = tokio::task::spawn_blocking(mcmundo::semilla).await.ok().flatten(); ok(json!({ "copias": mcmundo::copias(), "semilla": s.map(|x| x.to_string()) })) }).post(|b: Bytes| async move { let v = body(&b); h!(mcmundo::nuevo(&v).await) }))
        .route("/api/mc/copia", post(|| async { h!(mcmundo::copia_ahora().await.map(|_| Value::Null)) }))
        .route("/api/mc/copia/{id}", post(|Path(i): Path<String>| async move { h!(mcmundo::restaura(&i).await) }).delete(|Path(i): Path<String>| async move { h!(tokio::task::spawn_blocking(move || mcmundo::borra(&i)).await.unwrap_or_else(|e| Err(e.into())).map(|_| Value::Null)) }))
        .route("/api/mc/regla", post(mc_regla))
        .route("/api/mc/juegos", get(|| async { ok(tokio::task::spawn_blocking(mcmundo::juegos).await.unwrap_or(json!([]))) }).post(|b: Bytes| async move { let r = so(&body(&b)["ruta"], ""); h!(tokio::task::spawn_blocking(move || mcmundo::instala_en(&r)).await.unwrap_or_else(|e| Err(e.into())).map(|c| json!({ "changed": c }))) }))
        // Para el servidor de otro sitio: el archivo del mod a mano y la unión con el Minecraft de otro PC.
        .route("/api/mc/jar", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(mcmundo::jar_a_mano().map(|p| { let _ = std::process::Command::new("explorer.exe").arg("/select,").arg(&p).spawn(); json!({ "archivo": mcserver::mod_nombre() }) })) }))
        .route("/api/mc/vincular", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move {
            here(a)?; if !lan_enabled() { return Err(err("Activa primero la red local")); }
            let Some(ip) = preferred_ip() else { return Err(err("Este PC no está conectado a ninguna red")) };
            ok(json!({ "orden": format!("/livetok {ip}{} {}", if port() == 8787 { String::new() } else { format!(":{}", port()) }, crate::mcenlace::codigo()), "minutos": 10 }))
        }))
        .route("/mod", get(mod_pagina))
        .route("/mod/{f}", get(|| async { send_file(Some(crate::assets::MOD_JAR.to_vec()), &mcserver::mod_nombre(), "application/java-archive") }))
        .route("/api/mc/addon.mcpack", get(|| async { send_file(crate::assets::get("recursos/LiveTok.mcpack").map(|c| c.into_owned()), "LiveTok.mcpack", "application/zip") }))
        .route("/api/mc/lt", post(mc_lt))
        .route("/api/mc/modo", get(modo_get))
        .route("/api/mc/modo/{id}", put(modo_put).post(modo_post))
        .route("/api/obs/scenes", get(|| async { let c = ST.lock().cfg["settings"]["obs"].clone(); h!(obs::list_scenes(&c).await) }))
        .route("/api/media", get(|| async { ok(list_media()) }).post(media_upload).layer(DefaultBodyLimit::max(200 * 1024 * 1024)))
        .route("/api/sounds/search", get(|Query(m): Query<HashMap<String, String>>| async move { h!(sounds::search_sounds(&q(&m, "q"), page(&m)).await) }))
        .route("/api/sounds/list/{kind}", get(|Path(k): Path<String>, Query(m): Query<HashMap<String, String>>| async move { h!(sounds::list_sounds(&k, page(&m)).await) }))
        .route("/api/sounds/add", post(sound_add))
        .route("/api/media/{name}", delete(|Path(n): Path<String>| async move { let _ = std::fs::remove_file(media().join(sounds::base_name(&n))); ok(list_media()) }))
        .route("/api/media/open-folder", post(|| async { let _ = std::fs::create_dir_all(media()); let _ = std::process::Command::new("explorer.exe").arg(media()).spawn(); ok(Value::Null) }))
        .route("/api/voices", get(voices))
        .route("/api/support", get(|| async { ok(crate::support::get().await) }))
        // Abre un enlace externo en el navegador del PC (la ventana de la app no puede abrir pestañas nuevas).
        .route("/api/roblox", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::roblox::status(false).await) }))
        .route("/api/roblox/game", post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move { here(a)?; roblox_game(b).await }))
        .route("/api/roblox/code", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::roblox::status(true).await) }))
        .route("/api/open", post(|ConnectInfo(a): ConnectInfo<SocketAddr>, Json(b): Json<Value>| async move {
            here(a)?;
            let url = js(&b["url"]).trim().to_string();
            let ok_url = reqwest::Url::parse(&url).ok().filter(|u| (u.scheme() == "https" || u.scheme() == "http") && !matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "[::1]") | None));
            match ok_url { Some(u) => { let _ = tauri_plugin_opener::open_url(u.as_str(), None::<&str>); ok(Value::Null) } None => Err((StatusCode::BAD_REQUEST, Json(json!({ "error": "Enlace no válido" }))).into_response()) }
        }))
        .route("/api/voices/all", get(|| async {
            let win = system::list_voices().await;
            ok(json!({ "windows": win,
                "tiktok": crate::tts::TIKTOK.iter().map(|(id, n, g)| json!({ "id": format!("tiktok:{id}"), "name": n, "group": g })).collect::<Vec<_>>(),
                "effects": crate::tts::EFFECTS.iter().map(|(id, n)| json!({ "id": id, "name": n })).collect::<Vec<_>>() }))
        }))
        .route("/api/voices/preview", post(|b: Bytes| async move {
            let v = body(&b);
            let voice = js(&v["voice"]);
            let text = cut(&so(&v["text"], "Hola, así suena esta voz en tu directo"), 200);
            let w = crate::tts::render(&text, &voice, n0(&v["rate"]), &so(&v["pitch"], "medium"), nd(&v["volume"], 100.0)).await.map_err(err)?;
            tokio::spawn(crate::tts::play(w));
            ok(Value::Null)
        }))
        .route("/api/points", get(|| async { ok(ST.lock().top(100)) }))
        .route("/api/points/reset", post(|b: Bytes| async move { let v = body(&b); { let c = ST.lock().cfg.clone(); crate::copias::antes(&c); } ST.lock().reset_points(&so(&v["mode"], "all"), nd(&v["days"], 30.0)); ok(Value::Null) }))
        .route("/api/session/reset", post(|| async {
            // En pleno live, lo que queda se sigue apuntando como otro resumen.
            let sigue = crate::sesion::en_vivo(); let mut st = ST.lock(); st.reset_session();
            if sigue { let t = json!(now_ms()); st.extra["vivoIni"] = t.clone(); st.extra["vivoFin"] = t; }
            ok(Value::Null)
        }))
        .route("/api/features", get(features_get).put(features_put))
        .route("/api/timer/values", get(|| async { ok(ST.lock().timer_values()) }))
        .route("/api/timer/{op}", post(|Path(op): Path<String>, b: Bytes| async move { ok(ST.lock().timer_control(&op, n0(&body(&b)["seconds"]))) }))
        .route("/api/drop/start", post(|b: Bytes| async move { let v = body(&b); let v = if v.is_object() { v } else { json!({}) }; ok(ST.lock().start_drop(&v)) }))
        .route("/api/drop/stop", post(|| async { ST.lock().end_drop(); ok(Value::Null) }))
        .route("/api/match/{op}", post(|Path(op): Path<String>, b: Bytes| async move { let v = body(&b); let mut st = ST.lock(); match op.as_str() { "start" => st.start_match(&v["title"], n0(&v["seconds"])), "end" => st.end_match(), _ => st.reset_match() } ok(Value::Null) }))
        .route("/api/battle/{op}", post(|Path(op): Path<String>, b: Bytes| async move { let v = body(&b); let mut st = ST.lock(); match op.as_str() { "start" => st.start_battle(&v["seconds"]), "end" => st.end_battle(), _ => st.reset_battle() } ok(Value::Null) }))
        // Extras: victorias, encuesta, sprint de likes, bonificación, captcha y ruletas de rareza.
        .route("/api/extras", get(|| async { ok(ST.lock().extras_view()) }))
        .route("/api/wins", post(|b: Bytes| async move { let v = body(&b); ok(ST.lock().wins_op(&so(&v["op"], "win"), n0(&v["amount"]))) }))
        .route("/api/poll/start", post(|b: Bytes| async move { let v = body(&b); h!(ST.lock().poll_start(&v).map(|_| Value::Null)) }))
        .route("/api/poll/close", post(|| async { ST.lock().poll_close(); ok(Value::Null) }))
        .route("/api/frenzy/start", post(|b: Bytes| async move { let v = body(&b); ST.lock().frenzy_start(nd(&v["target"], 5000.0), nd(&v["seconds"], 30.0), &v["rule"]); ok(Value::Null) }))
        .route("/api/frenzy/stop", post(|| async { ST.lock().frenzy_end(false); ok(Value::Null) }))
        .route("/api/bonus/start", post(|b: Bytes| async move { let v = body(&b); ST.lock().bonus_start(nd(&v["mult"], 2.0), nd(&v["seconds"], 60.0)); ok(Value::Null) }))
        .route("/api/bonus/stop", post(|| async { ST.lock().bonus_stop(); ok(Value::Null) }))
        .route("/api/captcha/start", post(|b: Bytes| async move {
            let v = body(&b); let id = ST.lock().captcha_start(&so(&v["type"], "random"), &json!({ "id": "streamer", "nick": so(&v["nick"], "Prueba"), "avatar": "" }));
            if v["window"] != json!(false) { crate::captcha_window(true); }
            ok(json!({ "id": id })) }))
        .route("/api/captcha/solve", post(|b: Bytes| async move { let v = body(&b); let done = ST.lock().captcha_solve(&js(&v["id"])); if done { crate::captcha_window(false); } ok(json!({ "ok": done })) }))
        .route("/api/spinner/test", post(|b: Bytes| async move {
            let v = body(&b);
            let picked = ST.lock().spinner_pick(&v["id"]);
            let Some((sp, idx)) = picked else { return Err(err("No hay ruleta de rareza configurada")) };
            let user = json!({ "id": "streamer", "nick": "Prueba", "avatar": "" });
            let secs = nd(&sp["seconds"], 6.0);
            broadcast(json!({ "kind": "spinner", "spinner": sp, "index": idx, "seconds": jn(secs), "user": user, "screen": 1 }));
            if truthy(&v["run"]) {
                let rule = sp["items"][idx]["rule"].clone();
                tokio::spawn(async move { tokio::time::sleep(std::time::Duration::from_millis((secs * 1000.0) as u64 + 400)).await; if truthy(&rule) { ST.lock().run_rule(&rule, None); } });
            }
            ok(json!({ "index": idx, "item": sp["items"][idx] })) }))
        .route("/api/goal/control", post(|b: Bytes| async move { let v = body(&b); h!(ST.lock().control_goal(&js(&v["id"]), &js(&v["op"]), &v["amount"]).map(|_| Value::Null)) }))
        .route("/api/sound/play", post(|b: Bytes| async move { let v = body(&b); let st = ST.lock(); match arr(&st.cfg["features"]["sounds"]["list"]).iter().find(|x| x["id"] == v["id"]) { Some(s) => { st.play_sound(s); ok(Value::Null) }, None => Err(err("Sonido no encontrado")) } }))
        .route("/api/likeathon/reset", post(|| async { let mut st = ST.lock(); st.top_likers.clear(); st.push_stats(); ok(Value::Null) }))
        .route("/api/respuestas", get(|| async { let t = crate::twitch::auth_view(); let v = ST.lock().respuestas_vista(); ok(spread(&v, json!({ "twitch": t }))) }))
        .route("/api/respuestas/prueba", post(|b: Bytes| async move { ok(ST.lock().respuestas_prueba(truthy(&body(&b)["fuera"]))) }))
        // La cuenta de Kick: solo desde este PC.
        .route("/api/kick/login", post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move { here(a)?; let v = body(&b); h!(crate::kickbot::empieza(&so(&v["id"], ""), &so(&v["secreto"], "")).map(|u| { crate::kickbot::abre(&u); json!({ "url": u }) })) }))
        .route("/api/kick/logout", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; crate::kickbot::quita(); crate::respuestas::avisa(); ok(Value::Null) }))
        .route("/kick/callback", get(|Query(m): Query<HashMap<String, String>>| async move {
            match crate::kickbot::termina(&q(&m, "code"), &q(&m, "state"), &q(&m, "error")).await { Ok(c) => { crate::respuestas::enciende("kick"); auth_page(true, &format!("Kick vinculado ({c})")) } Err(e) => auth_page(false, &claro(&e.to_string())) }
        }))
        .route("/api/users", get(|Query(m): Query<HashMap<String, String>>| async move { let st = ST.lock(); ok(json!({ "total": st.user_count(), "list": st.user_list(&q(&m, "q"), &if q(&m, "sort").is_empty() { "points".into() } else { q(&m, "sort") }, 200) })) }))
        .route("/api/users/levels", get(|| async { ok(ST.lock().level_table(40)) }))
        .route("/api/users/tx", get(|Query(m): Query<HashMap<String, String>>| async move { ok(ST.lock().transactions(300, &q(&m, "id"))) }))
        .route("/api/users/halve", post(|b: Bytes| async move { { let c = ST.lock().cfg.clone(); crate::copias::antes(&c); } ST.lock().halve(&body(&b)["percent"]); ok(Value::Null) }))
        .route("/api/users/{id}", get(|Path(id): Path<String>| async move { ok(ST.lock().user_get(&id)) }).put(|Path(id): Path<String>, b: Bytes| async move { h!(ST.lock().user_set(&id, &body(&b)["points"])) }).delete(|Path(id): Path<String>| async move { ST.lock().user_remove(&id); ok(Value::Null) }))
        .route("/api/challenge/start", post(|b: Bytes| async move { h!(ST.lock().start_challenge(&body(&b)["name"])) }))
        .route("/api/challenge/end", post(|b: Bytes| async move { h!(ST.lock().end_challenge(truthy(&body(&b)["keep"]))) }))
        .route("/api/streamerbot/actions", get(|| async { h!(streamerbot::actions().await) }))
        .route("/api/spotify/login", get(|| async { match spotify::login_url() { Ok(u) => Redirect::to(&u).into_response(), Err(e) => (StatusCode::BAD_REQUEST, e.to_string()).into_response() } }))
        .route("/spotify/callback", get(spotify_cb))
        // Abre el inicio de sesión de Spotify en el navegador del PC (desde la app, sin depender del panel).
        .route("/api/spotify/connect", post(|| async { h!(spotify::login_url().map(|u| { let _ = tauri_plugin_opener::open_url(u.clone(), None::<&str>); json!({ "url": u }) })) }))
        // Cuenta, nube y actualizaciones: solo desde este PC (nunca desde otro equipo de la red).
        .route("/api/account", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; ok(crate::cloud::status()) }))
        .route("/api/account/login", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::cloud::login_url(port()).map(|url| { let _ = tauri_plugin_opener::open_url(url.clone(), None::<&str>); json!({ "url": url }) })) }))
        .route("/auth/callback", get(account_cb))
        .route("/api/account/logout", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; crate::cloud::logout().await; ok(crate::cloud::status()) }))
        .route("/api/account/upload", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::cloud::upload().await.map(|_| crate::cloud::status())) }))
        .route("/api/account/download", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::cloud::download().await.map(|_| crate::cloud::status())) }))
        .route("/api/account/auto", post(|ConnectInfo(a): ConnectInfo<SocketAddr>, b: Bytes| async move { here(a)?; crate::cloud::set_auto(body(&b)["on"] != json!(false)); ok(crate::cloud::status()) }))
        .route("/api/account/delete", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::cloud::delete_cloud().await.map(|_| crate::cloud::status())) }))
        .route("/api/update", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; ok(crate::updates::status()) }))
        .route("/api/update/check", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::updates::check().await) }))
        .route("/api/update/install", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::updates::install().await.map(|_| Value::Null)) }))
        .route("/api/spotify/logout", post(|| async { spotify::logout(); ok(Value::Null) }))
        .route("/api/spotify/test", post(|b: Bytes| async move { let q = so(&body(&b)["q"], ""); h!(spotify::play(&json!({ "id": "streamer", "nick": "Streamer" }), &q).await.map(|r| json!({ "result": r }))) }))
        // Música: la extensión de YouTube y los botones del panel.
        .route("/api/musica/extension", post(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { here(a)?; h!(crate::youtube::escribe().map(|d| { let _ = std::process::Command::new("explorer.exe").arg("/select,").arg(&d).spawn(); json!({ "carpeta": d.to_string_lossy() }) })) }))
        .route("/api/musica/salta", post(|| async { h!(spotify::salta().await.map(|_| Value::Null)) }))
        .route("/api/musica/pausa", post(|b: Bytes| async move { h!(spotify::pausa(truthy(&body(&b)["on"])).await.map(|_| Value::Null)) }))
        .route("/api/musica/quita", post(|b: Bytes| async move { spotify::quita(&js(&body(&b)["id"])); ok(Value::Null) }))
        .route("/api/lan", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { ok(lan_state(a)) }))
        .route("/api/lan/token", post(lan_token))
        .route("/api/agent.cmd", get(agent_cmd))
        .merge(crate::rutas::rutas())
        .route("/ws", get(ws_route))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024));
    let serve_media = tower_http::services::ServeDir::new(media());
    Router::new().merge(api)
        .nest_service("/media", serve_media.clone())
        .nest_service("/sounds", serve_media) // compatibilidad con reglas antiguas
        .fallback(|uri: Uri, h: HeaderMap| async move { crate::assets::serve_public(uri.path(), uri.query().unwrap_or(""), &h) })
        .layer(middleware::from_fn(guard))
}

fn page(m: &HashMap<String, String>) -> u32 { clampf(nd(&json!(q(m, "page")), 1.0), 1.0, 10.0) as u32 }
fn send_file(data: Option<Vec<u8>>, name: &str, ty: &str) -> Response {
    match data {
        Some(d) => ([(header::CONTENT_TYPE, ty.to_string()), (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{name}\""))], d).into_response(),
        None => (StatusCode::NOT_FOUND, "No encontrado").into_response(),
    }
}

async fn state() -> R {
    // Todo lo que toma el cerrojo por su cuenta, antes de tomarlo aquí.
    let (mc, ips, ip, presets) = (mcserver::status(), ordered_ips(), preferred_ip(), store::list_presets());
    let st = ST.lock();
    ok(json!({
        "version": version(), "port": port(), "settings": st.cfg["settings"], "goals": st.cfg["goals"], "wheels": st.cfg["wheels"], "overlays": st.cfg["overlays"],
        "profiles": profile_list(&st.cfg), "activeProfile": st.cfg["activeProfile"], "rules": store::active_rules(&st.cfg), "disparos": st.rt.disparos,
        "status": tiktok::status(), "gifts": gifts::list(), "giftsUpdated": gifts::updated(), "presets": presets, "stats": st.stats, "logs": logs(),
        "mc": mc, "bedrock": bedrock::connected(), "media": list_media(),
        "lan": { "enabled": st.cfg["settings"]["lan"]["enabled"], "token": st.cfg["settings"]["lan"]["token"], "ips": ips, "ip": ip, "port": port() }
    }))
}

async fn settings(b: Bytes) -> R {
    let b = body(&b);
    let (lan_before, out) = {
        let mut st = ST.lock();
        let s = st.cfg["settings"].clone();
        let lan_before = truthy(&s["lan"]["enabled"]);
        let mut n = s.clone();
        if let Some(m) = b.as_object() { for (k, v) in m { n[k] = v.clone(); } }
        let sub = |k: &str| spread(&s[k], if b[k].is_object() { b[k].clone() } else { json!({}) });
        n["rcon"] = sub("rcon"); n["obs"] = sub("obs"); n["server"] = sub("server"); n["mcChat"] = sub("mcChat"); n["agent"] = sub("agent"); n["kick"] = sub("kick"); n["twitch"] = sub("twitch"); n["discord"] = sub("discord"); n["fuera"] = sub("fuera");
        if b["fuera"]["rcon"].is_object() { n["fuera"]["rcon"] = spread(&s["fuera"]["rcon"], b["fuera"]["rcon"].clone()); }
        let ip = if b["lan"]["ip"].is_null() { s["lan"]["ip"].clone() } else { let t = js(&b["lan"]["ip"]).trim().to_string(); if is_lan_ip(&t) || t.is_empty() { json!(t) } else { s["lan"]["ip"].clone() } };
        n["lan"] = spread(&s["lan"], json!({ "enabled": if b["lan"]["enabled"].is_null() { s["lan"]["enabled"].clone() } else { b["lan"]["enabled"].clone() }, "ip": ip }));
        st.cfg["settings"] = n;
        store::save_now(&st); crate::sesion::toca();
        if b["giftCustom"].is_object() { gifts::set_custom(&st.cfg["settings"]["giftCustom"]); }
        (lan_before, st.cfg["settings"].clone())
    };
    sync_bedrock();
    if ["mcDonde", "fuera", "mcMode"].iter().any(|k| !b[*k].is_null()) { mc_despierta(); mcserver::avisa(); }
    if lan_before != truthy(&out["lan"]["enabled"]) {
        tokio::spawn(async { tokio::time::sleep(std::time::Duration::from_millis(300)).await; if let Err(e) = relisten().await { log(format!("✖ Red: {e}")); } });
        sync_event_api();
    }
    ok(out)
}

/// Avisa a los overlays del subathon de que cambiaron los valores (reglas o ajustes del temporizador).
fn push_timer_values(st: &crate::state::State) { broadcast(json!({ "kind": "timervalues", "values": st.timer_values() })); }
async fn rules(b: Bytes) -> R {
    let v = body(&b);
    if !v.is_array() { return Err(err("Se esperaba una lista de reglas")); }
    let mut st = ST.lock(); *store::active_rules_mut(&mut st.cfg) = v.clone(); store::save_now(&st); push_timer_values(&st); ok(v)
}
async fn profile_new(b: Bytes) -> R {
    let v = body(&b); let mut st = ST.lock();
    let rules = if truthy(&v["copyFrom"]) { let i = find_profile(&st.cfg, &js(&v["copyFrom"]))?; st.cfg["profiles"][i]["rules"].clone() } else { json!([]) };
    let p = json!({ "id": store::uid("p"), "name": cut(&so(&v["name"], "Nuevo perfil"), 40), "color": so(&v["color"], "#a855f7"), "rules": rules });
    ensure_arr(&mut st.cfg, "profiles").push(p.clone()); st.cfg["activeProfile"] = p["id"].clone(); store::save_now(&st);
    ok(json!({ "profiles": profile_list(&st.cfg), "activeProfile": p["id"], "rules": p["rules"] }))
}
async fn profile_edit(Path(id): Path<String>, b: Bytes) -> R {
    let v = body(&b); let mut st = ST.lock();
    let i = find_profile(&st.cfg, &id)?;
    if truthy(&v["name"]) { st.cfg["profiles"][i]["name"] = json!(cut(&js(&v["name"]), 40)); }
    if truthy(&v["color"]) { st.cfg["profiles"][i]["color"] = v["color"].clone(); }
    store::save_now(&st); ok(profile_list(&st.cfg))
}
async fn profile_del(Path(id): Path<String>) -> R {
    let mut st = ST.lock();
    if arr(&st.cfg["profiles"]).len() <= 1 { return Err(err("Tiene que quedar al menos un perfil")); }
    crate::copias::antes(&st.cfg);
    ensure_arr(&mut st.cfg, "profiles").retain(|p| js(&p["id"]) != id);
    if js(&st.cfg["activeProfile"]) == id { st.cfg["activeProfile"] = st.cfg["profiles"][0]["id"].clone(); }
    store::save_now(&st);
    ok(json!({ "profiles": profile_list(&st.cfg), "activeProfile": st.cfg["activeProfile"], "rules": store::active_rules(&st.cfg) }))
}
impl crate::state::State {
    /// Cambia el perfil activo, desde el panel o desde una regla.
    pub fn perfil_activa(&mut self, id: &str) -> anyhow::Result<()> {
        if !arr(&self.cfg["profiles"]).iter().any(|p| js(&p["id"]) == id) { anyhow::bail!("Ese perfil ya no existe"); }
        if js(&self.cfg["activeProfile"]) == id { return Ok(()); }
        self.cfg["activeProfile"] = json!(id);
        // Los perfiles creados con un preset de Roblox eligen también su juego.
        let g = js(&self.cfg["profiles"][store::active_idx(&self.cfg)]["roblox"]);
        if crate::roblox::select(&mut self.cfg, &g) { crate::roblox::announce(); }
        store::save_now(self); push_timer_values(self);
        log(format!("Perfil activo: {}", js(&self.cfg["profiles"][store::active_idx(&self.cfg)]["name"])));
        broadcast(json!({ "kind": "perfil", "activeProfile": self.cfg["activeProfile"], "rules": store::active_rules(&self.cfg) }));
        Ok(())
    }
}
async fn profile_activate(Path(id): Path<String>) -> R {
    let mut st = ST.lock();
    st.perfil_activa(&id).map_err(err)?;
    ok(json!({ "activeProfile": st.cfg["activeProfile"], "rules": store::active_rules(&st.cfg) }))
}
/// «Probar» en las reglas que no dependen de un evento (al llegar a una cifra, al empezar el live…).
async fn regla_prueba(Path(id): Path<String>) -> R {
    let g = gifts::find(&json!("Rosa"));
    ST.lock().run_rule(&json!(id), Some(json!({ "type": "gift", "user": { "id": "tester", "nick": "Tester", "avatar": "" }, "gift": { "id": g["id"], "name": g["name"], "coins": g["coins"], "image": so(&g["image"], ""), "count": 1 }, "comment": "hola", "likes": 10, "valor": 1000 })));
    ok(Value::Null)
}
/// Los usuarios en una hoja de cálculo. Con punto y coma, que es como la abre Excel en español.
async fn usuarios_csv() -> Response {
    let l = { let st = ST.lock(); st.user_list("", "points", usize::MAX) };
    let celda = |v: &Value| { let t = if v.is_null() { String::new() } else { js(v).replace(['\r', '\n'], " ") };
        // Un nombre que empieza por = o + se ejecutaría como una fórmula.
        let t = if t.starts_with(['=', '+', '-', '@', '\t']) && t.parse::<f64>().is_err() { format!("'{t}") } else { t }; format!("\"{}\"", t.replace('"', "\"\"")) };
    let mut s = String::from("\u{feff}Usuario;Nombre;Puntos;Nivel;Monedas;Likes;Última visita;Lives;Minutos en tus lives\r\n");
    for u in arr(&json!(l)) { s.push_str(&["id", "nick", "points", "level", "coins", "likes", "lastSeen"].map(|k| if k == "lastSeen" { celda(&json!(fecha_ms(n0(&u[k])))) } else { celda(&u[k]) }).join(";")); s.push_str(&format!(";{};{}\r\n", n0(&u["asis"]["n"]), (n0(&u["tv"]["t"]) / 60.0).floor())); }
    ([(header::CONTENT_DISPOSITION, "attachment; filename=\"livetok-usuarios.csv\""), (header::CONTENT_TYPE, "text/csv; charset=utf-8")], s).into_response()
}
async fn preset_apply(Path(id): Path<String>, b: Bytes) -> R {
    let mode = so(&body(&b)["mode"], "append");
    let presets = store::list_presets();
    let Some(preset) = arr(&presets).iter().find(|p| js(&p["id"]) == id).cloned() else { return Err(err("Preset no encontrado")) };
    let rules = store::preset_rules(&id).map_err(err)?;
    let rbx = store::preset_roblox(&id);
    {
        let mut st = ST.lock();
        match mode.as_str() {
            "new" => { let mut p = json!({ "id": store::uid("p"), "name": preset["name"], "color": "#a855f7", "rules": rules }); if let Some(g) = &rbx { p["roblox"] = json!(g); } st.cfg["activeProfile"] = p["id"].clone(); ensure_arr(&mut st.cfg, "profiles").push(p); }
            "replace" => { crate::copias::antes(&st.cfg); *store::active_rules_mut(&mut st.cfg) = Value::Array(rules) }
            _ => { let r = store::active_rules_mut(&mut st.cfg); if !r.is_array() { *r = json!([]); } r.as_array_mut().unwrap().extend(rules); }
        }
        // Un preset puede traer ajustes del temporizador (p. ej. el de subathon deja los valores generales en 0).
        if let Some(t) = store::preset_timer(&id) { if let Some(m) = t.as_object() { for (k, v) in m { st.cfg["features"]["timer"][k] = v.clone(); } } st.push_timer(); }
        if let Some(g) = &rbx { if crate::roblox::select(&mut st.cfg, g) { crate::roblox::announce(); } }
        store::save_now(&st);
        push_timer_values(&st);
    }
    log(format!("Preset aplicado: {}", js(&preset["name"])));
    let sounds = sounds::ensure_preset_sounds(&media(), &store::preset_sounds(&id)).await;
    let st = ST.lock();
    ok(json!({ "profiles": profile_list(&st.cfg), "activeProfile": st.cfg["activeProfile"], "rules": store::active_rules(&st.cfg), "sounds": sounds, "media": list_media() }))
}
async fn roblox_game(b: Bytes) -> R {
    let id = js(&body(&b)["juego"]);
    if !crate::roblox::GAMES.iter().any(|g| g.0 == id) { return Err(err("Ese juego no existe")); }
    { let mut st = ST.lock(); if crate::roblox::select(&mut st.cfg, &id) { store::save_now(&st); crate::roblox::announce(); } }
    h!(crate::roblox::status(false).await)
}
async fn preset_setup(Path(id): Path<String>) -> R {
    let cmds = store::preset_setup(&id);
    if cmds.is_empty() { return Err(err("Este preset no tiene arena que construir")); }
    engine::run_setup(cmds).await.map_err(err)?;
    log(format!("🏗 Arena construida: {id}"));
    ok(Value::Null)
}
async fn goals(b: Bytes) -> R {
    let v = body(&b); if !v.is_array() { return Err(err("Se esperaba una lista de metas")); }
    let mut st = ST.lock(); st.cfg["goals"] = v; store::save_now(&st); st.push_stats(); ok(st.cfg["goals"].clone())
}
async fn wheels(b: Bytes) -> R {
    let v = body(&b); if !v.is_array() { return Err(err("Se esperaba una lista de ruletas")); }
    let mut st = ST.lock(); st.cfg["wheels"] = v; store::save_now(&st); ok(st.cfg["wheels"].clone())
}
async fn export() -> Response {
    let st = ST.lock();
    ([(header::CONTENT_DISPOSITION, "attachment; filename=\"livetok-config.json\"")], Json(json!({ "livetok": version(), "profiles": st.cfg["profiles"], "goals": st.cfg["goals"], "wheels": st.cfg["wheels"] }))).into_response()
}
async fn import(b: Bytes) -> R {
    let v = body(&b);
    if !v["profiles"].is_array() { return Err(err("Archivo no válido")); }
    let mut st = ST.lock(); crate::copias::antes(&st.cfg);
    for p in arr(&v["profiles"]) { let np = spread(p, json!({ "id": store::uid("p"), "name": format!("{} (importado)", sd(&p["name"], "undefined")) })); ensure_arr(&mut st.cfg, "profiles").push(np); }
    for w in arr(&v["wheels"]) { if !arr(&st.cfg["wheels"]).iter().any(|x| x["id"] == w["id"]) { ensure_arr(&mut st.cfg, "wheels").push(w.clone()); } }
    for g in arr(&v["goals"]) { if g.is_object() && !arr(&st.cfg["goals"]).iter().any(|x| x["id"] == g["id"]) { ensure_arr(&mut st.cfg, "goals").push(g.clone()); } }
    st.push_goals();
    store::save_now(&st); ok(json!({ "profiles": profile_list(&st.cfg) }))
}
async fn connect(b: Bytes) -> R {
    crate::updates::al_dia().map_err(err)?;
    let v = body(&b);
    let (username, key, chat) = {
        let mut st = ST.lock();
        let u = if truthy(&v["username"]) { js(&v["username"]) } else { so(&st.cfg["settings"]["username"], "") };
        let u = u.trim().trim_start_matches('@').to_string();
        if u.is_empty() { return Err(err("Escribe tu usuario de TikTok")); }
        st.cfg["settings"]["username"] = json!(u); store::save_now(&st);
        if crate::sesion::modo(&st.cfg) == "nunca" { st.reset_session(); }
        (u, js(&st.cfg["settings"]["apiKey"]), st.cfg["features"]["chatbot"].clone())
    };
    h!(conecta_tiktok(&username, &key, &chat).await)
}
/// Guarda el canal en Ajustes y conecta.
fn save_channel(p: &str, v: &Value) -> Result<String, Response> {
    let mut st = ST.lock();
    let c = if truthy(&v["channel"]) { js(&v["channel"]) } else { so(&st.cfg["settings"][p]["channel"], "") };
    let c = c.trim().to_string();
    if c.is_empty() { return Err(err(if p == "kick" { "Escribe tu canal de Kick" } else { "Escribe tu canal de Twitch" })); }
    if !st.cfg["settings"][p].is_object() { st.cfg["settings"][p] = json!({}); }
    st.cfg["settings"][p]["channel"] = json!(c); store::save_now(&st);
    Ok(c)
}
async fn kick_connect(b: Bytes) -> R {
    crate::updates::al_dia().map_err(err)?;
    let v = body(&b);
    // Datos pegados por el usuario desde su navegador (si Kick bloquea la consulta de la app).
    if truthy(&v["pasted"]) {
        let (cid, rid, slug) = crate::kick::parse_pasted(&js(&v["pasted"])).map_err(err)?;
        let mut st = ST.lock();
        if !st.cfg["settings"]["kick"].is_object() { st.cfg["settings"]["kick"] = json!({}); }
        let k = &mut st.cfg["settings"]["kick"];
        if !slug.is_empty() { k["channel"] = json!(slug); }
        k["channelId"] = json!(cid); k["chatroomId"] = json!(rid); k["idsFor"] = k["channel"].clone();
        store::save_now(&st);
    }
    let v2 = if truthy(&v["pasted"]) { json!({}) } else { v };
    let c = save_channel("kick", &v2)?;
    let slug = crate::kick::slug_of(&c);
    let known = { let st = ST.lock(); let k = &st.cfg["settings"]["kick"]; if crate::kick::slug_of(&so(&k["idsFor"], "")) == slug && k["channelId"].as_u64().is_some() { Some((k["channelId"].as_u64().unwrap_or(0), k["chatroomId"].as_u64().unwrap_or(0))) } else { None } };
    let r = crate::kick::connect(&c, known).await.map_err(err)?;
    // Se guardan los números del canal para no tener que consultarlos la próxima vez.
    if known.is_none() { let mut st = ST.lock(); let k = &mut st.cfg["settings"]["kick"]; k["channelId"] = r["channelId"].clone(); k["chatroomId"] = r["chatroomId"].clone(); k["idsFor"] = json!(slug); store::save_now(&st); }
    ok(r)
}
async fn twitch_connect(b: Bytes) -> R { crate::updates::al_dia().map_err(err)?; let c = save_channel("twitch", &body(&b))?; h!(crate::twitch::connect(&c).await) }
/// Conecta con el canal guardado de Kick o Twitch. Si falla, el motivo queda en su estado.
pub async fn conecta_canal(p: &'static str) { let b = Bytes::from_static(b"{}"); let _ = if p == "kick" { kick_connect(b).await } else { twitch_connect(b).await }; }
/// Conecta a la vez todas las plataformas que tengan canal guardado (o las marcadas en «which»).
async fn connect_all(b: Bytes) -> R {
    crate::updates::al_dia().map_err(err)?;
    let v = body(&b);
    let (tt, kk, tw) = { let st = ST.lock(); let s = &st.cfg["settings"]; (so(&s["username"], ""), so(&s["kick"]["channel"], ""), so(&s["twitch"]["channel"], "")) };
    let want = |p: &str| !v["which"].is_array() || arr(&v["which"]).iter().any(|x| js(x) == p);
    let mut out = json!({});
    for (p, c) in [("kick", &kk), ("twitch", &tw)] { if want(p) && !c.is_empty() { crate::platforms::a_mano(p, true); } }
    if want("tiktok") && !tt.is_empty() {
        { let mut st = ST.lock(); if crate::sesion::modo(&st.cfg) == "nunca" { st.reset_session(); } }
        let (k, c) = { let st = ST.lock(); (js(&st.cfg["settings"]["apiKey"]), st.cfg["features"]["chatbot"].clone()) };
        out["tiktok"] = match conecta_tiktok(&tt, &k, &c).await { Ok(v) => json!(if truthy(&v["esperando"]) { "espera" } else { "ok" }), Err(e) => json!(e.to_string()) };
    }
    if want("kick") && !kk.is_empty() { out["kick"] = match kick_connect(Bytes::from_static(b"{}")).await { Ok(_) => json!("ok"), Err(_) => json!(crate::platforms::status("kick")["error"].clone()) }; }
    if want("twitch") && !tw.is_empty() { out["twitch"] = match crate::twitch::connect(&tw).await { Ok(_) => json!("ok"), Err(e) => json!(e.to_string()) }; }
    if out.as_object().map_or(true, |o| o.is_empty()) { return Err(err("Guarda al menos un canal (TikTok, Kick o Twitch)")); }
    ok(out)
}
async fn disconnect() -> R {
    { let mut r = RETRY.lock(); r.want = false; if let Some(t) = r.timer.take() { t.abort(); } }
    tiktok::disconnect(false).await; ok(Value::Null)
}
async fn gifts_refresh() -> R { gifts::update_catalog(true).await.map_err(err)?; gifts::push(); ok(json!({ "count": gifts::count(), "updated": gifts::updated() })) }

async fn simulate(b: Bytes) -> R {
    let v = body(&b);
    const NICKS: [&str; 8] = ["Ana", "Luis", "Sofi", "Carlos", "Vale", "Mateo", "Dani", "Lucía"];
    let nick = if truthy(&v["nick"]) { js(&v["nick"]) } else { NICKS[rand_idx(8)].to_string() };
    let base = if truthy(&v["user"]) { js(&v["user"]) } else { nick.clone() }.to_lowercase();
    let id: String = base.chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_' || *c == '.').collect();
    let mut user = json!({ "id": if id.is_empty() { "tester".into() } else { id }, "nick": nick, "avatar": "" });
    let mut ev = json!({ "type": v["type"], "user": null, "prueba": true });
    let t = js(&v["type"]);
    if t == "gift" { let g = gifts::find(&v["gift"]); ev["gift"] = json!({ "id": g["id"], "name": g["name"], "coins": g["coins"], "image": so(&g["image"], ""), "count": jn(clampf(nd(&v["count"], 1.0), 1.0, 999.0)) }); }
    if t == "like" { ev["likes"] = jn(nd(&v["likes"], 50.0).max(1.0)); }
    if t == "chat" { ev["comment"] = json!(so(&v["comment"], "hola")); }
    if t == "viewers" { ev["viewers"] = jn(nd(&v["viewers"], 100.0)); }
    if t == "redeem" { let title = so(&v["reward"], "Hidratarse"); ev["reward"] = json!({ "title": title, "cost": jn(nd(&v["cost"], 500.0)), "input": so(&v["comment"], "") }); ev["comment"] = json!(so(&v["comment"], "")); }
    if t == "raid" { ev["viewers"] = jn(nd(&v["viewers"], 25.0)); }
    if t == "subscribe" { ev["count"] = jn(nd(&v["count"], 1.0)); }
    for k in ["subscriber", "moderator", "follower", "friend", "gifter", "vip", "og", "founder", "owner", "verified", "newGifter", "topGifter", "gifterOff", "fanOff"] { if truthy(&v[k]) { user[k] = json!(true); } }
    for k in ["fanLevel", "subTier", "gifterLevel", "topRank", "fanClub", "insignias", "otras"] { if truthy(&v[k]) { user[k] = v[k].clone(); } }
    for k in ["emotes", "para"] { if truthy(&v[k]) { ev[k] = v[k].clone(); } }
    if ["sticker", "sube", "pregunta", "fija"].contains(&t.as_str()) {
        for k in ["que", "nivel", "seg", "quita", "mid"] { if truthy(&v[k]) { ev[k] = v[k].clone(); } }
        ev["comment"] = json!(so(&v["comment"], "")); ev["user"] = user;
        on_chat_extra(ev);
        return ok(Value::Null);
    }
    // Plataforma simulada: los usuarios de Kick y Twitch llevan el prefijo (kick:ana), como los reales.
    let p = so(&v["platform"], "tiktok");
    if p == "kick" || p == "twitch" {
        if t == "gift" && truthy(&v["bits"]) {
            let n = nd(&v["bits"], 100.0);
            ev["gift"] = if p == "twitch" { json!({ "id": "twitch:bits", "name": "Bits", "coins": jn(n), "count": 1, "image": "", "currency": "bits" }) } else { json!({ "id": "kick:kicks", "name": "Kicks", "coins": jn(n), "count": 1, "image": "", "currency": "kicks" }) };
        }
        user["id"] = json!(format!("{p}:{}", js(&user["id"]))); user["platform"] = json!(p); ev["platform"] = json!(p);
    }
    ev["user"] = user;
    on_tiktok_event(ev);
    ok(Value::Null)
}
async fn test_action(b: Bytes) -> R {
    let g = gifts::find(&json!("Rosa"));
    let ev = json!({ "type": "gift", "user": { "id": "tester", "nick": "Tester", "avatar": "" }, "gift": { "id": g["id"], "name": g["name"], "coins": g["coins"], "image": so(&g["image"], ""), "count": 1 }, "comment": "!test hola", "likes": 10 });
    engine::run(&body(&b), &ev, 0).await.map_err(err)?; ok(Value::Null)
}
async fn mc_install() -> R {
    if mcserver::state() == "installing" { return Err(err("Ya se está instalando")); }
    tokio::spawn(async { mcserver::stop().await; if let Err(e) = mcserver::install().await { log(format!("✖ Instalación: {e}")); broadcast(json!({ "kind": "mcerror", "error": e.to_string() })); } });
    ok(Value::Null)
}
/// Una regla del mundo (inventario, día…): se guarda y, si el servidor está en marcha, se aplica al momento.
async fn mc_regla(b: Bytes) -> R {
    let v = body(&b); let k = js(&v["regla"]); if !mcmundo::regla_ok(&k) || !v["si"].is_boolean() { return Err(err("Regla desconocida")); }
    let out = { let mut st = ST.lock(); if !st.cfg["settings"]["server"]["reglas"].is_object() { st.cfg["settings"]["server"]["reglas"] = json!({}); } st.cfg["settings"]["server"]["reglas"][k.as_str()] = v["si"].clone(); store::save_now(&st); st.cfg["settings"]["server"].clone() };
    if mcserver::state() == "running" { for c in mcmundo::reglas(Some(&k)) { let _ = mcserver::command(&c).await; } }
    ok(out)
}
/// Página para bajar el mod desde el PC en el que se juega.
async fn mod_pagina(headers: HeaderMap) -> Response {
    let host = headers.get("host").and_then(|v| v.to_str().ok()).unwrap_or("").rsplit_once(':').map(|x| x.0.to_string()).unwrap_or_default(); let host = if host.is_empty() || host == "127.0.0.1" { "localhost".to_string() } else { host };
    let f = mcserver::ficha(); let t = crate::assets::text("public/mod.html").unwrap_or_default().replace("__HOST__", &host).replace("__ARCHIVO__", &mcserver::mod_nombre()).replace("__MOD__", &js(&f["mod"])).replace("__MC__", &js(&f["minecraft"]));
    Html(t).into_response()
}
async fn mc_config(b: Bytes) -> R {
    let v = body(&b);
    let out = {
        let mut st = ST.lock();
        let s = st.cfg["settings"]["server"].clone();
        let pick = |k: &str, list: &[&str]| if list.contains(&js(&v[k]).as_str()) { v[k].clone() } else { s[k].clone() };
        let n = spread(&s, json!({
            "ram": jn(clampf(nd(&v["ram"], n0(&s["ram"])), 1.0, 64.0)),
            "motd": cut(&if v["motd"].is_null() { js(&s["motd"]) } else { js(&v["motd"]) }, 60),
            "gamemode": pick("gamemode", &["survival", "creative", "adventure"]), "difficulty": pick("difficulty", &["peaceful", "easy", "normal", "hard"]),
            "cuentas": if v["cuentas"].is_boolean() { v["cuentas"].clone() } else { s["cuentas"].clone() }
        }));
        st.cfg["settings"]["server"] = n.clone(); store::save_now(&st); n
    };
    if mcserver::installed() { mcserver::configure(); }
    ok(out)
}
async fn mc_start() -> R {
    mcserver::start().map_err(err)?;
    let changed = { let mut st = ST.lock(); let s = &mut st.cfg["settings"]; let c = js(&s["mcMode"]) != "java"; if c || js(&s["mcDonde"]) != "pc" { s["mcMode"] = json!("java"); s["mcDonde"] = json!("pc"); store::save_now(&st); } c };
    if changed { sync_bedrock(); }
    ok(Value::Null)
}
async fn mc_op(b: Bytes) -> R {
    let name: String = js(&body(&b)["name"]).chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(16).collect();
    if name.is_empty() || body(&b)["name"].is_null() { return Err(err("Escribe tu nombre de jugador")); }
    mcserver::command(&format!("op {name}")).await.map_err(err)?;
    let mut st = ST.lock(); st.cfg["settings"]["minecraftPlayer"] = json!(name); store::save_now(&st); ok(Value::Null)
}
// ---------- modos de juego de Minecraft ----------
fn modo_id(id: &str) -> bool { (2..=20).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) }
/// Ajustes de un modo: solo opciones numéricas, textos cortos y apariencia.
fn modo_limpio(v: &Value) -> Value {
    let mapa = |k: &str, f: &dyn Fn(&Value) -> Option<Value>| {
        let mut m = serde_json::Map::new();
        if let Some(o) = v[k].as_object() { for (a, b) in o.iter().take(40) { if a.len() <= 16 && a.bytes().all(|c| c.is_ascii_alphanumeric()) { if let Some(x) = f(b) { m.insert(a.clone(), x); } } } }
        Value::Object(m)
    };
    json!({
        "op": mapa("op", &|b| b.as_f64().filter(|n| n.is_finite()).map(|n| json!(n.round() as i64))),
        "t": mapa("t", &|b| b.as_str().map(|s| json!(cut(s, 90)))), "x": mapa("x", &|b| b.as_str().map(|s| json!(cut(s, 20))))
    })
}
/// Manda al plugin los ajustes del modo, en trozos porque un comando de RCON tiene un tamaño máximo.
async fn modo_manda(id: &str) -> anyhow::Result<()> {
    use base64::Engine;
    let c = ST.lock().cfg["settings"]["modos"][id].clone();
    let t = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(serde_json::to_string(&if c.is_object() { c } else { json!({}) })?);
    let p: Vec<String> = t.as_bytes().chunks(900).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
    for (i, c) in p.iter().enumerate() { engine::minecraft(&format!("lt modo cfg {id} {i} {} {c}", p.len())).await?; }
    Ok(())
}
fn sin_color(s: &str) -> String { regex::Regex::new(r"§.").unwrap().replace_all(s, "").replace("[LiveTok] ", "").trim().to_string() }
async fn modo_get() -> R {
    let (c, java) = { let st = ST.lock(); (st.cfg["settings"]["modos"].clone(), js(&st.cfg["settings"]["mcMode"]) != "bedrock") };
    let e = if java { engine::minecraft("lt modo estado").await.map(|r| sin_color(&r)) } else { Err(anyhow::anyhow!("Bedrock")) };
    let (estado, error) = match e {
        Ok(t) => match serde_json::from_str::<Value>(&t) { Ok(v) => (v, Value::Null), _ => (Value::Null, json!(t)) },
        Err(e) => (Value::Null, json!(e.to_string())),
    };
    // Quién hay dentro y si lleva el mod. El plugin de versiones anteriores no conoce esta orden.
    let info = if estado.is_null() { Value::Null } else { engine::minecraft("lt info").await.ok().and_then(|r| serde_json::from_str(&sin_color(&r)).ok()).unwrap_or(Value::Null) };
    ok(json!({ "cfg": if c.is_object() { c } else { json!({}) }, "estado": estado, "error": error, "info": info }))
}
async fn modo_put(Path(id): Path<String>, b: Bytes) -> R {
    if !modo_id(&id) { return Err(err("Modo desconocido")); }
    let c = modo_limpio(&body(&b));
    { let mut st = ST.lock(); if !st.cfg["settings"]["modos"].is_object() { st.cfg["settings"]["modos"] = json!({}); } st.cfg["settings"]["modos"][id.as_str()] = c.clone(); store::save_now(&st); }
    // Si el servidor está apagado no pasa nada: se mandan al empezar el modo.
    let enviado = modo_manda(&id).await.is_ok();
    ok(json!({ "cfg": c, "enviado": enviado }))
}
async fn modo_post(Path(id): Path<String>, b: Bytes) -> R { h!(modo_haz(&id, &js(&body(&b)["accion"])).await.map(|r| json!({ "result": r }))) }
/// Empieza, para o reinicia un modo: desde el panel, desde una regla o por votación.
pub async fn modo_haz(id: &str, a: &str) -> anyhow::Result<String> {
    if !modo_id(id) || !["start", "stop", "reset", "win", "lose", "tp"].contains(&a) { anyhow::bail!("Acción desconocida"); }
    if js(&ST.lock().cfg["settings"]["mcMode"]) == "bedrock" { anyhow::bail!("Los modos de juego son para Minecraft Java"); }
    if a == "start" { modo_manda(id).await?; }
    let p = so(&ST.lock().cfg["settings"]["minecraftPlayer"], "@a");
    let p = if p == "@r" { "@a".to_string() } else { p }; // «uno al azar» es para cada regalo: el modo lo juegan todos
    let r = engine::minecraft(&format!("lt modo {id} {a} p={p}")).await?;
    if r.contains("§c") { anyhow::bail!(sin_color(&r)); }
    Ok(sin_color(&r))
}
async fn mc_lt(b: Bytes) -> R {
    let sub: String = cut(&js(&body(&b)["cmd"]).chars().filter(|c| c.is_ascii_alphanumeric() || " _.=@,-".contains(*c)).collect::<String>(), 120);
    if sub.is_empty() || body(&b)["cmd"].is_null() { return Err(err("Comando vacío")); }
    let p = so(&ST.lock().cfg["settings"]["minecraftPlayer"], "@a");
    let has_p = regex::Regex::new(r"\bp=").unwrap().is_match(&sub);
    h!(engine::minecraft(&format!("lt {sub}{}", if has_p { String::new() } else { format!(" p={p}") })).await.map(|r| json!({ "result": r })))
}
async fn media_upload(Query(m): Query<HashMap<String, String>>, b: Bytes) -> R {
    let name = sounds::safe_name(&sounds::base_name(&q(&m, "name")));
    if !regex::Regex::new(r"(?i)\.(png|jpe?g|gif|webp|mp4|webm|mp3|wav|ogg)$").unwrap().is_match(&name) { return Err(err("Formato no soportado")); }
    let _ = std::fs::create_dir_all(media());
    std::fs::write(media().join(name), &b).map_err(err)?;
    ok(list_media())
}
async fn sound_add(b: Bytes) -> R {
    let v = body(&b);
    let file = sounds::download_sound(&media(), &so(&v["url"], ""), &so(&v["name"], ""), None).await.map_err(err)?;
    log(format!("🔊 Sonido añadido: {file}"));
    ok(json!({ "file": file, "media": list_media() }))
}
async fn voices() -> R {
    if agents::route("tts") { if let Some(v) = agents::voices() { return ok(json!(v)); } }
    ok(json!(system::list_voices().await))
}
async fn features_get() -> R {
    let songs = spotify::songs_state();
    let st = ST.lock();
    let multi = arr(&st.cfg["profiles"]).len() > 1;
    let rules: Vec<Value> = arr(&st.cfg["profiles"]).iter().flat_map(|p| arr(&p["rules"]).iter().map(move |r| json!({ "id": r["id"], "name": r["name"], "profile": if multi { p["name"].clone() } else { json!("") } }))).collect();
    ok(json!({ "config": st.cfg["features"], "state": st.features_state(), "users": st.user_count(), "spotify": songs, "eventApiClients": eventapi::clients(), "canChat": tiktok::can_chat(), "rules": rules }))
}
async fn features_put(b: Bytes) -> R {
    let v = body(&b);
    if !v.is_object() { return Err(err("Datos no válidos")); }
    let (out, windows) = {
        let mut st = ST.lock();
        for (k, x) in v.as_object().unwrap() { if st.cfg["features"].get(k).is_some() { st.cfg["features"][k] = x.clone(); } }
        store::save_now(&st);
        crate::store::tts_by_platform(&mut st.cfg["features"]["tts"]);
        st.push_goals(); st.push_timer(); push_timer_values(&st);
        if v["battle"].is_object() { st.push_battle(); }
        if v["duelo"].is_object() { st.duelo_push(); }
        if v["days"].is_object() { broadcast(json!({ "kind": "days", "days": st.cfg["features"]["days"] })); }
        (st.cfg["features"].clone(), st.cfg["features"]["spotify"]["windowsSource"] != json!(false))
    };
    sync_event_api(); streamerbot::close().await;
    if v["spotify"].is_object() { crate::youtube::avanza(); spotify::push(); }
    if windows { nowplaying::start(spotify::push) } else { nowplaying::stop() }
    crate::hotkeys_changed();
    ok(out)
}
async fn spotify_cb(Query(m): Query<HashMap<String, String>>) -> Response {
    match spotify::callback(&q(&m, "code"), &q(&m, "state"), &q(&m, "error")).await {
        Ok(()) => { spotify::push(); Html("<meta charset=\"utf-8\"><body style=\"font-family:sans-serif;background:#0b0912;color:#e9d5ff;display:grid;place-items:center;height:90vh\"><h2>✔ Spotify conectado. Ya puedes cerrar esta pestaña.</h2></body>").into_response() }
        Err(e) => (StatusCode::BAD_REQUEST, Html(format!("<meta charset=\"utf-8\">{}", e.to_string().replace('<', "&lt;")))).into_response(),
    }
}
/// Las rutas de la cuenta y de actualizaciones solo responden a este mismo PC.
pub fn here(a: SocketAddr) -> Result<(), Response> {
    if a.ip().is_loopback() { Ok(()) } else { Err((StatusCode::FORBIDDEN, Json(json!({ "error": "La cuenta y las actualizaciones solo se pueden usar desde el PC donde está LiveTok" }))).into_response()) }
}
fn auth_page(ok: bool, msg: &str) -> Response {
    let (icon, color) = if ok { ("✔", "#86efac") } else { ("✖", "#fca5a5") };
    let html = format!("<!doctype html><meta charset=\"utf-8\"><title>LiveTok</title><body style=\"font-family:system-ui,sans-serif;background:#0b0912;color:#e9d5ff;display:grid;place-items:center;height:90vh;margin:0\"><div style=\"text-align:center\"><div style=\"font-size:54px;color:{color}\">{icon}</div><h2>{}</h2><p style=\"opacity:.7\">Ya puedes cerrar esta pestaña y volver a LiveTok.</p></div></body>", msg.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"));
    let mut r = (if ok { StatusCode::OK } else { StatusCode::BAD_REQUEST }, Html(html)).into_response();
    // La página de vuelta no se guarda en caché ni envía la URL (con el código) a otros sitios.
    for (k, v) in [(header::CACHE_CONTROL, "no-store"), (header::REFERRER_POLICY, "no-referrer"), (header::CONTENT_SECURITY_POLICY, "default-src 'none'; style-src 'unsafe-inline'")] { if let Ok(v) = v.parse() { r.headers_mut().insert(k, v); } }
    r
}
async fn account_cb(ConnectInfo(a): ConnectInfo<SocketAddr>, Query(m): Query<HashMap<String, String>>) -> Response {
    if let Err(r) = here(a) { return r; }
    match crate::cloud::callback(&q(&m, "code"), &q(&m, "st"), &format!("{}{}", q(&m, "error"), q(&m, "error_description"))).await {
        Ok(()) => { crate::server_focus(); auth_page(true, "Sesión iniciada en LiveTok") }
        Err(e) => auth_page(false, &e.to_string()),
    }
}
fn lan_state(a: SocketAddr) -> Value {
    let (ip, ips) = (preferred_ip(), ordered_ips());
    let st = ST.lock();
    json!({ "enabled": st.cfg["settings"]["lan"]["enabled"], "token": st.cfg["settings"]["lan"]["token"], "port": port(), "ips": ips, "ip": ip,
        "ipFound": ip.as_ref().map_or(false, |i| access::lan_ips().contains(i)), "detected": access::lan_ips(), "bound": *BOUND.lock(),
        "agents": agents::list(), "agent": st.cfg["settings"]["agent"], "viewerIp": access::ip_text(a.ip()) })
}
async fn lan_token(ConnectInfo(a): ConnectInfo<SocketAddr>) -> R {
    { let mut st = ST.lock(); st.cfg["settings"]["lan"]["token"] = json!(rand_b64url(9)); store::save_now(&st); }
    let _ = KICK.send(true);
    ok(lan_state(a))
}
/// Agente para el PC del juego: un .cmd que lleva dentro la dirección y la clave.
async fn agent_cmd(Query(m): Query<HashMap<String, String>>) -> Response {
    let want = q(&m, "ip");
    let ip = if is_lan_ip(&want) { Some(want) } else { preferred_ip() };
    let (enabled, token) = { let st = ST.lock(); (truthy(&st.cfg["settings"]["lan"]["enabled"]), js(&st.cfg["settings"]["lan"]["token"])) };
    let Some(ip) = ip.filter(|_| enabled) else { return (StatusCode::BAD_REQUEST, [(header::CONTENT_TYPE, "text/plain; charset=utf-8")], "Activa primero «Usar LiveTok desde otro PC» en Ajustes.").into_response() };
    let url = format!("ws://{ip}:{}/ws?role=agent&key={}", port(), urlencoding::encode(&token));
    let script = crate::assets::text("recursos/agent.cmd").unwrap_or_default().replacen("__LIVETOK_URL__", &url, 1).replace("\r\n", "\n").replace('\n', "\r\n");
    ([(header::CONTENT_DISPOSITION, "attachment; filename=\"LiveTok-Agente.cmd\""), (header::CONTENT_TYPE, "application/octet-stream")], script).into_response()
}

// =====================================================================
// Arranque, cambio de red y parada
// =====================================================================
async fn serve_on(host: &'static str) -> std::io::Result<()> {
    let l = tokio::net::TcpListener::bind((host, port())).await?;
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();
    *SHUTDOWN.lock() = Some(tx);
    *BOUND.lock() = Some(host);
    tokio::spawn(async move {
        let _ = axum::serve(l, router().into_make_service_with_connect_info::<SocketAddr>()).with_graceful_shutdown(async { let _ = rx.await; }).await;
    });
    Ok(())
}
pub async fn relisten() -> anyhow::Result<()> {
    let h = bind_host();
    if Some(h) == *BOUND.lock() { return Ok(()); }
    let _ = KICK.send(false);
    if let Some(tx) = SHUTDOWN.lock().take() { let _ = tx.send(()); }
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    let mut last = None;
    for _ in 0..20 { match serve_on(h).await { Ok(()) => { last = None; break } Err(e) => { last = Some(e); tokio::time::sleep(std::time::Duration::from_millis(150)).await; } } }
    if let Some(e) = last { anyhow::bail!(e); }
    let ip = preferred_ip().unwrap_or_default();
    log(if h == "0.0.0.0" { format!("🌐 Red local activada: http://{ip}:{}{}", port(), if access::lan_ips().contains(&ip) { String::new() } else { format!("  ⚠ este PC no tiene ahora la IP {ip} (tiene {})", access::lan_ips().join(", ")) }) } else { "🔒 Red local desactivada: solo este PC".into() });
    Ok(())
}

/// Arranca todo. Error con kind AddrInUse si el puerto está ocupado.
pub async fn start(p: u16) -> std::io::Result<()> {
    let _ = PORT.set(p);
    let _ = std::fs::create_dir_all(media());
    Lazy::force(&ST);
    serve_on(bind_host()).await?;
    gifts::init();
    { let c = ST.lock().cfg["settings"]["giftCustom"].clone(); gifts::set_custom(&c); }
    tokio::spawn(async { if let Err(e) = gifts::update_catalog(false).await { log(format!("🎁 No se pudo actualizar el catálogo de regalos (se usa el guardado): {e}")); } });
    crate::mcenlace::prepara();
    sync_bedrock();
    sync_event_api();
    crate::sesion::abre(); crate::sesion::start(); crate::retos::start();
    features::start_ticks();
    spotify::init(p);
    crate::cloud::init(); crate::vivo::start(); crate::presencia::start();
    if ST.lock().cfg["features"]["spotify"]["windowsSource"] != json!(false) { nowplaying::start(spotify::push); }
    let lan = lan_enabled();
    println!("LiveTok {} listo → http://localhost:{p}{}", version(), if lan { format!(" · red: {}", access::lan_ips().iter().map(|ip| format!("http://{ip}:{p}")).collect::<Vec<_>>().join(" ")) } else { String::new() });
    Ok(())
}

pub async fn shutdown() {
    RETRY.lock().want = false;
    crate::sesion::cierra();
    nowplaying::stop(); eventapi::close(); streamerbot::close().await;
    tiktok::disconnect(true).await; crate::kick::disconnect(true).await; crate::twitch::disconnect(true).await;
    mcserver::stop().await;
    bedrock::close();
    store::flush();
    if let Some(tx) = SHUTDOWN.lock().take() { let _ = tx.send(()); }
}
pub fn mc_running() -> bool { mcserver::state() != "stopped" }
