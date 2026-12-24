//! Control de acceso:
//! - Desde el propio PC (127.0.0.1 / ::1): siempre permitido.
//! - Desde otro equipo: solo con el modo red activo, IP privada y la clave (?key=… la primera vez; luego cookie).
//! - Siempre: Host = localhost, una IP de este PC o su nombre en la red (evita DNS rebinding) y Origin del mismo sitio (evita CSRF).
//!   La extensión de YouTube es la única excepción: desde este PC puede abrir su conexión (/ws?role=musica) y nada más.
//! - El Minecraft de otro PC no usa la clave de la red: /ws?role=minecraft comprueba la suya (ver mcenlace.rs).
use crate::util::*;
use axum::http::{HeaderMap, Uri};
use serde_json::Value;
use std::net::IpAddr;

pub fn lan_ips() -> Vec<String> {
    if_addrs::get_if_addrs().map(|v| v.into_iter().filter(|i| !i.is_loopback()).filter_map(|i| match i.ip() {
        IpAddr::V4(a) if !a.is_link_local() => Some(a.to_string()), _ => None }).collect()).unwrap_or_default()
}
/// Nombre de este PC en la red («mi-pc» y «mi-pc.local»): no cambia aunque el router le dé otra IP.
pub fn pc_names() -> Vec<String> {
    let n = std::env::var("COMPUTERNAME").unwrap_or_default().trim().to_lowercase();
    if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') { return vec![]; }
    vec![n.clone(), format!("{n}.local")]
}
fn plain(ip: IpAddr) -> IpAddr { match ip { IpAddr::V6(v) => v.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(ip), x => x } }
pub fn is_loopback(ip: IpAddr) -> bool { let p = plain(ip); p == IpAddr::from([127, 0, 0, 1]) || p == "::1".parse::<IpAddr>().unwrap() }
pub fn is_private(ip: IpAddr) -> bool {
    let p = plain(ip);
    if is_loopback(p) { return true; }
    match p {
        IpAddr::V4(a) => { let o = a.octets(); o[0] == 10 || (o[0] == 192 && o[1] == 168) || (o[0] == 172 && (16..=31).contains(&o[1])) }
        IpAddr::V6(a) => { let s = a.segments()[0]; (s & 0xfe00) == 0xfc00 || (s & 0xffc0) == 0xfe80 }
    }
}
pub fn ip_text(ip: IpAddr) -> String { plain(ip).to_string() }

