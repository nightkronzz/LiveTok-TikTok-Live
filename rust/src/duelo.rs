//! «Chicas contra chicos»: dos equipos se empujan la pantalla con el chat, los likes y los regalos.
//! Aquí se lleva la partida (por dónde va la línea, el marcador y la cuenta atrás); el dibujo es overlay/duelo.html,
//! que se abre en su propia ventana para capturarla o como enlace en OBS y LIVE Studio.
//!
//! Nadie pierde: al llegar al borde el equipo suma un punto y empieza una cuenta atrás de 10 s. Si alguien del otro equipo
//! manda un regalo o anima lo suficiente, lo salva (y sale su nombre). Si no, cuando queda un segundo su personaje gasta el
//! «último aliento» y le da la vuelta. Eso lo hace el juego y se ve como tal: nunca aparece como un regalo de nadie.
use crate::state::{broadcast, log, State, ST};
use crate::util::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use tauri::{LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const PAG: &str = "duelo.html";
const V: &str = "duelo";
const CUENTA: i64 = 10_000;
/// Con esto de ánimo (sin regalos) también se salva al equipo que está en el borde.
const SALVA: f64 = 0.16;
/// Cada cuenta atrás lleva un número: así una vieja no rescata a nadie en la siguiente.
static TURNO: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
pub struct Duelo {
    /// De -1 (todo del equipo 2) a 1 (todo del equipo 1).
    pos: f64,
    puntos: [i64; 2],
    /// (equipo que está ganando, cuándo acaba, turno, ánimo recibido por el otro)
    cuenta: Option<(usize, i64, u64, f64)>,
    gente: HashMap<String, usize>,
    combos: HashMap<String, f64>,
    /// Cuánto se está empujando sin regalos: con mucho chat cada mensaje pesa menos y la línea no se vuelve loca.
    ritmo: f64,
    t: i64,
}

/// Hacia dónde empuja cada equipo.
fn lado(eq: usize) -> f64 { if eq == 0 { 1.0 } else { -1.0 } }
/// 1 moneda mueve un poco; 10, bastante; 100, casi media pantalla.
fn fuerza(monedas: f64) -> f64 { (0.05 * monedas.max(0.0).powf(0.55)).min(0.9) }
/// ¿Es «g», «ggg» o «chicas» y poco más? («gg» no: es «buena partida»). Un mensaje normal que lleve una de esas palabras no cuenta.
fn dice(comentario: &str, palabras: &str) -> bool {
    let junta = |s: &str| { let mut o = String::new(); for c in s.chars() { if !o.ends_with(c) { o.push(c); } } o };
    let t = locale_key(&crate::habla::llano(comentario));
    let l: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).collect();
    if l.is_empty() || l.len() > 4 { return false; }
    palabras.split(',').map(|p| locale_key(p.trim())).filter(|p| !p.is_empty()).any(|p| l.iter().any(|x| *x == p || (p.chars().count() == 1 && x.chars().count() > 2 && junta(x) == p)))
}

