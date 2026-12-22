//! Cliente WebSocket de petición/respuesta reutilizable (OBS WebSocket v5 y Streamer.bot).
use futures_util::{SinkExt, StreamExt};
use parking_lot::Mutex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};
use tokio_tungstenite::tungstenite::Message;

pub type Pending = Arc<Mutex<HashMap<String, oneshot::Sender<Result<Value, String>>>>>;

pub struct Rpc { pub key: String, tx: mpsc::UnboundedSender<String>, pub pending: Pending }

impl Rpc {
    pub fn alive(&self) -> bool { !self.tx.is_closed() }
    pub async fn call(&self, id: String, msg: Value, timeout_ms: u64, timeout_err: &str) -> anyhow::Result<Value> {
        let (t, r) = oneshot::channel();
        self.pending.lock().insert(id.clone(), t);
        self.tx.send(msg.to_string()).map_err(|_| anyhow::anyhow!("desconectado"))?;
        match tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), r).await {
            Ok(Ok(Ok(v))) => Ok(v),
            Ok(Ok(Err(e))) => Err(anyhow::anyhow!(e)),
            _ => { self.pending.lock().remove(&id); Err(anyhow::anyhow!(timeout_err.to_string())) }
        }
    }
}

/// Conecta; `handshake` recibe cada mensaje hasta devolver Some(Ok) (listo) o Some(Err); puede responder con `send`.
/// Después, `route` reparte las respuestas por id.
pub async fn open<H, R>(url: &str, key: String, timeout_ms: u64, mut handshake: H, route: R) -> anyhow::Result<Rpc>
where
    H: FnMut(&Value, &mut Vec<Value>) -> Option<Result<(), String>> + Send,
    R: Fn(&Value, &Pending) + Send + Sync + 'static,
{
    let fut = async {
        let (ws, _) = tokio_tungstenite::connect_async(url).await?;
        let (mut w, mut r) = ws.split();
        loop {
            let Some(m) = r.next().await else { anyhow::bail!("conexión cerrada") };
            let Message::Text(t) = m? else { continue };
            let Ok(v) = serde_json::from_str::<Value>(&t) else { continue };
            let mut out = vec![];
            let done = handshake(&v, &mut out);
            for o in out { w.send(Message::text(o.to_string())).await?; }
            match done { Some(Ok(())) => break, Some(Err(e)) => anyhow::bail!(e), None => {} }
        }
        anyhow::Ok((w, r))
    };
    let (mut w, mut r) = tokio::time::timeout(std::time::Duration::from_millis(timeout_ms), fut).await
        .map_err(|_| anyhow::anyhow!("tiempo de espera agotado"))??;
    let pending: Pending = Arc::new(Mutex::new(HashMap::new()));
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    let p2 = pending.clone();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                out = rx.recv() => match out { Some(s) => if w.send(Message::text(s)).await.is_err() { break }, None => break },
                m = r.next() => match m {
                    Some(Ok(Message::Text(t))) => if let Ok(v) = serde_json::from_str::<Value>(&t) { route(&v, &p2) },
                    Some(Ok(_)) => {}, _ => break,
                },
            }
        }
        for (_, s) in p2.lock().drain() { let _ = s.send(Err("desconectado".into())); }
    });
    Ok(Rpc { key, tx, pending })
}
