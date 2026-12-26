// LiveTok · © 2026 Nightkronz (TikTok @nightkronzz) · Licencia AGPL-3.0 con créditos obligatorios: ver CREDITOS.md
// App de escritorio (Tauri + Rust). El panel y los overlays son páginas HTML que sirve
// el servidor local (http://localhost:8787).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![recursion_limit = "512"]

mod access; mod agents; mod assets; mod bedrock; mod engine; mod eventapi; mod features; mod giftcatalog; mod gifts; mod mcenlace; mod mcmundo; mod mcserver;
mod nowplaying; mod obs; mod overlays; mod rcon; mod server; mod sounds; mod spotify; mod state; mod store; mod streamerbot; mod system;
mod tiktok; mod users; mod util; mod wsrpc; mod cloud; mod updates; mod extras; mod platforms; mod kick; mod twitch; mod tts; mod support; mod roblox; mod vivo; mod presencia; mod inicio; mod sesion; mod habla; mod canciones; mod youtube; mod moderar; mod flotante;
mod retos; mod publico; mod fidelidad; mod minijuegos; mod escena; mod historial; mod avisos; mod compartir; mod rutas; mod respuestas; mod kickbot; mod duelo;
mod copias; mod luces; mod momentos;

use once_cell::sync::OnceCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_notification::NotificationExt;

const PORT: u16 = if cfg!(feature = "prueba") { 8797 } else { 8787 }; // «prueba»: convive con el LiveTok abierto
static APP: OnceCell<AppHandle> = OnceCell::new();
static QUITTING: AtomicBool = AtomicBool::new(false);

/// Botones de ventana (minimizar, maximizar, cerrar) en el hueco que la barra de título ya reserva a la derecha,
/// arrastre desde la barra y enlaces externos en el navegador del sistema. «--wc» es lo que ocupan: lo usan las pantallas completas para no quedar debajo.
const CHROME_JS: &str = r#"
(function () {
  if (window.__ltChrome || !/^87[89]7$/.test(location.port)) return; window.__ltChrome = 1;
  var dentro = window.top !== window; // vista previa de un overlay: ahí no van los botones de la ventana
  var inv = function (c, a) { try { return window.__TAURI_INTERNALS__.invoke(c, a || {}); } catch (e) {} };
  var W = function (op) { return inv('plugin:window|' + op, { label: 'main' }); };
  var css = '.lt-wc{position:fixed;top:0;right:0;height:40px;display:flex;z-index:2147483000}' +
    '.lt-wc button{width:46px;height:40px;border:0;margin:0;padding:0;background:transparent;color:var(--text,#c4b5fd);opacity:.8;display:grid;place-items:center;outline:none}' +
    '.lt-wc button:hover{background:rgba(140,130,190,.22);opacity:1}.lt-wc button.x:hover{background:#e81123;color:#fff}.lt-wc svg{width:10px;height:10px}';
  var ico = {
    min: '<svg viewBox="0 0 10 10"><path d="M0 5h10" stroke="currentColor" stroke-width="1"/></svg>',
    max: '<svg viewBox="0 0 10 10"><rect x=".5" y=".5" width="9" height="9" fill="none" stroke="currentColor"/></svg>',
    x: '<svg viewBox="0 0 10 10"><path d="M0 0l10 10M10 0L0 10" stroke="currentColor" stroke-width="1.1"/></svg>'
  };
  function add() {
    if (document.querySelector('.lt-wc')) return;
    document.documentElement.style.setProperty('--wc', '138px');
    var s = document.createElement('style'); s.textContent = css; document.head.appendChild(s);
    var d = document.createElement('div'); d.className = 'lt-wc';
    d.innerHTML = '<button title="Minimizar">' + ico.min + '</button><button title="Maximizar">' + ico.max + '</button><button class="x" title="Cerrar">' + ico.x + '</button>';
    var b = d.querySelectorAll('button');
    b[0].onclick = function () { W('minimize'); }; b[1].onclick = function () { W('toggle_maximize'); }; b[2].onclick = function () { W('close'); };
    document.body.appendChild(d);
  }
  if (dentro) {} else if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', add); else add();
  document.addEventListener('mousedown', function (e) {
    if (dentro || e.button !== 0 || !e.target.closest) return;
    if (!e.target.closest('.titlebar,.oe-top') || e.target.closest('button,a,input,select,textarea,label,[contenteditable],.lt-wc')) return;
    if (e.detail === 2) W('toggle_maximize'); else W('start_dragging');
  });
  var ext = function (u) {
    var url = String(new URL(u, location.href));
    fetch('/api/open', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ url: url }) })
      .then(function (r) { if (!r.ok) throw 0; }).catch(function () { inv('open_external', { url: url }); });
  };
  window.open = function (u) { if (u) ext(u); return null; };
  document.addEventListener('click', function (e) {
    var a = e.target.closest && e.target.closest('a[href]'); if (!a || a.hasAttribute('download')) return;
    if (/^https?:/.test(a.href) && (a.target === '_blank' || a.origin !== location.origin)) { e.preventDefault(); ext(a.href); }
  }, true);
})();
"#;

