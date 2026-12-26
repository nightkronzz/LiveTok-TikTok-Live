//! Cliente mínimo de OBS WebSocket v5 (OBS 28+): cambiar escena y mostrar/ocultar fuentes.
use crate::util::*;
use crate::wsrpc::{self, Rpc};
use once_cell::sync::Lazy;
use serde_json::{json, Value};
use std::sync::Arc;

static CONN: Lazy<tokio::sync::Mutex<Option<Arc<Rpc>>>> = Lazy::new(|| tokio::sync::Mutex::new(None));

async fn connect(cfg: &Value) -> anyhow::Result<Arc<Rpc>> {
    let key = format!("{}:{}:{}", js(&cfg["host"]), js(&cfg["port"]), js(&cfg["password"]));
    let mut g = CONN.lock().await;
    if let Some(c) = g.as_ref() { if c.key == key && c.alive() { return Ok(c.clone()); } }
    *g = None;
    let pass = js(&cfg["password"]);
    let has_pass = truthy(&cfg["password"]);
    let url = format!("ws://{}:{}", js(&cfg["host"]), js(&cfg["port"]));
    let rpc = wsrpc::open(&url, key, 4000, move |m, out| {
        match n0(&m["op"]) as i64 {
            0 => { // Hello
                let mut d = json!({ "rpcVersion": 1, "eventSubscriptions": 0 });
                let a = &m["d"]["authentication"];
                if truthy(a) {
                    if !has_pass { return Some(Err("OBS pide contraseña".into())); }
                    d["authentication"] = json!(sha256_b64(&(sha256_b64(&(pass.clone() + &js(&a["salt"]))) + &js(&a["challenge"]))));
                }
                out.push(json!({ "op": 1, "d": d })); None
            }
            2 => Some(Ok(())), // Identified
            _ => None,
        }
    }, |m, pending| {
        if n0(&m["op"]) as i64 != 7 { return; }
        let id = js(&m["d"]["requestId"]);
        if let Some(p) = pending.lock().remove(&id) {
            let st = &m["d"]["requestStatus"];
            let _ = p.send(if truthy(&st["result"]) { Ok(if m["d"]["responseData"].is_null() { json!({}) } else { m["d"]["responseData"].clone() }) }
                else { Err(format!("OBS: {}", so(&st["comment"], "error"))) });
        }
    }).await.map_err(|e| anyhow::anyhow!("OBS: {}", if e.to_string().contains("tiempo") || e.to_string().contains("pide") { e.to_string() } else { "no se pudo conectar (¿OBS abierto y WebSocket activado?)".into() }))?;
    let rpc = Arc::new(rpc);
    *g = Some(rpc.clone());
    Ok(rpc)
}

async fn request(cfg: &Value, request_type: &str, data: Value) -> anyhow::Result<Value> {
    let c = connect(cfg).await?;
    let id = uuid();
    c.call(id.clone(), json!({ "op": 6, "d": { "requestType": request_type, "requestId": id, "requestData": data } }), 4000, "OBS no respondió").await
}

