//! Música en YouTube sin Premium: una extensión del navegador (recursos/extension) abre una pestaña de YouTube y pone ahí,
//! de una en una, las canciones que pide el chat. Aquí se decide qué toca; la extensión busca, reproduce y avisa cuando acaba.
//! Se usa la página normal de YouTube, con sus anuncios.
use crate::state::{log, ST};
use crate::spotify::{self, peticiones};
use crate::util::*;
use axum::extract::ws::{Message, WebSocket};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc;

/// Sale de la clave pública del manifest: solo esa extensión puede conectarse desde el navegador.
pub const ORIGEN: &str = "chrome-extension://clcidiobjhncklhhmefhfabnlgccankg";

struct Yt { id: u64, tx: Option<mpsc::UnboundedSender<String>>, ida: i64, aviso: &'static str, desde: i64, sono: bool, parada: bool }
static Y: Lazy<Mutex<Yt>> = Lazy::new(|| Mutex::new(Yt { id: 0, tx: None, ida: 0, aviso: "", desde: 0, sono: false, parada: false }));

const CLIC: &str = "YouTube espera un clic: entra en la pestaña de la música y mira qué pide (o pulsa reproducir).";
const ANUNCIO: &str = "Está saliendo un anuncio de YouTube. Si se puede saltar, hazlo en su pestaña.";

pub fn conectada() -> bool { Y.lock().tx.is_some() }
/// Conectada ahora o hace menos de un minuto: al recargar el navegador no se pierden pedidos.
pub fn disponible() -> bool { let y = Y.lock(); y.tx.is_some() || now_ms() - y.ida < 60_000 }
pub fn aviso() -> &'static str { Y.lock().aviso }
fn manda(v: Value) { if let Some(tx) = &Y.lock().tx { let _ = tx.send(v.to_string()); } }
fn conf() -> Value { ST.lock().cfg["features"]["spotify"].clone() }

fn orden(x: &Value) -> Value {
    json!({ "kind": "pon", "key": x["id"], "q": x["q"], "video": x["video"], "title": if truthy(&x["cruda"]) { json!("") } else { x["title"].clone() }, "artist": if truthy(&x["cruda"]) { json!("") } else { x["artist"].clone() }, "secs": x["secs"], "max": nd(&conf()["maxMinutes"], 8.0) * 60.0 })
}
/// Si no suena nada, pone la siguiente de la cola.
pub fn avanza() {
    if !spotify::youtube() || !conectada() || Y.lock().parada { return; }
    let toca = peticiones(|r, cur| {
        if r.iter().any(|x| x["status"] == "sonando") { return None; }
        *cur = Value::Null;
        let x = r.iter_mut().find(|x| x["status"] == "cola")?;
        x["status"] = json!("sonando");
        *cur = json!({ "uri": x["uri"], "name": x["name"], "artist": x["artist"], "image": x["image"], "by": x["nick"], "source": "youtube", "playing": true });
        Some(x.clone())
    });
    if let Some(x) = toca {
        { let mut y = Y.lock(); y.desde = now_ms(); y.sono = false; y.aviso = ""; }
        manda(orden(&x));
    }
    spotify::push();
}
/// Cierra la que suena y pasa a la siguiente. key vacía = la que esté sonando.
fn acaba(key: &str, como: &str) {
    let hecha = peticiones(|r, cur| {
        let x = r.iter_mut().find(|x| x["status"] == "sonando" && (key.is_empty() || x["id"] == key))?;
        x["status"] = json!(como); *cur = Value::Null; Some(x.clone())
    });
    let Some(x) = hecha else { return };
    // Si no se pudo poner, se devuelven los puntos.
    if como == "fallida" && n0(&x["cost"]) > 0.0 { ST.lock().add_points(&json!({ "id": x["user"], "nick": x["nick"] }), n0(&x["cost"]), "canción devuelta", 0.0, 0.0, false); }
    { let mut y = Y.lock(); y.aviso = ""; }
    let queda = peticiones(|r, _| r.iter().any(|x| x["status"] == "cola"));
    if !queda || Y.lock().parada { manda(json!({ "kind": "para", "seguir": truthy(&conf()["seguir"]) })); }
    avanza();
    spotify::push();
}
pub fn salta() -> bool { let hay = peticiones(|r, _| r.iter().any(|x| x["status"] == "sonando")); acaba("", "saltada"); hay }
pub fn pausa(on: bool) {
    // «Seguir» también vuelve a abrir la música si se cerró su pestaña.
    if !on && Y.lock().parada { reanuda(); return; }
    peticiones(|_, cur| if cur.is_object() { cur["playing"] = json!(!on); });
    manda(json!({ "kind": "pausa", "on": on }));
    spotify::push();
}
pub fn reanuda() { Y.lock().parada = false; avanza(); }

fn recibe(v: &Value) {
    let key = js(&v["key"]);
    match js(&v["op"]).as_str() {
        "hola" => {
            let nueva = manifiesto()["version"].clone();
            if v["version"] != nueva && v["igual"] != json!(true) && carpeta().exists() { let _ = escribe(); manda(json!({ "kind": "recarga", "version": nueva })); return; }
            // Si el navegador se reinició a media canción, se vuelve a poner.
            let sonando = peticiones(|r, _| r.iter().find(|x| x["status"] == "sonando").cloned());
            match sonando { Some(x) if js(&x["id"]) != key => { { let mut y = Y.lock(); y.desde = now_ms(); y.sono = false; } manda(orden(&x)); } Some(_) => {} None => avanza() }
        }
        "suena" => {
            let texto = |k: &str| cut(&so(&v[k], ""), 120);
            let id: String = so(&v["video"], "").chars().filter(|c| c.is_ascii_alphanumeric() || "-_".contains(*c)).take(16).collect();
            { let mut y = Y.lock(); y.sono = true; y.aviso = ""; }
            let dicha = peticiones(|r, cur| {
                let x = r.iter_mut().find(|x| x["status"] == "sonando" && x["id"] == key)?;
                // Si se buscó tal cual, el nombre bueno es el del video.
                if truthy(&x["cruda"]) { x["name"] = json!(texto("title")); x["artist"] = json!(texto("channel")); }
                if !truthy(&x["image"]) { x["image"] = json!(format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg")); }
                for k in ["name", "artist", "image"] { cur[k] = x[k].clone(); }
                cur["playing"] = json!(true); Some(js(&x["name"]))
            });
            if let Some(n) = dicha { log(format!("🎵 Sonando en YouTube: {n}")); }
        }
        "fin" => return acaba(&key, "reproducida"),
        "falla" => { log(format!("🎵 No se pudo poner una canción en YouTube: {}", cut(&so(&v["motivo"], "no respondió"), 120))); return acaba(&key, "fallida"); }
        "clic" => Y.lock().aviso = CLIC,
        // Anuncio largo o pausa antes de empezar: no está colgada.
        "viva" => { let mut y = Y.lock(); y.desde = now_ms(); y.aviso = if v["anuncio"] == json!(true) { ANUNCIO } else { "" }; }
        "pausada" => peticiones(|r, cur| if cur.is_object() && r.iter().any(|x| x["status"] == "sonando" && x["id"] == key) { cur["playing"] = json!(v["on"] != json!(true)); }),
        // Quien cierra la pestaña quiere que pare: la siguiente se pone cuando alguien pida otra o al pulsar «Seguir».
        "cerrada" => { Y.lock().parada = true; acaba("", "saltada"); }
        _ => return,
    }
    spotify::push();
}
/// Cada 5 s: si una canción no llega a sonar, no se queda la cola atascada.
pub fn vigila() {
    let colgada = { let y = Y.lock(); y.tx.is_some() && !y.sono && y.aviso != CLIC && y.desde > 0 && now_ms() - y.desde > 90_000 };
    if colgada && spotify::youtube() && peticiones(|r, _| r.iter().any(|x| x["status"] == "sonando")) { log("🎵 YouTube no respondió: se pasa a la siguiente canción"); acaba("", "fallida"); }
}

pub async fn conexion(mut ws: WebSocket) {
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    // Con la extensión en dos navegadores manda el primero; el otro entra si ese se cierra.
    let id = { let mut y = Y.lock(); if y.tx.is_some() { 0 } else { y.id += 1; y.tx = Some(tx); y.id } };
    if id == 0 { let _ = ws.send(Message::text(r#"{"kind":"otra"}"#)).await; return; }
    spotify::push();
    let mut latido = tokio::time::interval(Duration::from_secs(12));
    loop {
        tokio::select! {
            _ = latido.tick() => if ws.send(Message::text(r#"{"kind":"latido"}"#)).await.is_err() { break },
            m = rx.recv() => match m { Some(m) => if ws.send(Message::text(m)).await.is_err() { break }, None => break },
            r = ws.recv() => match r {
                Some(Ok(Message::Text(t))) if t.len() < 4096 => if let Ok(v) = serde_json::from_str::<Value>(&t) { recibe(&v); },
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                _ => {}
            },
        }
    }
    { let mut y = Y.lock(); if y.id == id { y.tx = None; y.ida = now_ms(); } }
    spotify::push();
}

// ---------------------------------------------------------------- la extensión
const ARCHIVOS: [&str; 7] = ["manifest.json", "fondo.js", "elige.js", "yt.js", "popup.html", "popup.js", "icono.png"];
pub fn carpeta() -> PathBuf { crate::store::data_dir().join("Extension YouTube") }
fn manifiesto() -> Value { crate::assets::text("recursos/extension/manifest.json").and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null) }
/// Deja la extensión en su carpeta, con el puerto de este LiveTok.
pub fn escribe() -> anyhow::Result<PathBuf> {
    let d = carpeta(); std::fs::create_dir_all(&d)?;
    for a in ARCHIVOS {
        let Some(b) = crate::assets::get(&format!("recursos/extension/{a}")) else { anyhow::bail!("Falta un archivo de la extensión") };
        if a.ends_with(".js") { std::fs::write(d.join(a), String::from_utf8_lossy(&b).replace("__PUERTO__", &crate::server::port().to_string()))?; } else { std::fs::write(d.join(a), &b)?; }
    }
    Ok(d)
}
/// Al arrancar: si ya está instalada, se deja al día por si esta versión trae otra.
pub fn al_dia() {
    let d = carpeta(); if !d.exists() { return; }
    let v: Value = std::fs::read_to_string(d.join("manifest.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    if v["version"] != manifiesto()["version"] { let _ = escribe(); }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn el_origen_es_el_de_la_clave_del_manifest() {
        use base64::Engine; use sha2::{Digest, Sha256};
        let k = base64::engine::general_purpose::STANDARD.decode(js(&manifiesto()["key"])).unwrap();
        let id: String = Sha256::digest(k).iter().take(16).flat_map(|b| [b >> 4, b & 15]).map(|n| (b'a' + n) as char).collect();
        assert_eq!(ORIGEN, format!("chrome-extension://{id}"));
        for a in ARCHIVOS { assert!(crate::assets::get(&format!("recursos/extension/{a}")).is_some(), "{a}"); }
        assert!(js(&manifiesto()["description"]).contains("@nightkronzz"));
    }
}
