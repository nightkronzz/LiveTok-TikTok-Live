//! Agentes: el programita del PC del juego (LiveTok-Agente.cmd) que pulsa las teclas y lee la voz allí.
use crate::state::{broadcast, ST};
use crate::system::{self, Voice};
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use tokio::sync::mpsc;

pub struct Agent { pub id: u64, pub name: String, pub ip: String, pub voices: Vec<String>, pub tx: mpsc::UnboundedSender<String> }
pub static AGENTS: Lazy<Mutex<Vec<Agent>>> = Lazy::new(|| Mutex::new(vec![]));

pub fn list() -> Value { Value::Array(AGENTS.lock().iter().map(|a| json!({ "name": a.name, "ip": a.ip, "voices": a.voices.len() })).collect()) }
pub fn push() { broadcast(json!({ "kind": "agents", "agents": list() })); }
pub fn count() -> usize { AGENTS.lock().len() }
pub fn voices() -> Option<Vec<String>> { AGENTS.lock().iter().find(|a| !a.voices.is_empty()).map(|a| a.voices.clone()) }

fn send(msg: Value) -> anyhow::Result<()> {
    let a = AGENTS.lock();
    let live: Vec<&Agent> = a.iter().filter(|x| !x.tx.is_closed()).collect();
    if live.is_empty() { anyhow::bail!("No hay ningún agente conectado en el PC del juego"); }
    let data = spread(&json!({ "kind": "agent" }), msg).to_string();
    for x in live { let _ = x.tx.send(data.clone()); }
    Ok(())
}
/// ¿'keys' / 'tts' van al agente? ('auto' = si hay alguno conectado)
pub fn route(which: &str) -> bool { let m = so(&ST.lock().cfg["settings"]["agent"][which], "local"); route_mode(&m) }
pub fn route_mode(m: &str) -> bool { m == "agent" || (m == "auto" && count() > 0) }

/// Teclas: en este PC o en el PC del juego. La combinación se valida aquí antes de enviarla.
pub async fn keys(combo: &str, hold_ms: &Value) -> anyhow::Result<()> {
    if !route("keys") { return system::press_keys(combo, hold_ms).await; }
    let hold = system::hold(hold_ms);
    send(json!({ "op": "keys", "codes": system::parse_keys(combo)?, "hold": hold }))?;
    tokio::time::sleep(std::time::Duration::from_millis(hold + 60)).await;
    Ok(())
}
/// Pausa: que se calle también la voz del otro PC.
pub fn calla() { let _ = send(json!({ "op": "calla" })); }
/// Voz: en este PC o en el PC del juego. mode = settings.agent.tts (se pasa para no volver a bloquear el estado).
pub fn speak_out(text: &str, o: Voice, mode: &str) {
    // Las voces nuevas solo se generan aquí; el agente del otro PC usa las de Windows.
    if !route_mode(mode) || o.voice.contains(':') || o.voice.contains('#') { return system::speak(text, o); }
    let _ = send(json!({ "op": "speak", "text": cut(&crate::habla::llano(text), 300), "voice": o.voice, "rate": jn(if o.rate.is_nan() { 0.0 } else { o.rate }), "volume": jn(o.volume), "pitch": if o.pitch.is_empty() { "medium".into() } else { o.pitch } }));
}
