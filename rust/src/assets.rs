//! Archivos de la app (panel, overlays, presets, catálogo de regalos, agente y mod de Minecraft) dentro de livetok.exe.
//! Con `cargo run` (sin optimizar) el panel y los overlays se leen del disco: basta con recargar la página para ver un cambio.
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use once_cell::sync::Lazy;
use rust_embed::{EmbeddedFile, RustEmbed};
use sha2::{Digest, Sha256};
use std::borrow::Cow;

#[derive(RustEmbed)]
#[folder = "../public/"]
#[prefix = "public/"]
struct Panel;

#[derive(RustEmbed)]
#[folder = "../presets/"]
#[prefix = "presets/"]
struct Presets;

#[derive(RustEmbed)]
#[folder = "../recursos/"]
#[prefix = "recursos/"]
struct Recursos;

/// Mod de Minecraft (un solo .jar para el servidor y para el juego) y las piezas del servidor con su suma.
pub const MOD_JAR: &[u8] = include_bytes!(env!("LIVETOK_MOD_JAR"));
pub const MOD_VERSION: &str = env!("LIVETOK_MOD_VERSION");
pub const MOD_SERVIDOR: &str = include_str!("../../minecraft-mod/servidor.json");

fn archivo(path: &str) -> Option<EmbeddedFile> { Panel::get(path).or_else(|| Presets::get(path)).or_else(|| Recursos::get(path)) }
pub fn get(path: &str) -> Option<Cow<'static, [u8]>> { archivo(path).map(|f| f.data) }
pub fn text(path: &str) -> Option<String> { get(path).map(|b| String::from_utf8_lossy(&b).into_owned()) }
/// Presets incluidos («presets/<nombre>.json»), ordenados como el explorador de Windows.
pub fn presets() -> Vec<String> {
    let mut v: Vec<String> = Presets::iter().map(|p| p.into_owned()).collect();
    v.sort_by_key(|p| p.to_lowercase());
    v
}

fn short_hash(b: &[u8]) -> String { b.iter().take(8).map(|b| format!("{b:02x}")).collect() }
/// Huella de los archivos de los overlays: cambia cuando una versión nueva trae otros.
pub fn overlay_version() -> &'static str {
    static V: Lazy<String> = Lazy::new(|| {
        let mut l: Vec<String> = Panel::iter().map(|p| p.into_owned()).filter(|p| p.starts_with("public/overlay/") || p.ends_with("/icons/map.js") || p.ends_with("/icons/use.js")).collect();
        l.sort();
        let mut h = Sha256::new();
        for p in l { if let Some(f) = Panel::get(&p) { h.update(p.as_bytes()); h.update(f.metadata.sha256_hash()); } }
        short_hash(&h.finalize())
    });
    &V
}
/// Los overlays se guardan en el navegador de OBS o LIVE Studio: así abren aunque LiveTok todavía esté cerrado y se conectan
/// solos cuando arranca. Al conectar comprueban la versión y el diseño, y se recargan si han cambiado.
const KEEP: &str = "private, max-age=31536000";

/// Sirve el panel y los overlays.
pub fn serve_public(path: &str, query: &str, headers: &HeaderMap) -> Response {
    let p = path.trim_start_matches('/');
    let p = percent(p);
    if p.split('/').any(|s| s == "..") { return StatusCode::NOT_FOUND.into_response(); }
    let key = if p.is_empty() || p.ends_with('/') { format!("public/{p}index.html") } else { format!("public/{p}") };
    let file = Panel::get(&key).or_else(|| Panel::get(&format!("{key}/index.html")));
    let Some(f) = file else { return (StatusCode::NOT_FOUND, [(header::CONTENT_TYPE, "text/html; charset=utf-8")], "<!DOCTYPE html><meta charset=\"utf-8\"><pre>Cannot GET /".to_string() + path.trim_start_matches('/') + "</pre>").into_response() };
    let has = |k: &str| query.split('&').any(|p| p == k || p.split_once('=').map_or(false, |x| x.0 == k));
    let overlay = key.strip_prefix("public/overlay/").filter(|n| n.ends_with(".html"));
    let (data, hash) = match overlay {
        Some(name) => { let t = crate::overlays::page(&String::from_utf8_lossy(&f.data), name, query).into_bytes(); let h = short_hash(&Sha256::digest(&t)); (t, h) }
        None => (f.data.into_owned(), short_hash(&f.metadata.sha256_hash())),
    };
    let keep = !cfg!(debug_assertions) && if overlay.is_some() { !has("preview") } else { query == format!("v={}", overlay_version()) };
    let etag = format!("\"{hash}\"");
    if headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) { return StatusCode::NOT_MODIFIED.into_response(); }
    let mime = mime_guess::from_path(&key).first_or_octet_stream();
    let ct = if mime.type_() == "text" || mime.essence_str() == "application/javascript" { format!("{}; charset=utf-8", mime.essence_str()) } else { mime.essence_str().to_string() };
    ([(header::CONTENT_TYPE, ct), (header::ETAG, etag), (header::CACHE_CONTROL, if keep { KEEP } else { "no-cache" }.to_string())], data).into_response()
}
fn percent(s: &str) -> String { urlencoding::decode(s).map(|c| c.into_owned()).unwrap_or_else(|_| s.to_string()) }
