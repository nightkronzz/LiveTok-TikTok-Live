//! «Chat flotante»: una ventana con el chat y los regalos que se queda encima de todo, también de los juegos en ventana sin bordes.
//! No le quita el teclado al juego, no sale en las capturas (así no se ve en el live) y puede dejar pasar los clics.
//! También abre los chats oficiales de TikTok, Kick y Twitch encima de todo: ahí se modera con la propia cuenta. Se inicia sesión
//! una vez en la página de la plataforma y, si se quiere, el chat aparece solo cada vez que empieza el live.
use crate::state::{broadcast, ST};
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const V: &str = "flotante";
/// Las ventanas de los chats oficiales se llaman «oficial-tiktok», «oficial-kick» y «oficial-twitch».
const OFI: &str = "oficial-";
/// El control: el mismo panel del móvil, en una ventana del PC.
const CTL: &str = "control";
const MIN: (f64, f64) = (270.0, 220.0);
static FANTASMA: AtomicBool = AtomicBool::new(false);
static ARRASTRA: AtomicBool = AtomicBool::new(false);
static VIGILA: AtomicBool = AtomicBool::new(false);
static CAMBIO: Lazy<Mutex<HashMap<String, u64>>> = Lazy::new(Default::default);
/// Hay una sesión de TikTok iniciada en LiveTok / se está iniciando ahora.
static SESION: AtomicBool = AtomicBool::new(false);
static ENTRANDO: AtomicBool = AtomicBool::new(false);

fn app() -> Option<AppHandle> { crate::APP.get().cloned() }
fn ventana() -> Option<WebviewWindow> { app()?.get_webview_window(V) }
/// El chat flotante, el control y los chats oficiales que haya abiertos.
fn propias() -> Vec<WebviewWindow> { app().map(|a| a.webview_windows().into_iter().filter(|(l, _)| l == V || l == CTL || l.starts_with(OFI)).map(|(_, w)| w).collect()).unwrap_or_default() }
fn ajustes() -> Value { ST.lock().cfg["settings"]["flotante"].clone() }
fn guarda(cambia: impl FnOnce(&mut Value)) { let mut st = ST.lock(); cambia(ensure_obj(&mut st.cfg["settings"], V)); crate::store::save_now(&st); }

pub fn estado() -> Value {
    let w = ventana();
    json!({ "abierto": w.is_some(), "visible": w.map_or(false, |w| w.is_visible().unwrap_or(false)), "fantasma": FANTASMA.load(SeqCst), "ajustes": ajustes(), "oficiales": canales(), "sesion": SESION.load(SeqCst), "control": app().map_or(false, |a| a.get_webview_window(CTL).is_some()) })
}
fn avisa() { broadcast(spread(&json!({ "kind": "flotante" }), estado())); }

// ---------- abrir y cerrar ----------
/// Dónde va: donde estaba, si ese monitor sigue ahí; si no, a la derecha del principal.
fn sitio(app: &AppHandle, c: &Value, medida: (f64, f64)) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let mons = app.available_monitors().unwrap_or_default();
    let (x, y, w, h) = (n0(&c["x"]), n0(&c["y"]), n0(&c["w"]), n0(&c["h"]));
    if !c["x"].is_null() && w >= 100.0 && h >= 100.0 && cabe(&mons.iter().map(|m| (m.position().x as f64, m.position().y as f64, m.size().width as f64, m.size().height as f64)).collect::<Vec<_>>(), x, y, w) {
        return (PhysicalPosition::new(x as i32, y as i32), PhysicalSize::new(w as u32, h as u32));
    }
    let Some(m) = app.primary_monitor().ok().flatten().or_else(|| mons.into_iter().next()) else { return (PhysicalPosition::new(40, 40), PhysicalSize::new(380, 620)) };
    let (e, p, s) = (m.scale_factor(), m.position(), m.size());
    let (w, h) = (medida.0 * e, (medida.1 * e).min(s.height as f64 * 0.8));
    (PhysicalPosition::new(p.x + (s.width as f64 - w - 24.0 * e) as i32, p.y + ((s.height as f64 - h) / 2.0) as i32), PhysicalSize::new(w as u32, h as u32))
}
/// ¿Se vería la barra de arriba (para poder moverla) en alguno de los monitores?
fn cabe(mons: &[(f64, f64, f64, f64)], x: f64, y: f64, w: f64) -> bool {
    mons.iter().any(|(mx, my, mw, mh)| (x + w).min(mx + mw) - x.max(*mx) >= 90.0 && y >= my - 4.0 && y + 40.0 <= my + mh)
}

