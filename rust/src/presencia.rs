//! LIVES (quién transmite ahora con LiveTok) y estado de uso para el creador de la app.
//!
//! Nada sale de este PC hasta que el usuario elige: son dos permisos separados, los dos se pueden quitar cuando se
//! quiera, y al quitarlos se borra lo que hubiera en el servidor (ver supabase/lives.sql).
use crate::cloud;
use crate::state::ST;
use crate::util::*;
use serde_json::{json, Value};
use std::time::Duration;

/// Marca en disco de que hay datos en el servidor: así se borran aunque el permiso se quite sin internet o se cierre la app.
fn marca() -> std::path::PathBuf { crate::store::data_dir().join("presencia.enviada") }

/// Identificador al azar de esta instalación: no contiene nada del PC ni de la persona.
fn install_id() -> String {
    let f = crate::store::data_dir().join("instalacion.id");
    let old = std::fs::read_to_string(&f).unwrap_or_default().trim().to_string();
    if old.len() == 36 { return old; }
    let id = crate::platforms::uuid4();
    let _ = std::fs::write(&f, &id);
    id
}
fn consent(cfg: &Value) -> (bool, bool) { let p = &cfg["settings"]["privacidad"]; (p["lives"] == json!(true), p["uso"] == json!(true)) }

/// Qué se está jugando: el mapa de Roblox si está conectado, Minecraft si está encendido, o el juego del preset activo.
async fn playing() -> String {
    if crate::server::mc_running() || crate::bedrock::connected() { return "Minecraft".into(); }
    let (game, rbx) = { let st = ST.lock(); let g = crate::roblox::selected(&st.cfg); let uses = arr(crate::store::active_rules(&st.cfg)).iter().any(|r| arr(&r["actions"]).iter().any(|a| a["type"] == "roblox")); (g, uses) };
    if rbx { format!("Roblox: {game}") } else { String::new() }
}

async fn beat() -> anyhow::Result<()> {
    let (lives, uso) = consent(&ST.lock().cfg);
    if !lives && !uso {
        // Si antes había permiso, se borra lo guardado.
        if marca().exists() { cloud::rpc_open("lt_olvidar", json!({ "p_id": install_id() })).await?; let _ = std::fs::remove_file(marca()); }
        return Ok(());
    }
    let ch = crate::vivo::channels();
    let game = playing().await;
    let (name, preset) = {
        let st = ST.lock(); let s = &st.cfg["settings"];
        let act = js(&st.cfg["activeProfile"]);
        let p = arr(&st.cfg["profiles"]).iter().find(|p| js(&p["id"]) == act).map(|p| js(&p["name"])).unwrap_or_default();
        let n = [&s["username"], &s["kick"]["channel"], &s["twitch"]["channel"]].iter().map(|x| so(x, "")).find(|x| !x.is_empty()).unwrap_or_default();
        (cut(n.trim_start_matches('@'), 40), cut(&p, 60))
    };
    let u = if uso { json!({ "nombre": name, "version": crate::server::app_version(), "preset": preset, "juego": game, "redes": ch.iter().map(|c| c["p"].clone()).collect::<Vec<_>>() }) } else { Value::Null };
    let v = if lives && !ch.is_empty() && cloud::logged_in_or_test() { json!({ "nombre": name, "juego": game, "redes": ch }) } else { Value::Null };
    let _ = std::fs::write(marca(), "");
    cloud::rpc_open("lt_latido", json!({ "p_id": install_id(), "p_uso": u, "p_vivo": v })).await?;
    Ok(())
}

/// Al cambiar los permisos se manda (o se borra) en el momento.
pub fn changed() { tokio::spawn(async { let _ = beat().await; }); }

pub fn start() {
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_secs(15)).await;
        loop { let _ = beat().await; tokio::time::sleep(Duration::from_secs(60)).await; }
    });
}

pub async fn lives() -> anyhow::Result<Value> { cloud::rpc_open("lt_vivos", json!({})).await }
/// Panel del creador: el servidor solo lo entrega a su cuenta. A cualquier otra le responde { ok: false }.
pub async fn panel() -> anyhow::Result<Value> {
    if !cloud::bridge_ready() { return Ok(json!({ "ok": false })); }
    cloud::rpc("lt_panel", json!({})).await
}

// Avisos del creador para la línea de arriba. Se guardan 5 minutos para no preguntar de más; la pregunta no lleva ningún dato.
static AVISOS: once_cell::sync::Lazy<parking_lot::Mutex<Option<(std::time::Instant, Value)>>> = once_cell::sync::Lazy::new(|| parking_lot::Mutex::new(None));
pub async fn anuncios() -> anyhow::Result<Value> {
    let guardado = AVISOS.lock().clone();
    if let Some((t, v)) = guardado { if t.elapsed() < Duration::from_secs(300) { return Ok(v); } }
    let v = cloud::rpc_anon("lt_anuncios", json!({})).await?;
    *AVISOS.lock() = Some((std::time::Instant::now(), v.clone()));
    Ok(v)
}
async fn cambia(funcion: &str, datos: Value) -> anyhow::Result<Value> {
    if cloud::rpc(funcion, datos).await?["ok"] != json!(true) { anyhow::bail!("Solo la cuenta del creador puede cambiar los avisos"); }
    *AVISOS.lock() = None;
    anuncios().await
}
pub async fn anuncio_pon(b: &Value) -> anyhow::Result<Value> { cambia("lt_anuncio_poner", json!({ "p_texto": js(&b["texto"]).trim(), "p_enlace": js(&b["enlace"]).trim(), "p_dias": n0(&b["dias"]) as i64 })).await }
pub async fn anuncio_quita(id: i64) -> anyhow::Result<Value> { cambia("lt_anuncio_quitar", json!({ "p_id": id })).await }
