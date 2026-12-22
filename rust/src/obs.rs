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
pub async fn list_scenes(cfg: &Value) -> anyhow::Result<Value> {
    let r = request(cfg, "GetSceneList", json!({})).await?;
    Ok(Value::Array(arr(&r["scenes"]).iter().rev().map(|s| s["sceneName"].clone()).collect()))
}