/// Los atajos de teclado solo se reservan cuando se usa por primera vez.
fn usado() { if ajustes()["usado"] != json!(true) { guarda(|c| c["usado"] = json!(true)); crate::hotkeys_changed(); } }

pub fn abre() {
    let Some(app) = app() else { return };
    usado();
    let c = ajustes();
    let _ = app.clone().run_on_main_thread(move || {
        if let Some(w) = app.get_webview_window(V) { let _ = w.show(); avisa(); return; }
        let url = format!("http://localhost:{}/flotante.html", crate::PORT).parse().unwrap();
        let (p, s) = sitio(&app, &c, (380.0, 620.0));
        let r = WebviewWindowBuilder::new(&app, V, WebviewUrl::External(url)).title("LiveTok · Chat flotante")
            .inner_size(380.0, 620.0).min_inner_size(MIN.0, MIN.1).resizable(true).maximizable(false).minimizable(false)
            .decorations(false).transparent(true).shadow(false).skip_taskbar(true).always_on_top(true)
            .focused(false).focusable(false).visible(false).content_protected(c["privado"] != json!(false))
            .on_navigation(|u| u.host_str() == Some("localhost") && u.port() == Some(crate::PORT))
            .build();
        let w = match r { Ok(w) => w, Err(e) => return crate::state::log(format!("✖ Chat flotante: {e}")) };
        FANTASMA.store(false, SeqCst);
        let _ = w.set_size(s); let _ = w.set_position(p); let _ = w.show();
        w.on_window_event(|e| match e {
            WindowEvent::Moved(_) | WindowEvent::Resized(_) => apunta(V.into()),
            WindowEvent::Destroyed => { FANTASMA.store(false, SeqCst); tauri::async_runtime::spawn(async { tokio::time::sleep(Duration::from_millis(120)).await; avisa(); }); }
            _ => {}
        });
        vigila();
        avisa();
    });
}
pub fn cierra() { if let Some(w) = ventana() { let _ = w.close(); } }
/// Desde el menú junto al reloj: abre o cierra.
pub fn alterna() { if ventana().is_some() { cierra() } else { abre() } }
/// Abre el control (temporizador, juegos, acciones y live) o lo trae delante. A diferencia del chat, coge el teclado: tiene un buscador.
fn control() {
    let Some(app) = app() else { return };
    let c = ajustes(); let donde = c["sitios"][CTL].clone();
    let _ = app.clone().run_on_main_thread(move || {
        if let Some(w) = app.get_webview_window(CTL) { let _ = w.unminimize(); let _ = w.show(); let _ = w.set_focus(); return; }
        let (sit, tam) = al_lado(&donde, sitio(&app, &donde, (400.0, 720.0)));
        let e = app.primary_monitor().ok().flatten().map_or(1.0, |m| m.scale_factor());
        let url = format!("http://localhost:{}/movil.html", crate::PORT).parse().unwrap();
        let r = WebviewWindowBuilder::new(&app, CTL, WebviewUrl::External(url)).title("LiveTok · Control")
            .inner_size(tam.width as f64 / e, tam.height as f64 / e).position(sit.x as f64 / e, sit.y as f64 / e).min_inner_size(300.0, 360.0)
            .always_on_top(true).content_protected(c["privado"] != json!(false))
            .on_navigation(|u| u.host_str() == Some("localhost") && u.port() == Some(crate::PORT)).build();
        let w = match r { Ok(w) => w, Err(e) => return crate::state::log(format!("✖ Control: {e}")) };
        let _ = w.set_size(tam); let _ = w.set_position(sit);
        w.on_window_event(|e| match e {
            WindowEvent::Moved(_) | WindowEvent::Resized(_) => apunta(CTL.into()),
            WindowEvent::Destroyed => { tauri::async_runtime::spawn(async { tokio::time::sleep(Duration::from_millis(120)).await; avisa(); }); }
            _ => {}
        });
        let _ = w.set_focus(); vigila(); avisa();
    });
}
fn control_cierra() -> bool { app().and_then(|a| a.get_webview_window(CTL)).map(|w| w.close()).is_some() }
pub fn control_alterna() { if !control_cierra() { control() } }
/// La primera vez, al lado del chat flotante para que no se tapen.
fn al_lado(donde: &Value, (sit, tam): (PhysicalPosition<i32>, PhysicalSize<u32>)) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let Some((fp, fs)) = ventana().filter(|_| donde["x"].is_null()).and_then(|f| Some((f.outer_position().ok()?, f.outer_size().ok()?))) else { return (sit, tam) };
    let (izq, der) = (fp.x - tam.width as i32 - 24, fp.x + fs.width as i32 + 8);
    (PhysicalPosition::new(if izq >= 0 { izq } else { der }, fp.y), tam)
}
/// Atajos de teclado: enseñar/esconder (sin cerrarlo, para que vuelva al instante) y dejar pasar los clics.
pub fn atajo(que: &str) {
    match que {
        "ver" => {
            let todas = propias(); if todas.is_empty() { return abre(); }
            let ocultar = todas.iter().any(|w| w.is_visible().unwrap_or(false));
            for w in todas { let _ = if ocultar { w.hide() } else { w.show() }; }
            avisa();
        }
        "fantasma" => fantasma(!FANTASMA.load(SeqCst)),
        _ => {}
    }
}
/// Con el modo fantasma los clics llegan al juego que hay debajo.
fn fantasma(on: bool) {
    let Some(w) = ventana() else { return };
    if w.set_ignore_cursor_events(on).is_ok() { FANTASMA.store(on, SeqCst); if on { let _ = w.show(); } avisa(); }
}
/// Al empezar un live (no al volver de un corte): lo que se haya pedido que se abra solo.
pub fn al_conectar(p: &str) {
    let c = ajustes();
    if c["auto"] == json!(true) && ventana().is_none() { abre(); }
    if c["oficial"][p] == json!(true) { if let Err(e) = oficial(p, false, true) { crate::state::log(format!("✖ Chat oficial: {e}")); } }
}

