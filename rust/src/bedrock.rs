//! Minecraft Bedrock: el juego se conecta a nosotros con /connect localhost:<puerto>
//! y le mandamos comandos como "commandRequest". No necesita servidor ni mods.
use crate::state::{broadcast, log};
use crate::util::*;
use futures_util::{SinkExt, StreamExt};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::json;
use std::collections::HashMap;
use tokio::sync::{mpsc, oneshot};
use tokio_tungstenite::tungstenite::Message;

struct Inner {
    port: u16,
    listener: Option<tokio::task::JoinHandle<()>>,
    client: Option<(u64, mpsc::UnboundedSender<String>)>,
    pending: HashMap<String, oneshot::Sender<String>>,
    seq: u64,
}
static B: Lazy<Mutex<Inner>> = Lazy::new(|| Mutex::new(Inner { port: 0, listener: None, client: None, pending: HashMap::new(), seq: 0 }));

pub fn connected() -> bool { B.lock().client.as_ref().map_or(false, |c| !c.1.is_closed()) }

pub fn listen(port: u16) {
    let mut b = B.lock();
    if b.listener.is_some() && b.port == port { return; }
    if let Some(h) = b.listener.take() { h.abort(); }
    b.client = None; b.port = port;
    b.listener = Some(tokio::spawn(async move {
        // Escucha en todas las interfaces para que una consola o móvil en la misma red pueda conectarse.
        let l = match tokio::net::TcpListener::bind(("0.0.0.0", port)).await {
            Ok(l) => l,
            Err(e) => { log(format!("Bedrock: no se pudo abrir el puerto {port} ({e})")); return; }
        };
        loop {
            let Ok((sock, _)) = l.accept().await else { continue };
            tokio::spawn(async move {
                let Ok(ws) = tokio_tungstenite::accept_async(sock).await else { return };
                let (mut tx, mut rx) = ws.split();
                let (otx, mut orx) = mpsc::unbounded_channel::<String>();
                let id = { let mut b = B.lock(); b.seq += 1; let id = b.seq; b.client = Some((id, otx)); id };
                broadcast(json!({ "kind": "bedrock", "connected": true }));
                log("Bedrock: Minecraft conectado ✔");
                let writer = tokio::spawn(async move { while let Some(m) = orx.recv().await { if tx.send(Message::text(m)).await.is_err() { break; } } });
                while let Some(Ok(m)) = rx.next().await {
                    if let Message::Text(t) = m {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) {
                            let rid = js(&v["header"]["requestId"]);
                            if js(&v["header"]["messagePurpose"]) == "commandResponse" {
                                if let Some(p) = B.lock().pending.remove(&rid) { let _ = p.send(so(&v["body"]["statusMessage"], "")); }
                            }
                        }
                    }
                }
                writer.abort();
                let mine = { let mut b = B.lock(); if b.client.as_ref().map_or(false, |c| c.0 == id) { b.client = None; true } else { false } };
                if mine { broadcast(json!({ "kind": "bedrock", "connected": false })); log("Bedrock: desconectado"); }
            });
        }
    }));
}

pub async fn run(command: &str) -> anyhow::Result<String> {
    let request_id = uuid();
    let (tx, rx) = oneshot::channel();
    {
        let mut b = B.lock();
        let Some((_, c)) = b.client.as_ref().filter(|c| !c.1.is_closed()) else { anyhow::bail!("Bedrock no conectado: escribe /connect localhost:{} en el chat del juego", b.port) };
        let msg = json!({
            "header": { "version": 1, "requestId": request_id, "messagePurpose": "commandRequest", "messageType": "commandRequest" },
            "body": { "version": 1, "commandLine": command.strip_prefix('/').unwrap_or(command), "origin": { "type": "player" } }
        });
        let _ = c.send(msg.to_string());
        b.pending.insert(request_id.clone(), tx);
    }
    match tokio::time::timeout(std::time::Duration::from_secs(3), rx).await {
        Ok(Ok(s)) => Ok(s),
        _ => { B.lock().pending.remove(&request_id); Ok(String::new()) }
    }
}

pub fn close() { let mut b = B.lock(); if let Some(h) = b.listener.take() { h.abort(); } b.client = None; b.port = 0; }
