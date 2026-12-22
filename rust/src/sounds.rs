//! Buscador de sonidos de internet (MyInstants) para descargarlos a la carpeta de medios del usuario.
//! No se incluye ningún sonido de terceros en la app: se descargan solo cuando el usuario los elige
//! (o cuando aplica un preset que sugiere sonidos).
use crate::state::log;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::Path;

const SITE: &str = "https://www.myinstants.com";
const UA: &str = "LiveTok/1.0 (desktop app)";
const MAX_BYTES: usize = 6 * 1024 * 1024;
static CACHE: Lazy<Mutex<HashMap<String, (i64, Value)>>> = Lazy::new(|| Mutex::new(HashMap::new()));

fn decode(s: &str) -> String { s.replace("&amp;", "&").replace("&quot;", "\"").replace("&#x27;", "'").replace("&#39;", "'").replace("&lt;", "<").replace("&gt;", ">").trim().to_string() }

pub async fn list_sounds(kind: &str, page: u32) -> anyhow::Result<Value> {
    let path = match kind { "trending" => "/es/index/es/", "best" => "/es/best_of_all_time/es/", "recent" => "/es/recent/", _ => anyhow::bail!("Lista no válida") };
    fetch_list(&format!("{SITE}{path}{}", if page > 1 { format!("?page={page}") } else { String::new() }), &format!("list:{kind}|{page}")).await
}
/// Busca sonidos. Devuelve [{ name, url, color }]
pub async fn search_sounds(q: &str, page: u32) -> anyhow::Result<Value> {
    let q = cut(q.trim(), 80);
    if q.is_empty() { return Ok(json!([])); }
    fetch_list(&format!("{SITE}/es/search/?name={}{}", urlencoding::encode(&q), if page > 1 { format!("&page={page}") } else { String::new() }), &format!("{}|{page}", q.to_lowercase())).await
}

async fn fetch_list(url: &str, key: &str) -> anyhow::Result<Value> {
    if let Some((t, l)) = CACHE.lock().get(key) { if now_ms() - t < 600_000 { return Ok(l.clone()); } }
    let r = http().get(url).header("User-Agent", UA).timeout(std::time::Duration::from_secs(15)).send().await?;
    if !r.status().is_success() { anyhow::bail!("No se pudo cargar MyInstants (HTTP {})", r.status().as_u16()); }
    let html = r.text().await?;
    let mp3 = regex::Regex::new(r"play\('(/media/sounds/[^']+\.mp3)'").unwrap();
    let name = regex::Regex::new(r#"class="instant-link[^"]*">([^<]+)<"#).unwrap();
    let color = regex::Regex::new(r"background-color:\s*(#[0-9a-fA-F]{3,6})").unwrap();
    let mut list = vec![];
    for block in html.split("class=\"instant\"").skip(1) {
        if let (Some(m), Some(n)) = (mp3.captures(block), name.captures(block)) {
            list.push(json!({ "name": cut(&decode(&n[1]), 80), "url": format!("{SITE}{}", &m[1]), "color": color.captures(block).map(|c| c[1].to_string()).unwrap_or("#a855f7".into()) }));
        }
        if list.len() >= 40 { break; }
    }
    let list = Value::Array(list);
    CACHE.lock().insert(key.to_string(), (now_ms(), list.clone()));
    Ok(list)
}

fn slug(s: &str) -> String {
    let k = locale_key(s);
    let mut out = String::new(); let mut dash = false;
    for c in k.chars() { if c.is_ascii_alphanumeric() { out.push(c); dash = false; } else if !dash { out.push('-'); dash = true; } }
    let out = cut(out.trim_matches('-'), 50);
    if out.is_empty() { "sonido".into() } else { out }
}
pub fn safe_name(s: &str) -> String { s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' || c == ' ' { c } else { '_' }).collect() }
pub fn base_name(s: &str) -> String { Path::new(s).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default() }

/// Descarga un sonido (solo MP3 de MyInstants). Devuelve el nombre del archivo.
pub async fn download_sound(media: &Path, url: &str, name: &str, file_name: Option<&str>) -> anyhow::Result<String> {
    let u = url::Url::parse(url).map_err(|_| anyhow::anyhow!("Dirección no válida"))?;
    let ok_path = regex::Regex::new(r"(?i)^/media/sounds/[^/]+\.mp3$").unwrap().is_match(u.path());
    if u.scheme() != "https" || u.host_str() != Some("www.myinstants.com") || !ok_path { anyhow::bail!("Solo se pueden descargar sonidos de MyInstants"); }
    let r = http().get(u.clone()).header("User-Agent", UA).timeout(std::time::Duration::from_secs(20)).send().await?;
    if !r.status().is_success() { anyhow::bail!("No se pudo descargar (HTTP {})", r.status().as_u16()); }
    if r.content_length().unwrap_or(0) as usize > MAX_BYTES { anyhow::bail!("El sonido es demasiado grande"); }
    let buf = r.bytes().await?;
    if buf.len() > MAX_BYTES { anyhow::bail!("El sonido es demasiado grande"); }
    // Cabecera MP3 (ID3 o marco MPEG) para no guardar páginas de error.
    if !(buf.starts_with(b"ID3") || (buf.len() > 1 && buf[0] == 0xff && (buf[1] & 0xe0) == 0xe0)) { anyhow::bail!("El archivo descargado no es un MP3"); }
    std::fs::create_dir_all(media)?;
    let mut file = match file_name { Some(f) => safe_name(&base_name(f)), None => {
        let n = if name.is_empty() { Path::new(u.path()).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default() } else { name.to_string() };
        format!("{}.mp3", slug(&n))
    } };
    if !file.to_lowercase().ends_with(".mp3") { file.push_str(".mp3"); }
    if file_name.is_none() {
        let base = file[..file.len() - 4].to_string(); let mut n = 2;
        while media.join(&file).exists() { file = format!("{base}-{n}.mp3"); n += 1; }
    }
    std::fs::write(media.join(&file), &buf)?;
    Ok(file)
}

/// Sonidos que sugiere un preset: { "archivo.mp3": "búsqueda" }. Descarga los que falten (el primer resultado).
pub async fn ensure_preset_sounds(media: &Path, map: &Map<String, Value>) -> Value {
    let (mut added, mut skipped, mut failed) = (vec![], vec![], vec![]);
    for (file, query) in map {
        if media.join(base_name(file)).exists() { skipped.push(file.clone()); continue; }
        let r: anyhow::Result<String> = async {
            let list = search_sounds(&js(query), 1).await?;
            let first = arr(&list).first().cloned().ok_or_else(|| anyhow::anyhow!("sin resultados"))?;
            download_sound(media, &js(&first["url"]), &js(&first["name"]), Some(file)).await?;
            Ok(js(&first["name"]))
        }.await;
        match r {
            Ok(n) => { added.push(file.clone()); log(format!("🔊 Sonido descargado: {file} («{n}»)")); }
            Err(e) => { failed.push(file.clone()); log(format!("✖ Sonido {file}: {e}")); }
        }
    }
    json!({ "added": added, "skipped": skipped, "failed": failed })
}