#[tauri::command]
fn open_external(window: tauri::WebviewWindow, url: String) {
    if window.label() != "main" { return; }
    if url.starts_with("http://") || url.starts_with("https://") { let _ = tauri_plugin_opener::open_url(url, None::<&str>); }
}

fn show_main(app: &AppHandle) { if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.unminimize(); let _ = w.set_focus(); } }

/// Traduce un atajo guardado por el panel («Ctrl+Alt+F5», «numsub», «Plus»…) al de Tauri.
fn accelerator(acc: &str) -> String {
    acc.split('+').filter(|p| !p.trim().is_empty()).map(|p| {
        let p = p.trim();
        match p.to_lowercase().as_str() {
            "numsub" => "NumpadSubtract", "nummult" => "NumpadMultiply", "numdiv" => "NumpadDivide", "numdec" => "NumpadDecimal",
            "plus" => "Equal", "return" => "Enter", "esc" => "Escape", "cmdorctrl" | "commandorcontrol" | "control" => "Ctrl",
            "option" | "altgr" => "Alt", "super" | "meta" | "command" | "cmd" => "Super", _ => p,
        }.to_string()
    }).collect::<Vec<_>>().join("+")
}

/// Atajos de teclado globales (sonidos rápidos, temporizador, reglas y chat flotante), funcionan aunque la ventana no tenga el foco.
static TECLAS: parking_lot::Mutex<Option<Vec<(String, String)>>> = parking_lot::Mutex::new(None);
/// Al guardar: si cambió alguna tecla (también al pasar a otro perfil), se registran de nuevo.
pub fn teclas_mira(st: &state::State) {
    if APP.get().is_some() && TECLAS.lock().as_ref().is_some_and(|l| *l != st.hotkeys()) { tauri::async_runtime::spawn(async { hotkeys_changed(); }); }
}
pub fn hotkeys_changed() {
    let Some(app) = APP.get().cloned() else { return };
    // Windows las registra en el hilo de la ventana. Se hace todo allí, sin ningún cerrojo puesto mientras tanto: esperarlo desde otro hilo puede dejar la app parada.
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(list) = state::ST.try_lock_for(std::time::Duration::from_secs(1)).map(|s| s.hotkeys()) else {
            tauri::async_runtime::spawn(async { tokio::time::sleep(std::time::Duration::from_millis(500)).await; hotkeys_changed(); }); return;
        };
        { let mut antes = TECLAS.lock(); if antes.as_ref() == Some(&list) { return; } *antes = Some(list.clone()); }
        let gs = a.global_shortcut();
        let _ = gs.unregister_all();
        for (key, id) in list {
            let _ = gs.on_shortcut(accelerator(&key).as_str(), move |_, _, e| {
                if e.state() == ShortcutState::Pressed { let id = id.clone(); tauri::async_runtime::spawn(async move { state::ST.lock().hotkey(&id); }); }
            });
        }
    });
}

/// Ventana del captcha de castigo: siempre encima del juego hasta que el streamer lo resuelve.
pub fn captcha_window(open: bool) {
    let Some(app) = APP.get().cloned() else { return };
    let a2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = a2.get_webview_window("captcha") { if open { let _ = w.show(); let _ = w.set_focus(); let _ = w.eval("location.reload()"); } else { let _ = w.close(); } return; }
        if !open { return; }
        let url = format!("http://localhost:{PORT}/overlay/captcha.html?interactive=1").parse().unwrap();
        if let Ok(w) = WebviewWindowBuilder::new(&a2, "captcha", WebviewUrl::External(url)).title("LiveTok · Captcha")
            .inner_size(520.0, 640.0).always_on_top(true).center().resizable(false).skip_taskbar(false)
            .background_color(tauri::window::Color(11, 9, 18, 255)).build() { let _ = w.set_focus(); }
    });
}

