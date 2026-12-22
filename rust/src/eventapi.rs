//! API de eventos: WebSocket local (ws://localhost:21213/) que reenvía cada evento del live
//! a tus propios juegos, widgets o scripts. Formato: { "event": "gift", "data": { ... } }
use crate::state::{log, ST};
use crate::util::*;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::{HeaderValue, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::broadcast;

struct Inner { port: u16, host: &'static str, handle: Option<tokio::task::JoinHandle<()>> }
static S: Lazy<Mutex<Inner>> = Lazy::new(|| Mutex::new(Inner { port: 0, host: "", handle: None }));
static TX: Lazy<broadcast::Sender<Arc<str>>> = Lazy::new(|| broadcast::channel(2048).0);
static CLIENTS: AtomicUsize = AtomicUsize::new(0);
pub fn clients() -> usize { CLIENTS.load(Ordering::SeqCst) }

/// lan: escuchar también en la red local. main_port: el puerto de LiveTok (para validar la clave igual que el panel).
pub fn listen(port: u16, lan: bool, main_port: u16) {
    let port = if port == 0 { 21213 } else { port };
    let host = if lan { "0.0.0.0" } else { "127.0.0.1" };
    let mut s = S.lock();
    if s.handle.is_some() && s.port == port && s.host == host { return; }
    if let Some(h) = s.handle.take() { h.abort(); }
    s.port = port; s.host = host;
    s.handle = Some(tokio::spawn(async move {
        let l = match tokio::net::TcpListener::bind((host, port)).await {
            Ok(l) => l,
            Err(e) => { log(format!("🔌 API de eventos: no se pudo abrir el puerto {port} ({})", e.kind())); S.lock().handle = None; S.lock().port = 0; return; }
        };
        let app = axum::Router::new().fallback(move |ConnectInfo(addr): ConnectInfo<SocketAddr>, req: Request<axum::body::Body>| handler(addr, req, port, main_port));
        let _ = axum::serve(l, app.into_make_service_with_connect_info::<SocketAddr>()).await;
    }));
}

async fn handler(addr: SocketAddr, req: Request<axum::body::Body>, port: u16, main_port: u16) -> Response {
    let (mut parts, _) = req.into_parts();
    let is_ws = parts.headers.get("upgrade").and_then(|v| v.to_str().ok()).map_or(false, |v| v.eq_ignore_ascii_case("websocket"));
    if !is_ws {
        return ([("content-type", "text/plain; charset=utf-8")], format!("LiveTok Event API: conecta por WebSocket a ws://localhost:{port}/")).into_response();
    }
    // Propio PC siempre; red local solo con la clave (?key=…). Se valida como si fuera el puerto principal.
    let mut h = parts.headers.clone();
    let host = h.get("host").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let base = match host.rfind(':') { Some(i) if host[i + 1..].chars().all(|c| c.is_ascii_digit()) => &host[..i], _ => host.as_str() };
    if let Ok(v) = HeaderValue::from_str(&format!("{base}:{main_port}")) { h.insert("host", v); }
    let lan = ST.lock().cfg["settings"]["lan"].clone();
    if !crate::access::check(&h, &parts.uri, addr.ip(), main_port, &lan).ok { return StatusCode::UNAUTHORIZED.into_response(); }
    match WebSocketUpgrade::from_request_parts(&mut parts, &()).await {
        Ok(up) => up.on_upgrade(client),
        Err(e) => e.into_response(),
    }
}

async fn client(mut ws: WebSocket) {
    CLIENTS.fetch_add(1, Ordering::SeqCst);
    let mut rx = TX.subscribe();
    let _ = ws.send(Message::text(json!({ "event": "hello", "data": { "app": "LiveTok" } }).to_string())).await;
    loop {
        tokio::select! {
            m = rx.recv() => match m { Ok(s) => if ws.send(Message::text(s.to_string())).await.is_err() { break }, Err(broadcast::error::RecvError::Lagged(_)) => {}, Err(_) => break },
            r = ws.recv() => match r { Some(Ok(_)) => {}, _ => break },
        }
    }
    CLIENTS.fetch_sub(1, Ordering::SeqCst);
}

pub fn emit(ev: &Value) {
    if clients() == 0 { return; }
    let t = js(&ev["type"]);
    let name = match t.as_str() { "viewers" => "roomUser", "join" => "member", x => x };
    let _ = TX.send(Arc::from(json!({ "event": name, "data": ev }).to_string()));
}
pub fn close() { let mut s = S.lock(); if let Some(h) = s.handle.take() { h.abort(); } s.port = 0; }
