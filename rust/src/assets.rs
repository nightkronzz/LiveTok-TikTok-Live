//! Archivos de la app (panel, overlays, presets, catálogo de regalos, agente y mod de Minecraft) dentro de livetok.exe.
//! Con `cargo run` (sin optimizar) el panel y los overlays se leen del disco: basta con recargar la página para ver un cambio.
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use rust_embed::{EmbeddedFile, RustEmbed};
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

/// Sirve el panel y los overlays.
pub fn serve_public(path: &str, headers: &HeaderMap) -> Response {
    let p = path.trim_start_matches('/');
    let p = percent(p);
    if p.split('/').any(|s| s == "..") { return StatusCode::NOT_FOUND.into_response(); }
    let key = if p.is_empty() || p.ends_with('/') { format!("public/{p}index.html") } else { format!("public/{p}") };
    let file = Panel::get(&key).or_else(|| Panel::get(&format!("{key}/index.html")));
    let Some(f) = file else { return (StatusCode::NOT_FOUND, [(header::CONTENT_TYPE, "text/html; charset=utf-8")], "<!DOCTYPE html><meta charset=\"utf-8\"><pre>Cannot GET /".to_string() + path.trim_start_matches('/') + "</pre>").into_response() };
    let etag = format!("\"{}\"", f.metadata.sha256_hash().iter().take(12).map(|b| format!("{b:02x}")).collect::<String>());
    if headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) { return StatusCode::NOT_MODIFIED.into_response(); }
    let mime = mime_guess::from_path(&key).first_or_octet_stream();
    let ct = if mime.type_() == "text" || mime.essence_str() == "application/javascript" { format!("{}; charset=utf-8", mime.essence_str()) } else { mime.essence_str().to_string() };
    ([(header::CONTENT_TYPE, ct), (header::ETAG, etag), (header::CACHE_CONTROL, "no-cache".to_string())], f.data.into_owned()).into_response()
}
fn percent(s: &str) -> String { urlencoding::decode(s).map(|c| c.into_owned()).unwrap_or_else(|_| s.to_string()) }