impl State {
    /// `fin` = false: racha de regalos en marcha. Suman mientras se mandan y al terminar solo falta la diferencia.
    pub fn duelo_evento(&mut self, ev: &Value, fin: bool) {
        if self.pausa || !crate::overlays::is_open(PAG) { return; }
        self.duelo_cuenta(ev, fin);
    }
    fn duelo_cuenta(&mut self, ev: &Value, fin: bool) {
        let u = &ev["user"]; let id = js(&u["id"]).to_lowercase();
        if id.is_empty() { return; }
        let c = self.cfg["features"]["duelo"].clone();
        let suyo = self.duelo.gente.get(&id).copied();
        match js(&ev["type"]).as_str() {
            "gift" => {
                let g = &ev["gift"]; let k = format!("{id}|{}", js(&g["id"])); let n = nd(&g["count"], 1.0);
                let antes = self.duelo.combos.get(&k).copied().filter(|x| *x <= n).unwrap_or(0.0);
                let es = |t: &Value, que: &str| truthy(&t[que]) && self.gift_matches(&t[que], &t[format!("{que}Coins")], g);
                let eq = ["super", "gift"].iter().find_map(|q| (0..2).find(|i| es(&c["equipos"][*i], q)).map(|i| (i, *q == "super")));
                // Cualquier otro regalo ayuda a su equipo, si ya eligió uno.
                let Some((eq, sup)) = eq.or(suyo.map(|e| (e, false))) else { return };
                if fin { self.duelo.combos.remove(&k); } else { if self.duelo.combos.len() > 2000 { self.duelo.combos.clear(); } self.duelo.combos.insert(k, n); }
                let mas = n - antes; if mas <= 0.0 { return; }
                let monedas = nd(&g["coins"], 1.0).max(1.0) * mas;
                self.duelo_entra(&id, eq);
                self.duelo_empuja(eq, fuerza(monedas), json!({ "tipo": "regalo", "n": jn(n), "sup": sup || monedas >= 10.0, "img": so(&g["image"], ""), "user": u }));
            }
            "chat" => {
                let t = js(&ev["comment"]);
                let Some(eq) = (0..2).find(|i| dice(&t, &js(&c["equipos"][*i]["palabras"]))) else { return };
                self.duelo_entra(&id, eq);
                let f = self.duelo_suave(0.022);
                self.duelo_empuja(eq, f, json!({ "tipo": "chat", "n": 1, "user": u }));
            }
            "like" if c["likes"] != json!(false) => {
                let Some(eq) = suyo else { return };
                let n = nd(&ev["likes"], 1.0).clamp(1.0, 100.0);
                let f = self.duelo_suave(0.0012 * n);
                self.duelo_empuja(eq, f, json!({ "tipo": "like", "n": jn(n), "user": u }));
            }
            _ => {}
        }
    }
    fn duelo_entra(&mut self, id: &str, eq: usize) { if self.duelo.gente.len() > 20_000 { self.duelo.gente.clear(); } self.duelo.gente.insert(id.into(), eq); }
    /// Lo que no son regalos pesa menos cuanto más llega a la vez.
    fn duelo_suave(&mut self, f: f64) -> f64 {
        let d = &mut self.duelo; let t = now_ms();
        d.ritmo = d.ritmo * (-((t - d.t).max(0) as f64) / 4000.0).exp() + f; d.t = t;
        f / (1.0 + d.ritmo * 4.0)
    }
    fn duelo_empuja(&mut self, eq: usize, f: f64, mut x: Value) {
        let (d, s) = (&mut self.duelo, lado(eq)); let mut que = "apoyo";
        match &mut d.cuenta {
            // Ya están en el borde: se ve el golpe, pero no hay más sitio.
            Some((gana, ..)) if *gana == eq => {}
            Some((.., animo)) => {
                *animo += f;
                if x["tipo"] == "regalo" || *animo >= SALVA { que = "salvado"; d.cuenta = None; d.pos = (-s + s * (0.55 + f)).clamp(-0.9, 0.9); }
                else { d.pos = -s + s * *animo * 0.5; }
            }
            None => {
                d.pos = (d.pos + s * f).clamp(-1.0, 1.0);
                if d.pos * s >= 0.995 {
                    que = "cuenta"; d.pos = s; d.puntos[eq] += 1;
                    let n = TURNO.fetch_add(1, SeqCst) + 1; d.cuenta = Some((eq, now_ms() + CUENTA, n, 0.0));
                    if tokio::runtime::Handle::try_current().is_ok() {
                        tokio::spawn(async move { tokio::time::sleep(std::time::Duration::from_millis(CUENTA as u64 - 1000)).await; ST.lock().duelo_rescate(n); });
                    }
                }
            }
        }
        x["que"] = json!(que); x["eq"] = json!(eq); x["f"] = json!((f * 1000.0).round() / 1000.0);
        broadcast(spread(&self.duelo_corto(), x));
    }
    /// Queda un segundo y nadie ha ayudado: el personaje se salva solo.
    fn duelo_rescate(&mut self, turno: u64) {
        let Some((gana, _, n, _)) = self.duelo.cuenta else { return };
        if n != turno { return; }
        let eq = 1 - gana;
        self.duelo.cuenta = None; self.duelo.pos = lado(eq) * 0.16;
        broadcast(spread(&self.duelo_corto(), json!({ "que": "rescate", "eq": eq })));
    }
    fn duelo_corto(&self) -> Value {
        let d = &self.duelo;
        json!({ "kind": "duelo", "pos": (d.pos * 1000.0).round() / 1000.0, "puntos": d.puntos, "cuenta": d.cuenta.map(|(g, t, ..)| json!({ "gana": g, "ms": (t - now_ms()).max(0) })) })
    }
    pub fn duelo_vista(&self) -> Value {
        let c = &self.cfg["features"]["duelo"];
        let eq: Vec<Value> = (0..2).map(|i| { let t = &c["equipos"][i]; json!({
            "name": so(&t["name"], if i == 0 { "CHICAS" } else { "CHICOS" }),
            "img": if truthy(&t["gift"]) { crate::gifts::image(&t["gift"], &t["giftCoins"]) } else { json!("") },
            "sup": if truthy(&t["super"]) { crate::gifts::image(&t["super"], &t["superCoins"]) } else { json!("") },
            "di": js(&t["palabras"]).split(',').next().unwrap_or("").trim().to_uppercase() }) }).collect();
        spread(&self.duelo_corto(), json!({ "que": "estado", "equipos": eq, "sonido": c["sonido"] != json!(false), "volumen": jn(clampf(nd(&c["volumen"], 60.0), 0.0, 100.0)) }))
    }
    pub fn duelo_push(&self) { broadcast(self.duelo_vista()); }
    /// Marcador a cero y todos sin equipo.
    pub fn duelo_reinicia(&mut self) { self.duelo = Duelo::default(); self.duelo_push(); }
    /// Botones «Probar»: sale como «Prueba», sin foto.
    fn duelo_prueba(&mut self, eq: usize, que: &str) {
        let u = json!({ "id": "", "nick": "Prueba", "avatar": "" });
        let img = |s: &State, k: &str| crate::gifts::image(&s.cfg["features"]["duelo"]["equipos"][eq][k], &Value::Null);
        match que {
            "chat" => self.duelo_empuja(eq, 0.022, json!({ "tipo": "chat", "n": 1, "user": u })),
            "super" => { let i = img(self, "super"); self.duelo_empuja(eq, fuerza(10.0), json!({ "tipo": "regalo", "n": 1, "sup": true, "img": i, "user": u })) }
            "borde" => { self.duelo.cuenta = None; self.duelo.pos = lado(eq) * 0.97; self.duelo_empuja(eq, 0.05, json!({ "tipo": "chat", "n": 1, "user": u })) }
            _ => { let i = img(self, "gift"); self.duelo_empuja(eq, fuerza(1.0), json!({ "tipo": "regalo", "n": 1, "sup": false, "img": i, "user": u })) }
        }
    }
}

