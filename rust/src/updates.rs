//! Actualizaciones automáticas (plugin oficial de Tauri).
//!
//! Seguridad: cada instalador nuevo va firmado con una clave privada que SOLO tiene el autor (nunca está en
//! GitHub ni en el código). La app lleva dentro la clave pública (tauri.conf.json → plugins.updater.pubkey) y
//! rechaza cualquier archivo cuya firma no coincida: aunque alguien tomara el control del repositorio o
//! cambiara la descarga, no podría colar un instalador modificado. Además solo se descarga por HTTPS y nunca
//! se instala una versión más antigua que la actual.
use crate::state::{broadcast, log};
use once_cell::sync::{Lazy, OnceCell};
use parking_lot::Mutex;
use serde_json::{json, Value};
use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

pub const RELEASES: &str = "https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest";
static APP: OnceCell<AppHandle> = OnceCell::new();
static PENDING: Lazy<Mutex<Option<Update>>> = Lazy::new(|| Mutex::new(None));
static INFO: Lazy<Mutex<Value>> = Lazy::new(|| Mutex::new(json!({ "state": "idle" })));

/// La versión portable no tiene desinstalador al lado: no se puede instalar sola, solo avisa y abre la descarga.
pub fn portable() -> bool {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| !d.join("uninstall.exe").exists())).unwrap_or(true)
}

pub fn status() -> Value {
    let mut v = INFO.lock().clone();
    v["current"] = json!(crate::server::app_version());
    v["portable"] = json!(portable());
    v["releases"] = json!(RELEASES);
    v
}
fn set(v: Value) { *INFO.lock() = v; broadcast(json!({ "kind": "update", "update": status() })); }

pub fn init(app: AppHandle) {
    let _ = APP.set(app);
    // Primera comprobación al poco de arrancar y luego cada 6 horas.
    tauri::async_runtime::spawn(async {
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        loop { let _ = check().await; tokio::time::sleep(std::time::Duration::from_secs(6 * 3600)).await; }
    });
}

pub async fn check() -> anyhow::Result<Value> {
    let app = APP.get().ok_or_else(|| anyhow::anyhow!("Actualizaciones no disponibles"))?;
    if matches!(INFO.lock()["state"].as_str(), Some("downloading") | Some("installing")) { return Ok(status()); }
    set(json!({ "state": "checking" }));
    let res = async { app.updater()?.check().await }.await;
    match res {
        Ok(Some(u)) => {
            let v = json!({ "state": "available", "version": u.version, "notes": u.body.clone().unwrap_or_default(), "date": u.date.map(|d| d.to_string()) });
            log(format!("⬆ Hay una actualización de LiveTok: {}", u.version));
            *PENDING.lock() = Some(u);
            set(v);
        }
        Ok(None) => set(json!({ "state": "latest", "checked": crate::util::now_ms() })),
        Err(e) => { eprintln!("updater: {e}"); set(json!({ "state": "error", "error": "No se pudo comprobar ahora (¿sin internet?). Se volverá a intentar más tarde." })); }
    }
    Ok(status())
}

/// Descarga, verifica la firma e instala. La app se cierra y el instalador la vuelve a abrir actualizada.
pub async fn install() -> anyhow::Result<()> {
    if portable() { anyhow::bail!("La versión portable no se actualiza sola: descarga la nueva desde la página de LiveTok."); }
    let u = PENDING.lock().clone().ok_or_else(|| anyhow::anyhow!("No hay ninguna actualización pendiente"))?;
    set(json!({ "state": "downloading", "version": u.version, "pct": 0 }));
    let ver = u.version.clone();
    let mut got: u64 = 0;
    let bytes = u.download(move |chunk, total| {
        got += chunk as u64;
        let pct = total.map(|t| (got as f64 / t.max(1) as f64 * 100.0).round()).unwrap_or(0.0);
        *INFO.lock() = json!({ "state": "downloading", "version": ver, "pct": pct });
        broadcast(json!({ "kind": "update", "update": status() }));
    }, || {}).await;
    // download() ya comprobó la firma: si no coincide con la clave pública, devuelve error y no se instala nada.
    let bytes = match bytes { Ok(b) => b, Err(e) => { set(json!({ "state": "error", "error": format!("Descarga rechazada: {e}") })); anyhow::bail!("{e}"); } };
    set(json!({ "state": "installing", "version": u.version }));
    log(format!("⬆ Instalando LiveTok {}…", u.version));
    crate::prepare_exit().await;
    if let Err(e) = u.install(bytes) { set(json!({ "state": "error", "error": format!("No se pudo instalar: {e}") })); anyhow::bail!("{e}"); }
    if let Some(app) = APP.get() { app.restart(); }
    Ok(())
}