/// Trae la ventana al frente (tras iniciar sesión en el navegador).
pub fn server_focus() { if let Some(app) = APP.get() { show_main(app); } }

/// Antes de instalar una actualización: guarda todo, para Minecraft y deja que la app se cierre.
pub async fn prepare_exit() {
    QUITTING.store(true, Ordering::SeqCst);
    server::shutdown().await;
}

fn quit(app: &AppHandle) {
    if QUITTING.swap(true, Ordering::SeqCst) { return; }
    if server::mc_running() { if let Some(w) = app.get_webview_window("main") { let _ = w.eval("window.LT_toast && LT_toast('Deteniendo el servidor de Minecraft…')"); } }
    let app = app.clone();
    tauri::async_runtime::spawn(async move { server::shutdown().await; app.exit(0); });
}

/// ¿Quién tiene el puerto? (pid, nombre)
fn port_owner(port: u16) -> Option<(u32, String)> {
    let script = format!("$c = Get-NetTCPConnection -LocalPort {port} -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1; if ($c) {{ $p = Get-Process -Id $c.OwningProcess -ErrorAction SilentlyContinue; \"$($c.OwningProcess)|$($p.ProcessName)\" }}");
    let o = util::powershell_sync().args(["-NoProfile", "-NonInteractive", "-Command", &script]).output().ok()?;
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    let (pid, name) = s.split_once('|')?;
    Some((pid.parse().ok()?, if name.is_empty() { "desconocido".into() } else { name.into() }))
}
async fn is_livetok(port: u16) -> bool {
    match util::http().get(format!("http://127.0.0.1:{port}/api/state")).timeout(std::time::Duration::from_secs(3)).send().await {
        Ok(r) if r.status().is_success() => r.json::<serde_json::Value>().await.map_or(false, |j| j.get("gifts").is_some()),
        _ => false,
    }
}

/// Arranca el servidor; si el puerto está ocupado por otra copia de LiveTok, ofrece cerrarla. Ok(false) = cancelado.
async fn boot(app: &AppHandle) -> Result<bool, String> {
    match server::start(PORT).await {
        Ok(()) => return Ok(true),
        Err(e) if e.kind() != std::io::ErrorKind::AddrInUse => return Err(e.to_string()),
        _ => {}
    }
    let owner = port_owner(PORT);
    if !is_livetok(PORT).await {
        return Err(format!("El puerto {PORT} lo está usando otro programa{}. Ciérralo y vuelve a abrir LiveTok.", owner.map(|(p, n)| format!(" ({n}, PID {p})")).unwrap_or_default()));
    }
    let yes = app.dialog().message("Puede estar escondida en la bandeja del sistema (junto al reloj) o ser una versión anterior. ¿Quieres cerrarla y abrir esta?")
        .title("Ya hay otra copia de LiveTok funcionando").kind(MessageDialogKind::Info)
        .buttons(MessageDialogButtons::OkCancelCustom("Cerrar la otra y abrir esta".into(), "Cancelar".into())).blocking_show();
    if !yes { return Ok(false); }
    let Some((pid, _)) = owner.filter(|(p, _)| *p != std::process::id()) else { return Err("No se pudo identificar la otra copia de LiveTok. Ciérrala desde la bandeja (clic derecho → Salir).".into()) };
    let mut c = std::process::Command::new("taskkill.exe");
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let _ = c.args(["/PID", &pid.to_string(), "/T", "/F"]).output();
    for _ in 0..20 {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        match server::start(PORT).await { Ok(()) => return Ok(true), Err(e) if e.kind() != std::io::ErrorKind::AddrInUse => return Err(e.to_string()), _ => {} }
    }
    Err("No se pudo cerrar la otra copia (puede estar abierta como administrador). Ciérrala desde la bandeja del sistema: clic derecho en el icono de LiveTok → Salir, y vuelve a abrir.".into())
}