// ---------- la ventana ----------
fn ventana() -> Option<WebviewWindow> { crate::APP.get()?.get_webview_window(V) }
pub fn estado() -> Value {
    let st = ST.lock();
    spread(&st.duelo_vista(), json!({ "abierta": ventana().is_some(), "formato": so(&st.cfg["features"]["duelo"]["formato"], "h"), "titulo": TITULO }))
}
const TITULO: &str = "LiveTok - Chicas contra chicos";
fn avisa() { broadcast(json!({ "kind": "duelov", "abierta": ventana().is_some() })); }

/// Lo más grande que quepa sin tapar la barra de Windows. «v» es la forma del móvil.
fn medida(formato: &str, w: f64, h: f64) -> (f64, f64) {
    let r = if formato == "v" { 9.0 / 16.0 } else { 16.0 / 9.0 };
    let alto = (h * 0.86).min(w * 0.88 / r).min(1080.0);
    ((alto * r).round(), alto.round())
}
fn abre(formato: String) {
    let Some(app) = crate::APP.get().cloned() else { return };
    let _ = app.clone().run_on_main_thread(move || {
        let m = app.primary_monitor().ok().flatten();
        let (w, h) = m.map_or((1280.0, 720.0), |m| (m.size().width as f64 / m.scale_factor(), m.size().height as f64 / m.scale_factor()));
        let (w, h) = medida(&formato, w, h);
        if let Some(v) = app.get_webview_window(V) { let _ = v.unminimize(); let _ = v.set_size(LogicalSize::new(w, h)); let _ = v.center(); let _ = v.show(); let _ = v.set_focus(); return; }
        // Con navegador propio: así sigue dibujando a 60 por segundo aunque otra ventana la tape, que es como se queda al capturarla.
        let mut args = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling --autoplay-policy=no-user-gesture-required".to_string();
        if cfg!(feature = "prueba") { args += " --remote-debugging-port=9334 --mute-audio"; }
        let carpeta = app.path().app_local_data_dir().ok().filter(|_| !cfg!(feature = "prueba")).unwrap_or_else(|| crate::store::data_dir().to_path_buf()).join("ventana-juego");
        let url = format!("http://localhost:{}/overlay/{PAG}?ventana=1", crate::PORT).parse().unwrap();
        let r = WebviewWindowBuilder::new(&app, V, WebviewUrl::External(url)).title(TITULO)
            .inner_size(w, h).min_inner_size(240.0, 240.0).center().decorations(false).shadow(false).minimizable(false)
            .background_color(tauri::window::Color(14, 10, 24, 255)).data_directory(carpeta).additional_browser_args(&args)
            .on_navigation(|u| u.host_str() == Some("localhost") && u.port() == Some(crate::PORT)).build();
        match r {
            Ok(v) => { let _ = v.set_focus(); v.on_window_event(|e| if matches!(e, WindowEvent::Destroyed) { tauri::async_runtime::spawn(async { tokio::time::sleep(std::time::Duration::from_millis(150)).await; avisa(); }); }); avisa(); }
            Err(e) => log(format!("✖ Chicas contra chicos: {e}")),
        }
    });
}

