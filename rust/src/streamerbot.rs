//! Cliente del servidor WebSocket de Streamer.bot (Servers/Clients → WebSocket Server, puerto 8080 por defecto).
use crate::state::ST;
use crate::util::*;
use crate::wsrpc::{self, Rpc};
use once_cell::sync::Lazy;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

static CONN: Lazy<tokio::sync::Mutex<Option<Arc<Rpc>>>> = Lazy::new(|| tokio::sync::Mutex::new(None));
static SEQ: AtomicU64 = AtomicU64::new(0);
fn conf() -> Value { ST.lock().cfg["features"]["streamerbot"].clone() }

fn route(m: &Value, p: &wsrpc::Pending) {
    let id = js(&m["id"]);
    if !truthy(&m["id"]) { return; }
    if let Some(s) = p.lock().remove(&id) {
        let _ = s.send(if js(&m["status"]) == "error" { Err(so(&m["error"], "error")) } else { Ok(m.clone()) });
    }
}

async fn connect() -> anyhow::Result<Arc<Rpc>> {
    let mut g = CONN.lock().await;
    if let Some(c) = g.as_ref() { if c.alive() { return Ok(c.clone()); } }
    let c = conf();
    let url = format!("ws://{}:{}/", so(&c["host"], "127.0.0.1"), nd(&c["port"], 8080.0) as u16);
    let pass = js(&c["password"]); let has_pass = truthy(&c["password"]);
    let auth_id = std::sync::Arc::new(parking_lot::Mutex::new(None::<String>));
    let aid = auth_id.clone();
    // Autenticación opcional: sha256(sha256(password + salt) + challenge).
    let rpc = wsrpc::open(&url, String::new(), 6000, move |m, out| {
        if js(&m["request"]) == "Hello" {
            let a = &m["authentication"];
            if truthy(a) {
                if !has_pass { return Some(Err("pide contraseña".into())); }
                let id = format!("lt{}", SEQ.fetch_add(1, Ordering::SeqCst) + 1);
                out.push(json!({ "request": "Authenticate", "authentication": sha256_b64(&(sha256_b64(&(pass.clone() + &js(&a["salt"]))) + &js(&a["challenge"]))), "id": id }));
                *aid.lock() = Some(id); return None;
            }
            return Some(Ok(()));
        }
        if let Some(id) = aid.lock().as_ref() { if js(&m["id"]) == *id { return Some(if js(&m["status"]) == "error" { Err(so(&m["error"], "error")) } else { Ok(()) }); } }
        None
    }, route).await.map_err(|e| anyhow::anyhow!("Streamer.bot no responde: {e}"))?;
    let rpc = Arc::new(rpc);
    *g = Some(rpc.clone());
    Ok(rpc)
}

async fn send(msg: Value) -> anyhow::Result<Value> {
    let c = connect().await?;
    let id = format!("lt{}", SEQ.fetch_add(1, Ordering::SeqCst) + 1);
    c.call(id.clone(), spread(&msg, json!({ "id": id })), 5000, "Streamer.bot no contestó").await
}

pub async fn actions() -> anyhow::Result<Value> {
    if !truthy(&conf()["enabled"]) { anyhow::bail!("Activa Streamer.bot en Ajustes"); }
    let r = send(json!({ "request": "GetActions" })).await?;
    Ok(Value::Array(arr(&r["actions"]).iter().map(|a| json!({ "id": a["id"], "name": a["name"], "group": a["group"], "enabled": a["enabled"] })).collect()))
}
pub async fn do_action(name_or_id: &Value, args: Value) -> anyhow::Result<()> {
    if !truthy(&conf()["enabled"]) { anyhow::bail!("Activa Streamer.bot en Ajustes"); }
    if !truthy(name_or_id) { anyhow::bail!("Elige una acción de Streamer.bot"); }
    let s = js(name_or_id);
    let is_id = regex::Regex::new(r"(?i)^[0-9a-f-]{36}$").unwrap().is_match(&s);
    let action = if is_id { json!({ "id": s }) } else { json!({ "name": s }) };
    send(json!({ "request": "DoAction", "action": action, "args": args })).await.map(|_| ())
}
pub async fn close() { *CONN.lock().await = None; }