/// Carpeta de datos: %APPDATA%\LiveTok\data (o la de LIVETOK_DATA).
/// El resto de archivos de la app va dentro del propio .exe (ver assets.rs).
fn data_path() -> PathBuf {
    std::env::var("LIVETOK_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())).join("LiveTok").join("data"))
}

fn main() {
    let mut b = tauri::Builder::default();
    if !cfg!(feature = "prueba") { b = b.plugin(tauri_plugin_single_instance::init(|app, _, _| show_main(app))); }
    b
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![open_external])
        .setup(|app| {
            let handle = app.handle().clone();
            let _ = APP.set(handle.clone());
            store::set_paths(data_path());
            twitch::load_auth(); kickbot::carga();
            let started = tauri::async_runtime::block_on(boot(&handle));
            match started {
                Ok(true) => {}
                Ok(false) => { QUITTING.store(true, Ordering::SeqCst); handle.exit(0); return Ok(()); }
                Err(e) => {
                    handle.dialog().message(e).title("LiveTok no pudo arrancar").kind(MessageDialogKind::Error).blocking_show();
                    QUITTING.store(true, Ordering::SeqCst); handle.exit(1); return Ok(());
                }
            }
            let url = format!("http://localhost:{PORT}/").parse().unwrap();
            #[allow(unused_mut)]
            let mut win = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("LiveTok").inner_size(1360.0, 860.0).min_inner_size(1024.0, 640.0)
                .decorations(false).shadow(true).visible(false).center()
                .background_color(tauri::window::Color(11, 9, 18, 255))
                .initialization_script(CHROME_JS)
                .on_navigation(|u| {
                    let local = u.host_str() == Some("localhost") && u.port() == Some(PORT);
                    if !local && (u.scheme() == "http" || u.scheme() == "https") { let _ = tauri_plugin_opener::open_url(u.as_str(), None::<&str>); }
                    local || u.scheme() == "about" || u.scheme() == "data" || u.scheme() == "blob"
                });
            #[cfg(feature = "prueba")]
            if let Ok(d) = std::env::var("LIVETOK_NAVEGADOR") { win = win.data_directory(d.into()).additional_browser_args("--remote-debugging-port=9333 --mute-audio"); }
            let win = win.build()?;
            if !inicio::escondido() { let _ = win.show(); }
            tauri::async_runtime::spawn(inicio::repasa());
            // Cerrar la ventana la manda a la bandeja para no cortar el live por accidente.
            let w2 = win.clone();
            let h2 = handle.clone();
            win.on_window_event(move |e| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                    if !QUITTING.load(Ordering::SeqCst) {
                        api.prevent_close(); let _ = w2.hide();
                        let _ = h2.notification().builder().title("LiveTok sigue activo").body("Sigue funcionando en la bandeja del sistema.").show();
                    }
                }
            });
            let open = MenuItem::with_id(app, "open", "Abrir LiveTok", true, None::<&str>)?;
            tauri::async_runtime::spawn(async { tokio::time::sleep(std::time::Duration::from_secs(4)).await; flotante::mira_sesion(false); });
            let chat = MenuItem::with_id(app, "flotante", "Chat flotante: abrir o cerrar", true, None::<&str>)?;
            let control = MenuItem::with_id(app, "control", "Control del live: abrir o cerrar", true, None::<&str>)?;
            let alerts = MenuItem::with_id(app, "alerts", "Abrir overlay de alertas en el navegador", true, None::<&str>)?;
            let exit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &chat, &control, &alerts, &PredefinedMenuItem::separator(app)?, &exit])?;
            TrayIconBuilder::with_id("tray").tooltip("LiveTok").icon(app.default_window_icon().cloned().unwrap()).menu(&menu).show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => show_main(app),
                    "flotante" => flotante::alterna(),
                    "control" => flotante::control_alterna(),
                    "alerts" => { let _ = tauri_plugin_opener::open_url(format!("http://localhost:{PORT}/overlay/alerts.html"), None::<&str>); }
                    "quit" => quit(app),
                    _ => {}
                })
                .on_tray_icon_event(|t, e| if let TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } = e { show_main(t.app_handle()) })
                .build(app)?;
            hotkeys_changed();
            updates::init(handle.clone());
            tauri::async_runtime::spawn(obs::al_abrir());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("LiveTok")
        .run(|app, e| match e {
            tauri::RunEvent::ExitRequested { api, code, .. } => {
                // Se queda en la bandeja; solo se sale con «Salir».
                if !QUITTING.load(Ordering::SeqCst) && code.is_none() { api.prevent_exit(); }
            }
            tauri::RunEvent::Exit => { let _ = app; store::flush(); }
            _ => {}
        });
}