pub fn op(b: &Value) -> anyhow::Result<Value> {
    let eq = if n0(&b["eq"]) == 1.0 { 1 } else { 0 };
    match js(&b["op"]).as_str() {
        "abrir" => {
            let f = { let mut st = ST.lock(); let c = ensure_obj(&mut st.cfg["features"], V); if ["h", "v"].contains(&js(&b["formato"]).as_str()) { c["formato"] = b["formato"].clone(); } let f = so(&c["formato"], "h"); crate::store::save_now(&st); f };
            abre(f);
        }
        "cerrar" => if let Some(v) = ventana() { let _ = v.close(); },
        "mover" => if let Some(v) = ventana() { let _ = v.start_dragging(); },
        "reiniciar" => ST.lock().duelo_reinicia(),
        "probar" => { anyhow::ensure!(crate::overlays::is_open(PAG), "Abre primero el juego para verlo"); ST.lock().duelo_prueba(eq, &js(&b["que"])) }
        _ => anyhow::bail!("Acción no válida"),
    }
    Ok(estado())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn nuevo() -> State {
        let mut cfg = crate::store::defaults();
        cfg["features"]["duelo"]["equipos"] = json!([{ "name": "A", "gift": "Rose", "super": "Rosa", "palabras": "g, chicas" }, { "name": "B", "gift": "TikTok", "super": "", "palabras": "b, chicos" }]);
        crate::state::nuevo(cfg)
    }
    fn regalo(id: &str, nombre: &str, monedas: i64, n: i64) -> Value { json!({ "type": "gift", "user": { "id": id, "nick": id }, "gift": { "id": nombre, "name": nombre, "coins": monedas, "count": n } }) }
    fn chat(id: &str, t: &str) -> Value { json!({ "type": "chat", "user": { "id": id, "nick": id }, "comment": t }) }

    #[test]
    fn entiende_los_animos() {
        for t in ["g", "G", "ggggg", "g!", "chicas", "¡Chicas!", "vamos chicas", "ＧＧＧ", "𝐆"] { assert!(dice(t, "g, chicas"), "{t}"); }
        for t in ["", "gg wp a todos los de aquí", "hola", "gato", "bg", "gg", "GG", "las chicas de mi clase no vinieron hoy"] { assert!(!dice(t, "g, chicas"), "{t}"); }
        assert!(!dice("hola", "")); assert!(!dice("hola", " , "));
    }
    #[test]
    fn cada_uno_empuja_a_su_lado() {
        let mut s = nuevo();
        s.duelo_cuenta(&chat("ana", "g"), true); let a = s.duelo.pos; assert!(a > 0.0);
        s.duelo_cuenta(&regalo("luis", "TikTok", 1, 1), true); assert!(s.duelo.pos < a - 0.04);
        // Un regalo sin equipo de alguien que no ha elegido no hace nada; si ya eligió, ayuda al suyo.
        let p = s.duelo.pos; s.duelo_cuenta(&regalo("otro", "Corgi", 299, 1), true); assert_eq!(s.duelo.pos, p);
        s.duelo_cuenta(&regalo("ana", "Corgi", 20, 1), true); assert!(s.duelo.pos > p + 0.2);
        // Los likes, solo de quien ya tiene equipo.
        let p = s.duelo.pos; s.duelo_cuenta(&json!({ "type": "like", "user": { "id": "nadie" }, "likes": 15 }), true); assert_eq!(s.duelo.pos, p);
        s.duelo_cuenta(&json!({ "type": "like", "user": { "id": "luis" }, "likes": 15 }), true); assert!(s.duelo.pos < p);
    }
    #[test]
    fn las_rachas_no_se_cuentan_dos_veces() {
        let (mut a, mut b) = (nuevo(), nuevo());
        for n in 1..=5 { a.duelo_cuenta(&regalo("ana", "Rose", 1, n), false); } let p = a.duelo.pos;
        a.duelo_cuenta(&regalo("ana", "Rose", 1, 5), true); assert_eq!(a.duelo.pos, p); assert!(a.duelo.combos.is_empty());
        for _ in 0..5 { b.duelo_cuenta(&regalo("ana", "Rose", 1, 1), true); } assert!((p - b.duelo.pos).abs() < 1e-9);
    }
    #[test]
    fn mucho_chat_no_vuelve_loca_la_linea() {
        let mut s = nuevo(); for i in 0..60 { s.duelo_cuenta(&chat(&format!("u{i}"), "g"), true); }
        assert!(s.duelo.pos > 0.2 && s.duelo.pos < 0.95 && s.duelo.cuenta.is_none(), "{}", s.duelo.pos);
    }
    #[test]
    fn llegar_al_borde_puntua_y_un_regalo_salva() {
        let mut s = nuevo();
        s.duelo_cuenta(&regalo("ana", "Rose", 1, 600), true); s.duelo_cuenta(&regalo("ana", "Rose", 1, 600), true);
        assert_eq!(s.duelo.puntos, [1, 0]); let gana = s.duelo.cuenta.unwrap(); assert_eq!(gana.0, 0);
        // El que gana no suma más mientras dura la cuenta.
        s.duelo_cuenta(&regalo("ana", "Rose", 1, 600), true); assert_eq!((s.duelo.puntos, s.duelo.pos), ([1, 0], 1.0));
        s.duelo_cuenta(&regalo("luis", "TikTok", 1, 1), true); assert!(s.duelo.cuenta.is_none() && s.duelo.pos < 0.5 && s.duelo.pos > 0.0);
        // La cuenta que ya se cortó no rescata a nadie después.
        let p = s.duelo.pos; s.duelo_rescate(gana.2); assert_eq!(s.duelo.pos, p);
    }
    #[test]
    fn el_chat_tambien_salva_si_anima_bastante() {
        let mut s = nuevo(); s.duelo_prueba(0, "borde"); assert!(s.duelo.cuenta.is_some());
        s.duelo_cuenta(&chat("b0", "b"), true); assert!(s.duelo.cuenta.is_some() && s.duelo.pos < 1.0);
        for i in 1..40 { s.duelo_cuenta(&chat(&format!("b{i}"), "b"), true); if s.duelo.cuenta.is_none() { return; } }
        panic!("no se salvó");
    }
    #[test]
    fn nadie_pierde_en_ningun_sentido() {
        for eq in [0, 1] {
            let mut s = nuevo(); s.duelo_prueba(eq, "borde");
            let c = s.duelo.cuenta.unwrap(); assert_eq!(c.0, eq); assert_eq!(s.duelo.puntos[eq], 1);
            s.duelo_rescate(c.2); assert!(s.duelo.cuenta.is_none()); assert!(s.duelo.pos * lado(eq) < 0.0, "le da la vuelta"); assert_eq!(s.duelo.puntos[1 - eq], 0);
        }
    }
    #[test]
    fn la_ventana_cabe_en_la_pantalla() {
        for (w, h) in [(1360.0, 768.0), (1920.0, 1080.0), (1024.0, 640.0), (3840.0, 2160.0)] { for f in ["h", "v"] { let (a, b) = medida(f, w, h); assert!(a <= w * 0.9 && b <= h * 0.88 && b <= 1080.0, "{f} {w}x{h}"); } }
    }
}