pub struct Access { pub ok: bool, pub remote: bool, pub key_from_query: bool, pub reason: &'static str }
fn deny(reason: &'static str) -> Access { Access { ok: false, remote: false, key_from_query: false, reason } }

fn cookie(h: &HeaderMap, name: &str) -> String {
    let c = h.get("cookie").and_then(|v| v.to_str().ok()).unwrap_or("");
    for part in c.split(';').map(|s| s.trim()) {
        if let Some(i) = part.find('=') { if i > 0 && &part[..i] == name { return urlencoding::decode(&part[i + 1..]).map(|s| s.to_string()).unwrap_or_default(); } }
    }
    String::new()
}
pub fn query_param(uri: &Uri, name: &str) -> String {
    uri.query().and_then(|q| url::form_urlencoded::parse(q.as_bytes()).find(|(k, _)| k == name).map(|(_, v)| v.to_string())).unwrap_or_default()
}

/// lan = settings.lan ({ enabled, token })
pub fn check(h: &HeaderMap, uri: &Uri, remote_ip: IpAddr, port: u16, lan: &Value) -> Access {
    let host = h.get("host").and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
    let (host_name, host_port) = match host.rfind(':') {
        Some(i) if !host[i + 1..].is_empty() && host[i + 1..].chars().all(|c| c.is_ascii_digit()) && !host.ends_with(']') => (host[..i].to_string(), host[i + 1..].parse::<u32>().unwrap_or(0)),
        _ => (host.clone(), 80),
    };
    let host_name = host_name.trim_start_matches('[').trim_end_matches(']').to_string();
    let enabled = truthy(&lan["enabled"]);
    let local = is_loopback(remote_ip);
    let host_ok = host_port == port as u32 && (host_name == "localhost" || host_name == "127.0.0.1" || ((enabled || local) && (pc_names().contains(&host_name) || lan_ips().contains(&host_name))));
    if !host_ok { return deny("host"); }
    if let Some(origin) = h.get("origin").and_then(|v| v.to_str().ok()) {
        let o = origin.trim_start_matches("https://").trim_start_matches("http://").to_lowercase();
        let musica = local && origin == crate::youtube::ORIGEN && uri.path() == "/ws" && query_param(uri, "role") == "musica";
        if origin != "null" && o != host && !musica { return deny("origin"); }
    }
    if local { return Access { ok: true, remote: false, key_from_query: false, reason: "" }; }
    if !enabled { return deny("lan-off"); }
    if !is_private(remote_ip) { return deny("not-private"); }
    // La página del mod no enseña nada de la cuenta: se puede abrir desde el PC en el que se juega sin la clave.
    if uri.path() == "/mod" || uri.path().starts_with("/mod/") { return Access { ok: true, remote: true, key_from_query: false, reason: "" }; }
    if uri.path() == "/ws" && query_param(uri, "role") == "minecraft" { return Access { ok: true, remote: true, key_from_query: false, reason: "" }; }
    let q = query_param(uri, "key");
    let key = if !q.is_empty() { q.clone() } else if let Some(k) = h.get("x-livetok-key").and_then(|v| v.to_str().ok()) { k.to_string() } else { cookie(h, "lt_key") };
    let token = js(&lan["token"]);
    if key.is_empty() || !truthy(&lan["token"]) || !same(&key, &token) { return deny("key"); }
    Access { ok: true, remote: true, key_from_query: !q.is_empty(), reason: "" }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn la_extension_solo_entra_a_lo_suyo() {
        let ve = |origen: &str, ruta: &str, ip: &str| { let mut h = HeaderMap::new(); h.insert("host", "127.0.0.1:8787".parse().unwrap()); h.insert("origin", origen.parse().unwrap()); check(&h, &ruta.parse().unwrap(), ip.parse().unwrap(), 8787, &serde_json::json!({ "enabled": true, "token": "abc" })).ok };
        let ext = crate::youtube::ORIGEN;
        assert!(ve(ext, "/ws?role=musica", "127.0.0.1"));
        assert!(!ve(ext, "/ws", "127.0.0.1")); assert!(!ve(ext, "/api/features", "127.0.0.1")); assert!(!ve(ext, "/ws?role=musica&key=abc", "192.168.1.50"));
        assert!(!ve("https://www.youtube.com", "/ws?role=musica", "127.0.0.1")); assert!(!ve("chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "/ws?role=musica", "127.0.0.1"));
    }
    #[test]
    fn el_mod_se_descarga_sin_clave_y_lo_demas_no() {
        let Some(ip) = lan_ips().first().cloned() else { return }; let mut h = HeaderMap::new(); h.insert("host", format!("{ip}:8787").parse().unwrap());
        let ve = |ruta: &str, de: &str, on: bool| check(&h, &ruta.parse().unwrap(), de.parse().unwrap(), 8787, &serde_json::json!({ "enabled": on, "token": "abc" }));
        assert!(ve("/mod", "192.168.1.50", true).ok); assert!(ve("/mod/livetok-mc-2.1.1.jar", "192.168.1.50", true).ok);
        for r in ["/", "/api/state", "/modos.json", "/api/mc/juegos", "/mo"] { assert_eq!(ve(r, "192.168.1.50", true).reason, "key", "{r}"); }
        for n in pc_names() {
            let mut h = HeaderMap::new(); h.insert("host", format!("{n}:8787").parse().unwrap());
            let por = |ruta: &str, on: bool| check(&h, &ruta.parse().unwrap(), "192.168.1.50".parse().unwrap(), 8787, &serde_json::json!({ "enabled": on, "token": "abc" }));
            assert!(por("/?key=abc", true).ok); assert_eq!(por("/", true).reason, "key"); assert_eq!(por("/?key=abc", false).reason, "host");
        }
        let mut x = HeaderMap::new(); x.insert("host", "otro-pc.local:8787".parse().unwrap());
        assert_eq!(check(&x, &"/?key=abc".parse().unwrap(), "192.168.1.50".parse().unwrap(), 8787, &serde_json::json!({ "enabled": true, "token": "abc" })).reason, "host");
        // El Minecraft de otro PC: solo su conexión, solo desde la red y solo con la red activada. Su clave la mira mcenlace.
        assert!(ve("/ws?role=minecraft", "192.168.1.50", true).ok); assert_eq!(ve("/ws?role=minecraft", "8.8.8.8", true).reason, "not-private"); assert!(!ve("/ws?role=minecraft", "192.168.1.50", false).ok);
        for r in ["/ws", "/ws?role=agent", "/ws?role=agent&role=minecraft", "/api/state?role=minecraft", "/api/mc/vincular?role=minecraft"] { assert_eq!(ve(r, "192.168.1.50", true).reason, "key", "{r}"); }
        assert!(!ve("/mod", "192.168.1.50", false).ok); assert_eq!(ve("/mod", "8.8.8.8", true).reason, "not-private"); assert!(ve("/?key=abc", "192.168.1.50", true).ok);
    }
}

pub fn denied_html(reason: &str) -> String {
    let msg = match reason {
        "lan-off" => "El acceso desde otros equipos está desactivado. Actívalo en LiveTok → Ajustes → Red local.",
        "not-private" => "Solo se permite el acceso desde tu red local.",
        "key" => "Falta la clave de acceso. Copia la dirección completa (con <b>?key=…</b>) desde LiveTok → Ajustes → Red local.",
        "host" => "Dirección no permitida.", "origin" => "Petición no permitida.", _ => "Acceso no permitido.",
    };
    format!("<!DOCTYPE html><meta charset=\"utf-8\"><title>LiveTok</title>\n<body style=\"font-family:Segoe UI,sans-serif;background:#0b0912;color:#e9d5ff;display:grid;place-items:center;height:90vh;text-align:center\">\n<div><h2>🔒 LiveTok</h2><p>{msg}</p></div></body>")
}