/// Guarda dónde quedó, medio segundo después del último cambio.
fn apunta(v: String) {
    let n = { let mut c = CAMBIO.lock(); let x = c.entry(v.clone()).or_insert(0); *x += 1; *x };
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(500)).await;
        if CAMBIO.lock().get(&v) != Some(&n) { return; }
        let Some(w) = app().and_then(|a| a.get_webview_window(&v)) else { return };
        // Minimizada o a pantalla completa no cuenta: se vuelve a abrir como estaba antes.
        if w.is_minimized().unwrap_or(false) || w.is_maximized().unwrap_or(false) { return; }
        if let (Ok(p), Ok(s)) = (w.outer_position(), w.inner_size()) {
            guarda(|c| { let c = match v.strip_prefix(OFI).or((v == CTL).then_some(CTL)) { Some(k) => ensure_obj(ensure_obj(c, "sitios"), k), None => c }; c["x"] = json!(p.x); c["y"] = json!(p.y); c["w"] = json!(s.width); c["h"] = json!(s.height); });
        }
    });
}

fn vigila() { if !VIGILA.swap(true, SeqCst) { tauri::async_runtime::spawn(encima()); } }
/// Algunos juegos se ponen por delante al abrirse o al volver a ellos: si otro programa tapa una de estas ventanas, se recoloca encima.
async fn encima() {
    loop {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let todas = propias();
        if todas.is_empty() { VIGILA.store(false, SeqCst); return; }
        #[cfg(windows)]
        for w in todas {
            if !w.is_visible().unwrap_or(false) || w.is_minimized().unwrap_or(false) { continue; }
            let Ok(h) = w.hwnd() else { continue };
            use windows_sys::Win32::UI::WindowsAndMessaging::*;
            unsafe { if tapada(h.0 as _) { SetWindowPos(h.0 as _, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER); } }
        }
    }
}
/// ¿Dejó de ser «siempre encima» o hay una ventana de otro programa por delante?
#[cfg(windows)]
unsafe fn tapada(h: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::{Foundation::RECT, UI::WindowsAndMessaging::*};
    if GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST == 0 { return true; }
    let marco = |h| { let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 }; GetWindowRect(h, &mut r); r };
    let (r, mut a) = (marco(h), GetWindow(h, GW_HWNDPREV));
    for _ in 0..200 {
        if a.is_null() { return false; }
        let mut pid = 0u32; GetWindowThreadProcessId(a, &mut pid);
        if pid != std::process::id() && IsWindowVisible(a) != 0 { let q = marco(a); if q.left < r.right && q.right > r.left && q.top < r.bottom && q.bottom > r.top { return true; } }
        a = GetWindow(a, GW_HWNDPREV);
    }
    false
}

