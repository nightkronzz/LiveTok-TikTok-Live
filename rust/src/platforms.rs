//! Piezas comunes de las plataformas extra (Kick y Twitch): estado de cada conexión,
//! usuarios con prefijo de plataforma y envío de eventos al mismo motor que TikTok.
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;

pub const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36";

/// Estado visible de cada plataforma: { status, channel, error?, live? }.
static STATUS: Lazy<Mutex<HashMap<&'static str, Value>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn status(p: &str) -> Value { STATUS.lock().get(p).cloned().unwrap_or_else(|| json!({ "status": "desconectado" })) }
pub fn all_status() -> Value {
    json!({ "tiktok": { "status": crate::tiktok::status() }, "kick": status("kick"), "twitch": spread(&status("twitch"), crate::twitch::auth_view()) })
}
pub fn set_status(p: &'static str, s: &str, extra: Value) {
    let prev = status(p);
    let mut v = spread(&json!({ "status": s, "channel": prev["channel"].clone() }), extra);
    if v["live"].is_null() && !prev["live"].is_null() && s == "conectado" { v["live"] = prev["live"].clone(); }
    STATUS.lock().insert(p, v.clone());
    crate::server::on_platform_status(p, v);
}
pub fn set_live(p: &'static str, live: bool) {
    let mut v = status(p); v["live"] = json!(live);
    STATUS.lock().insert(p, v.clone());
    crate::server::on_platform_status(p, v);
}

/// Usuario normalizado. El id lleva la plataforma delante (kick:ana, twitch:ana) para que los puntos
/// y el historial de cada persona no se mezclen con alguien que se llame igual en TikTok.
pub fn user(p: &str, login: &str, nick: &str, avatar: &str) -> Value {
    let login = login.trim().trim_start_matches('@').to_lowercase();
    let nick = if nick.trim().is_empty() { login.clone() } else { nick.trim().to_string() };
    json!({ "id": format!("{p}:{login}"), "nick": nick, "avatar": avatar, "platform": p, "login": login })
}

/// Manda el evento al motor (reglas, overlays, puntos, Minecraft…), igual que uno de TikTok.
pub fn emit(p: &str, mut ev: Value) {
    ev["platform"] = json!(p);
    if ev["user"].is_object() { ev["user"]["platform"] = json!(p); }
    if ev["type"] == json!("follow") { FOLLOW.lock().insert(js(&ev["user"]["id"]), (true, now_ms() + 3_600_000)); }
    crate::server::on_tiktok_event(ev);
}

// ---------- Kick y Twitch junto con TikTok ----------
/// true = se conectó sola con el live de TikTok; false = la persona la conectó o la quitó a mano y no se toca.
static JUNTAS: Lazy<Mutex<HashMap<&'static str, bool>>> = Lazy::new(|| Mutex::new(HashMap::new()));

/// Empezó el live de TikTok: se conectan también los canales guardados de Kick y Twitch, para que su chat salga junto (ajuste «juntas»).
pub fn acompana() {
    let canales = { let st = crate::state::ST.lock(); let s = &st.cfg["settings"]; if s["juntas"] == json!(false) { return; } ["kick", "twitch"].map(|p| (p, !so(&s[p]["channel"], "").trim().is_empty())) };
    for (p, hay) in canales {
        if !hay || !matches!(js(&status(p)["status"]).as_str(), "desconectado" | "error") { continue; }
        { let mut j = JUNTAS.lock(); if j.get(p) == Some(&false) { continue; } j.insert(p, true); }
        tokio::spawn(crate::server::conecta_canal(p));
    }
}
/// Terminó el live de TikTok: se sueltan las que se conectaron solas, salvo que sigan en directo en su plataforma.
pub fn suelta() {
    let l = std::mem::take(&mut *JUNTAS.lock());
    for (p, sola) in l {
        if !sola || status(p)["live"] == json!(true) { continue; }
        tokio::spawn(async move { if p == "kick" { crate::kick::disconnect(false).await } else { crate::twitch::disconnect(false).await } });
    }
}
/// La persona conectó o quitó una plataforma a mano.
pub fn a_mano(p: &'static str, conecta: bool) {
    if conecta || crate::tiktok::status() == "conectado" { JUNTAS.lock().insert(p, false); } else { JUNTAS.lock().remove(p); }
}
/// Cuántas letras ocupa un texto, contadas como en los overlays (UTF-16).
pub fn letras(s: &str) -> usize { s.encode_utf16().count() }

// ---------- ¿me sigue? (Kick y Twitch no lo dicen en el chat: se pregunta una vez y se recuerda) ----------
/// id → (sigue, hasta cuándo vale la respuesta).
static FOLLOW: Lazy<Mutex<HashMap<String, (bool, i64)>>> = Lazy::new(|| Mutex::new(HashMap::new()));
static ASKING: Lazy<tokio::sync::Semaphore> = Lazy::new(|| tokio::sync::Semaphore::new(2));
static WAITING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ASK_PAUSE: Lazy<Mutex<HashMap<String, i64>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn follower_known(id: &str) -> Option<bool> { FOLLOW.lock().get(id).filter(|(_, t)| *t > now_ms()).map(|(f, _)| *f) }
/// Pregunta a la plataforma (como mucho dos a la vez). Si no responde, cuenta como «no» un rato y no se insiste.
pub async fn follower_ask(u: &Value) -> bool {
    use std::sync::atomic::Ordering::SeqCst;
    let id = js(&u["id"]); let p = js(&u["platform"]);
    if ASK_PAUSE.lock().get(&p).map_or(false, |t| *t > now_ms()) || WAITING.load(SeqCst) >= 20 { return false; }
    WAITING.fetch_add(1, SeqCst);
    let r = { let _g = ASKING.acquire().await; match follower_known(&id) { Some(f) => Ok(f), None => if p == "kick" { crate::kick::follows(u).await } else { crate::twitch::follows(u).await } } };
    WAITING.fetch_sub(1, SeqCst);
    match r {
        Ok(f) => { let mut m = FOLLOW.lock(); if m.len() > 5000 { let t = now_ms(); m.retain(|_, v| v.1 > t); } m.insert(id, (f, now_ms() + if f { 3_600_000 } else { 120_000 })); f }
        Err(e) => {
            ASK_PAUSE.lock().insert(p.clone(), now_ms() + 120_000);
            crate::state::log(format!("Voz del chat: no se pudo comprobar quién te sigue en {} ({e})", if p == "kick" { "Kick" } else { "Twitch" }));
            false
        }
    }
}

pub fn uuid4() -> String {
    let b: [u8; 16] = rand::random();
    let mut b = b; b[6] = (b[6] & 0x0f) | 0x40; b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// Espera antes de reconectar: 3 s, 6 s, 12 s… hasta 60 s.
pub fn backoff(n: u32) -> std::time::Duration { std::time::Duration::from_secs((3u64 << n.min(5)).min(60)) }