pub async fn set_scene(cfg: &Value, scene: &Value) -> anyhow::Result<()> {
    request(cfg, "SetCurrentProgramScene", json!({ "sceneName": scene })).await.map(|_| ())
}
pub async fn set_source_visible(cfg: &Value, scene: &Value, source: &Value, visible: &Value) -> anyhow::Result<()> {
    let r = request(cfg, "GetSceneItemId", json!({ "sceneName": scene, "sourceName": source })).await?;
    let item = r["sceneItemId"].clone();
    let vis = if visible.is_null() || js(visible) == "toggle" {
        let e = request(cfg, "GetSceneItemEnabled", json!({ "sceneName": scene, "sceneItemId": item })).await?;
        !truthy(&e["sceneItemEnabled"])
    } else { truthy(visible) };
    request(cfg, "SetSceneItemEnabled", json!({ "sceneName": scene, "sceneItemId": item, "sceneItemEnabled": vis })).await.map(|_| ())
}
/// Overlay de LiveTok al que apunta una fuente de navegador: («top.html», «mode=likes&key=…»).
fn overlay_de(url: &str, puerto: u16) -> Option<(String, String)> {
    let (host, ruta) = url.trim().strip_prefix("http://")?.split_once('/')?;
    if !host.ends_with(&format!(":{puerto}")) { return None; }
    let (file, query) = ruta.strip_prefix("overlay/")?.split_once('?').unwrap_or((ruta.strip_prefix("overlay/")?, ""));
    let query = query.split('#').next().unwrap_or("");
    file.ends_with(".html").then(|| (file.to_string(), query.to_string()))
}
/// Recarga en OBS las fuentes de navegador con overlays de LiveTok, como su botón «Actualizar». Es la única forma de
/// recuperar las que se quedaron en blanco. Con `solo_caidas` no toca las que ya están conectadas y con `solo`, únicamente las de ese overlay. Devuelve cuántas recargó.
pub async fn recarga(cfg: &Value, solo_caidas: bool, solo: &str) -> anyhow::Result<usize> {
    let r = request(cfg, "GetInputList", json!({ "inputKind": "browser_source" })).await?;
    let mut n = 0;
    for i in arr(&r["inputs"]) {
        let nombre = &i["inputName"];
        let Ok(s) = request(cfg, "GetInputSettings", json!({ "inputName": nombre })).await else { continue };
        if truthy(&s["inputSettings"]["is_local_file"]) { continue; }
        let Some((file, query)) = overlay_de(&js(&s["inputSettings"]["url"]), crate::server::port()) else { continue };
        let id = crate::overlays::id(&file, &query);
        if (!solo.is_empty() && id != solo) || (solo_caidas && crate::overlays::is_open(&id)) { continue; }
        if request(cfg, "PressInputPropertiesButton", json!({ "inputName": nombre, "propertyName": "refreshnocache" })).await.is_ok() { n += 1; }
    }
    Ok(n)
}
/// Al abrir LiveTok: si OBS se abrió antes, recarga solas las fuentes que se quedaron en blanco.
pub async fn al_abrir() {
    for espera in [8, 20, 40] {
        tokio::time::sleep(std::time::Duration::from_secs(espera)).await;
        let cfg = crate::state::ST.lock().cfg["settings"]["obs"].clone();
        if !truthy(&cfg["enabled"]) { continue; }
        if let Ok(n) = recarga(&cfg, true, "").await { if n > 0 { crate::state::log(format!("OBS: {n} overlays recargados")); } }
    }
}
/// Enciende el búfer de repetición si no lo estaba. Devuelve si ya estaba en marcha.
pub async fn bufer(cfg: &Value) -> anyhow::Result<bool> {
    let r = request(cfg, "GetReplayBufferStatus", json!({})).await.map_err(|e| if e.to_string().contains("no se pudo conectar") { e } else { anyhow::anyhow!("activa el «Búfer de repetición» en OBS (Ajustes → Salida)") })?;
    if truthy(&r["outputActive"]) { return Ok(true); }
    request(cfg, "StartReplayBuffer", json!({})).await?;
    Ok(false)
}
/// Guarda los últimos segundos y devuelve el archivo. None = el búfer estaba apagado (se acaba de encender).
pub async fn clip(cfg: &Value, espera: f64) -> anyhow::Result<Option<String>> {
    if !bufer(cfg).await? { return Ok(None); }
    // Un momento más, para que en el clip se vea la reacción.
    tokio::time::sleep(std::time::Duration::from_millis((espera * 1000.0) as u64)).await;
    let ruta = |r: anyhow::Result<Value>| r.map(|r| so(&r["savedReplayPath"], "")).unwrap_or_default();
    let antes = ruta(request(cfg, "GetLastReplayBufferReplay", json!({})).await);
    request(cfg, "SaveReplayBuffer", json!({})).await?;
    for _ in 0..20 {
        tokio::time::sleep(std::time::Duration::from_millis(400)).await;
        let r = ruta(request(cfg, "GetLastReplayBufferReplay", json!({})).await);
        if !r.is_empty() && r != antes { return Ok(Some(r)); }
    }
    anyhow::bail!("OBS no guardó el clip")
}
pub async fn list_scenes(cfg: &Value) -> anyhow::Result<Value> {
    let r = request(cfg, "GetSceneList", json!({})).await?;
    Ok(Value::Array(arr(&r["scenes"]).iter().rev().map(|s| s["sceneName"].clone()).collect()))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn reconoce_los_overlays() {
        let si = |u: &str| overlay_de(u, 8787).map(|(f, q)| crate::overlays::id(&f, &q));
        assert_eq!(si("http://localhost:8787/overlay/chat.html").as_deref(), Some("chat.html"));
        assert_eq!(si("http://192.168.1.5:8787/overlay/top.html?mode=likes&key=abc").as_deref(), Some("top.html?mode=likes"));
        for no in ["https://www.youtube.com/", "http://localhost:8787/", "http://localhost:9000/overlay/chat.html", "http://localhost:8787/overlay/common.js", ""] { assert_eq!(si(no), None, "{no}"); }
    }
}