// ---------- mover y cambiar de tamaño ----------
/// La ventana no coge el foco (para no sacar a nadie del juego), así que Windows no la arrastra bien: se sigue el ratón a mano.
fn arrastra(medir: bool) {
    let Some(w) = ventana() else { return };
    if ARRASTRA.swap(true, SeqCst) { return; }
    std::thread::spawn(move || {
        if let (Ok(p), Ok(s), Ok(e)) = (w.outer_position(), w.inner_size(), w.scale_factor()) {
            let ini = raton(); let mut ult = ini; let t = std::time::Instant::now();
            while t.elapsed() < Duration::from_secs(60) {
                let r = raton();
                if !pulsado() { break; }
                if r != ult {
                    ult = r; let (dx, dy) = (r.0 - ini.0, r.1 - ini.1);
                    let _ = if medir { w.set_size(PhysicalSize::new((s.width as i32 + dx).max((MIN.0 * e) as i32) as u32, (s.height as i32 + dy).max((MIN.1 * e) as i32) as u32)) } else { w.set_position(PhysicalPosition::new(p.x + dx, p.y + dy)) };
                }
                std::thread::sleep(Duration::from_millis(8));
            }
        }
        ARRASTRA.store(false, SeqCst);
    });
}
/// En las pruebas se mueve un ratón de mentira, para no tocar el de verdad: { x, y } o nada si está soltado.
#[cfg(feature = "prueba")]
static FALSO: Mutex<Option<Option<(i32, i32)>>> = Mutex::new(None);
#[cfg(windows)]
fn raton() -> (i32, i32) { #[cfg(feature = "prueba")] if let Some(p) = *FALSO.lock() { return p.unwrap_or((0, 0)); } let mut p = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 }; unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p); } (p.x, p.y) }
/// Los dos botones, por si el ratón está configurado para zurdos.
#[cfg(windows)]
fn pulsado() -> bool { #[cfg(feature = "prueba")] if let Some(p) = *FALSO.lock() { return p.is_some(); } use windows_sys::Win32::UI::Input::KeyboardAndMouse::*; unsafe { GetAsyncKeyState(VK_LBUTTON as i32) < 0 || GetAsyncKeyState(VK_RBUTTON as i32) < 0 } }
#[cfg(not(windows))]
fn raton() -> (i32, i32) { (0, 0) }
#[cfg(not(windows))]
fn pulsado() -> bool { false }

// ---------- chat oficial de cada plataforma ----------
/// Plataformas conectadas o configuradas: { plataforma: canal }.
fn canales() -> Value {
    let (tt, kk, tw) = { let st = ST.lock(); let s = &st.cfg["settings"]; (so(&s["username"], ""), so(&s["kick"]["channel"], ""), so(&s["twitch"]["channel"], "")) };
    let corto = |s: String| s.trim().trim_end_matches('/').rsplit('/').next().unwrap_or("").trim_start_matches('@').to_lowercase();
    let mut m = serde_json::Map::new();
    for (p, c) in [("tiktok", corto(tt)), ("kick", corto(kk)), ("twitch", corto(tw))] { if !c.is_empty() { m.insert(p.into(), json!(c)); } }
    Value::Object(m)
}
fn url_oficial(p: &str, canal: &str) -> Option<String> {
    let c = urlencoding::encode(canal);
    Some(match p {
        "tiktok" => "https://livecenter.tiktok.com/common_live_chat?lang=es".into(),
        "kick" if !canal.is_empty() => format!("https://kick.com/popout/{c}/chat"),
        "twitch" if !canal.is_empty() => format!("https://www.twitch.tv/popout/{c}/chat"),
        _ => return None,
    })
}
/// `solo`: se abre porque empezó el live; no le quita el teclado al juego.
fn oficial(p: &str, navegador: bool, solo: bool) -> anyhow::Result<()> {
    let Some(url) = url_oficial(p, &so(&canales()[p], "")) else { anyhow::bail!("Conecta antes tu canal en Inicio") };
    if navegador { tauri_plugin_opener::open_url(&url, None::<&str>)?; return Ok(()); }
    let Some(app) = app() else { return Ok(()) };
    usado();
    let (v, nombre) = (format!("{OFI}{p}"), match p { "tiktok" => "TikTok", "kick" => "Kick", _ => "Twitch" });
    let c = ajustes(); let donde = c["sitios"][p].clone();
    let _ = app.clone().run_on_main_thread(move || {
        if let Some(w) = app.get_webview_window(&v) { let _ = w.unminimize(); let _ = w.show(); if !solo { let _ = w.set_focus(); } return; }
        let (sit, tam) = al_lado(&donde, sitio(&app, &donde, (420.0, 620.0)));
        let e = app.primary_monitor().ok().flatten().map_or(1.0, |m| m.scale_factor());
        // Es la página de la plataforma tal cual: no tiene ningún permiso sobre LiveTok (ver capabilities) y LiveTok no lee lo que se escribe en ella.
        let r = WebviewWindowBuilder::new(&app, &v, WebviewUrl::External(url.parse().unwrap())).title(format!("Chat oficial de {nombre}"))
            .inner_size(tam.width as f64 / e, tam.height as f64 / e).position(sit.x as f64 / e, sit.y as f64 / e).min_inner_size(320.0, 320.0)
            .always_on_top(true).focused(!solo).content_protected(c["privado"] != json!(false))
            .on_navigation(|u| ["https", "about", "blob", "data"].contains(&u.scheme()))
            .on_page_load(|w, x| if w.label() == "oficial-tiktok" && matches!(x.event(), tauri::webview::PageLoadEvent::Finished) {
                if x.url().path().starts_with("/login") { ENTRANDO.store(true, SeqCst); mira_sesion(false); }
                else if x.url().host_str() == Some("livecenter.tiktok.com") { mira_sesion(ENTRANDO.swap(false, SeqCst)); }
            }).build();
        let w = match r { Ok(w) => w, Err(e) => return crate::state::log(format!("✖ Chat oficial de {nombre}: {e}")) };
        let _ = w.set_size(tam); let _ = w.set_position(sit);
        w.on_window_event(move |e| if matches!(e, WindowEvent::Moved(_) | WindowEvent::Resized(_)) { apunta(v.clone()) });
        if !solo { let _ = w.set_focus(); }
        vigila();
    });
    Ok(())
}

// ---------- sesión de TikTok ----------
/// Mira si hay una sesión iniciada en la página de TikTok. Solo si existe: LiveTok no usa, guarda ni envía la clave de esa sesión.
/// `nueva`: se acaba de iniciar, así que desde ahora el chat aparece solo al empezar el live.
pub fn mira_sesion(nueva: bool) {
    // En un hilo aparte: Windows se queda esperando para siempre si se piden desde el de la ventana.
    std::thread::spawn(move || {
        let Some(w) = app().and_then(|a| a.get_webview_window("main")) else { return };
        let Ok(c) = w.cookies_for_url("https://www.tiktok.com/".parse().unwrap()) else { return };
        let si = c.iter().any(|c| c.name() == "sessionid" && !c.value().is_empty());
        let antes = SESION.swap(si, SeqCst);
        if si && nueva { guarda(|c| { c["auto"] = json!(true); ensure_obj(c, "oficial")["tiktok"] = json!(true); }); crate::state::log("Sesión de TikTok iniciada: el chat aparecerá solo al empezar tu live"); broadcast(json!({ "kind": "sesionTiktok" })); }
        if si != antes || nueva { avisa(); }
    });
}
/// Cierra la sesión de TikTok que se inició en LiveTok (no la del navegador ni la del móvil).
fn cierra_sesion() {
    std::thread::spawn(|| {
        let Some(app) = app() else { return };
        if let Some(w) = app.get_webview_window("oficial-tiktok") { let _ = w.close(); }
        let Some(w) = app.get_webview_window("main") else { return };
        for c in w.cookies().unwrap_or_default() { 
            let Some(d) = c.domain().filter(|d| de_tiktok(d)).map(String::from) else { continue };
            // Las que valen para todo tiktok.com llevan un punto delante, que se pierde al leerlas: se borra con él y sin él.
            for d in [d.clone(), format!("..{d}")] { let mut c = c.clone(); c.set_domain(d); let _ = w.delete_cookie(c); }
        }
        guarda(|c| ensure_obj(c, "oficial")["tiktok"] = json!(false));
        std::thread::sleep(Duration::from_millis(300)); mira_sesion(false); avisa();
    });
}
fn de_tiktok(d: &str) -> bool { let d = d.trim_start_matches('.'); d == "tiktok.com" || d.ends_with(".tiktok.com") }

// ---------- órdenes desde el panel y desde la propia ventana ----------
pub fn op(b: &Value) -> anyhow::Result<Value> {
    match js(&b["op"]).as_str() {
        "abrir" => abre(), "cerrar" => cierra(), "mover" => arrastra(false), "medir" => arrastra(true),
        "fantasma" => fantasma(truthy(&b["on"])),
        "control" => if truthy(&b["cierra"]) { control_cierra(); } else { control() },
        "oficial" => oficial(&js(&b["p"]), truthy(&b["navegador"]), false)?,
        "salir" => cierra_sesion(),
        #[cfg(feature = "prueba")]
        "raton" => *FALSO.lock() = if b["x"].is_number() { Some(Some((n0(&b["x"]) as i32, n0(&b["y"]) as i32))) } else if truthy(&b["fin"]) { None } else { Some(None) },
        #[cfg(feature = "prueba")]
        "empieza" => al_conectar(&js(&b["p"])),
        #[cfg(feature = "prueba")]
        "atajo" => atajo(&js(&b["que"])),
        "ajustes" => {
            let n = b["ajustes"].clone();
            guarda(|c| ajusta(c, &n));
            if n["privado"].is_boolean() { for w in propias() { let _ = w.set_content_protected(n["privado"] == json!(true)); } }
            if !n["keyVer"].is_null() || !n["keyFantasma"].is_null() { crate::hotkeys_changed(); }
            avisa();
        }
        _ => anyhow::bail!("Acción no válida"),
    }
    Ok(estado())
}
fn ajusta(c: &mut Value, n: &Value) {
    for (k, lo, hi) in [("fondo", 0.0, 100.0), ("letra", 11.0, 26.0)] { let x = num(&n[k]); if !n[k].is_null() && x.is_finite() { c[k] = jn(x.clamp(lo, hi).round()); } }
    for k in ["privado", "auto"] { if n[k].is_boolean() { c[k] = n[k].clone(); } }
    for k in ["keyVer", "keyFantasma"] { if n[k].is_string() { c[k] = json!(cut(&js(&n[k]), 40)); } }
    for k in ["tiktok", "kick", "twitch"] { if n["oficial"][k].is_boolean() { ensure_obj(c, "oficial")[k] = n["oficial"][k].clone(); } }
    for k in ["follows", "likes", "shares", "regalos", "entra"] { if n["ver"][k].is_boolean() { ensure_obj(c, "ver")[k] = n["ver"][k].clone(); } }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn vuelve_a_un_sitio_que_se_ve() {
        let dos = [(0.0, 0.0, 1920.0, 1080.0), (1920.0, 0.0, 1280.0, 720.0)];
        assert!(cabe(&dos, 1500.0, 200.0, 380.0)); assert!(cabe(&dos, 2800.0, 10.0, 380.0));
        // Monitor que ya no está, barra por encima del borde o por debajo del todo.
        assert!(!cabe(&dos[..1], 2000.0, 100.0, 380.0)); assert!(!cabe(&dos, 100.0, -200.0, 380.0)); assert!(!cabe(&dos[..1], 100.0, 1075.0, 380.0));
        assert!(!cabe(&[], 0.0, 0.0, 380.0));
    }
    #[test]
    fn solo_acepta_ajustes_conocidos() {
        let mut c = json!({ "fondo": 80, "letra": 15, "privado": true, "ver": { "likes": false } });
        ajusta(&mut c, &json!({ "fondo": 500, "letra": "abc", "privado": "no", "x": 9999, "ver": { "likes": true, "otro": true }, "oficial": { "tiktok": true, "otra": true } }));
        assert_eq!(c, json!({ "fondo": 100, "letra": 15, "privado": true, "ver": { "likes": true }, "oficial": { "tiktok": true } }));
    }
    #[test]
    fn solo_borra_la_sesion_de_tiktok() { assert!(de_tiktok(".tiktok.com") && de_tiktok("www.tiktok.com")); assert!(!de_tiktok("localhost") && !de_tiktok("notiktok.com") && !de_tiktok("twitch.tv")); }
    #[test]
    fn enlaces_oficiales() {
        assert_eq!(url_oficial("kick", "ana").unwrap(), "https://kick.com/popout/ana/chat"); assert_eq!(url_oficial("twitch", "a/b?c").unwrap(), "https://www.twitch.tv/popout/a%2Fb%3Fc/chat");
        assert!(url_oficial("kick", "").is_none()); assert!(url_oficial("otra", "ana").is_none()); assert!(url_oficial("tiktok", "").is_some());
    }
}
