//! Minecraft en otro servidor (alquilado, de un amigo o tu propio mundo): las órdenes van por el Minecraft del streamer.
//! Su mod abre una conexión con LiveTok y pasa cada orden al servidor en el que está, con los permisos de su jugador.
//! - En este PC, el mod lee el puerto y la clave de `enlace.json`, en la carpeta de datos.
//! - Desde otro PC de la red se une una vez con un código de un solo uso; después usa la clave.
use crate::state::{log, ST};
use crate::util::*;
use crate::{access, mcserver, store};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::net::IpAddr;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};

type Vuelta = oneshot::Sender<Result<String, String>>;
/// Un Minecraft unido a LiveTok.
struct Juego { tx: mpsc::UnboundedSender<String>, estado: Value, lejos: bool, oido: i64 }
struct Inner { n: u64, juegos: BTreeMap<u64, Juego>, id: i32, espera: HashMap<i32, (u64, Vuelta)>, codigo: Option<(String, i64, u8)> }
impl Inner {
    /// Si hay varios Minecraft abiertos, manda el que está listo para recibir regalos; si no, el último en llegar.
    fn elige(&self) -> Option<(u64, &Juego)> { self.juegos.iter().rev().find(|(_, j)| j.estado["falta"] == json!("")).or_else(|| self.juegos.iter().next_back()).map(|(n, j)| (*n, j)) }
}
static E: Lazy<Mutex<Inner>> = Lazy::new(|| Mutex::new(Inner { n: 0, juegos: BTreeMap::new(), id: 0, espera: HashMap::new(), codigo: None }));

// ---------- la clave ----------
fn archivo() -> std::path::PathBuf { store::data_dir().join("enlace.json") }
fn clave() -> String { std::fs::read_to_string(archivo()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(|v| js(&v["clave"])).filter(|c| c.len() >= 32 && c != "null").unwrap_or_default() }
/// Al arrancar: deja el puerto y la clave donde el mod los busca.
pub fn prepara() {
    let c = clave(); let c = if c.is_empty() { rand_b64url(32) } else { c };
    let _ = std::fs::write(archivo(), json!({ "puerto": crate::server::port(), "clave": c }).to_string());
}
/// Código para unir el Minecraft de otro PC: dura diez minutos, vale una vez y se anula a los cinco fallos.
pub fn codigo() -> String {
    let c = format!("{:06}", rand::random::<u32>() % 1_000_000);
    E.lock().codigo = Some((c.clone(), now_ms() + 600_000, 0)); c
}
fn gasta(c: &str) -> bool {
    let mut e = E.lock(); let Some((bueno, hasta, fallos)) = e.codigo.as_mut() else { return false };
    if now_ms() > *hasta { e.codigo = None; return false; }
    if same(c, bueno) { e.codigo = None; return true; }
    *fallos += 1; if *fallos >= 5 { e.codigo = None; } false
}

// ---------- la conexión ----------
pub fn entra(up: WebSocketUpgrade, ip: IpAddr, h: &HeaderMap) -> Response {
    let c = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let (cl, cod) = (c("x-livetok"), c("x-livetok-codigo")); let buena = clave();
    let nuevo = !cod.is_empty() && gasta(&cod);
    if !nuevo && (cl.is_empty() || buena.is_empty() || !same(&cl, &buena)) { return StatusCode::FORBIDDEN.into_response(); }
    if E.lock().juegos.len() >= 6 { return StatusCode::SERVICE_UNAVAILABLE.into_response(); }
    let lejos = !access::is_loopback(ip);
    up.max_message_size(256 * 1024).on_upgrade(move |ws| conexion(ws, lejos, nuevo.then_some(buena)))
}
async fn conexion(mut ws: WebSocket, lejos: bool, dale: Option<String>) {
    if let Some(c) = dale { if ws.send(Message::text(json!({ "k": "clave", "t": c }).to_string())).await.is_err() { return; } }
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    let n = { let mut e = E.lock(); e.n += 1; let n = e.n; e.juegos.insert(n, Juego { tx, estado: Value::Null, lejos, oido: now_ms() }); n };
    mcserver::avisa();
    let mut kick = crate::server::KICK.subscribe(); let mut latido = tokio::time::interval(Duration::from_secs(8));
    loop {
        tokio::select! {
            _ = latido.tick() => { if now_ms() - E.lock().juegos.get(&n).map_or(0, |j| j.oido) > 40_000 { break; } if ws.send(Message::text(json!({ "k": "latido", "uso": en_uso() as u8 }).to_string())).await.is_err() { break } }
            m = rx.recv() => match m { Some(m) => if ws.send(Message::text(m)).await.is_err() { break }, None => break },
            r = ws.recv() => match r {
                Some(Ok(Message::Text(t))) => { if let Some(j) = E.lock().juegos.get_mut(&n) { j.oido = now_ms(); } if let Ok(v) = serde_json::from_str::<Value>(&t) { recibe(n, &v); } }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                _ => {}
            },
            k = kick.recv() => if let Ok(solo_lejos) = k { if !solo_lejos || lejos { break } },
        }
    }
    { let mut e = E.lock(); e.juegos.remove(&n); e.espera.retain(|_, (de, _)| *de != n); }
    mcserver::avisa();
}
fn recibe(de: u64, v: &Value) {
    match js(&v["k"]).as_str() {
        "estado" => {
            let n = json!({ "falta": cut(&js(&v["falta"]), 12), "sitio": cut(&so(&v["sitio"], ""), 60), "solo": v["solo"] == json!(true), "jugador": cut(&so(&v["j"], ""), 16), "mc": cut(&so(&v["mc"], ""), 20), "mod": cut(&so(&v["v"], ""), 20), "servidor": cut(&so(&v["sv"], ""), 20), "pausa": v["pausa"] == json!(true) });
            let (cambia, lista) = { let mut e = E.lock(); let Some(j) = e.juegos.get_mut(&de) else { return }; let c = j.estado != n; let l = c && n["falta"] == json!("") && j.estado["falta"] != json!(""); j.estado = n; (c, l) };
            if lista { crate::server::mc_despierta(); if en_uso() { log("⛏ Minecraft conectado a través de tu juego"); } }
            if cambia { mcserver::avisa(); }
        }
        "resp" => { let id = n0(&v["id"]) as i32; let tx = { let mut e = E.lock(); if e.espera.get(&id).is_some_and(|(n, _)| *n == de) { e.espera.remove(&id) } else { None } }; if let Some((_, tx)) = tx { let _ = tx.send(if v["e"].is_string() { Err(js(&v["e"])) } else { Ok(so(&v["r"], "")) }); } }
        // Las rondas del servidor de LiveTok ya se cuentan por su consola.
        "ronda" => { if E.lock().elige().map(|(n, _)| n) != Some(de) { return; } let mut st = ST.lock(); if fuera(&st.cfg) && st.cfg["settings"]["modosSuma"] != json!(false) { st.wins_op(if v["gana"] == json!(true) { "win" } else { "lose" }, 1.0); } }
        _ => {}
    }
}

// ---------- a dónde van las órdenes ----------
/// Juega en un servidor que no lleva LiveTok (o en su propio mundo).
fn fuera(cfg: &Value) -> bool { js(&cfg["settings"]["mcMode"]) != "bedrock" && js(&cfg["settings"]["mcDonde"]) == "fuera" }
fn en_uso() -> bool { let st = ST.lock(); fuera(&st.cfg) && js(&st.cfg["settings"]["fuera"]["via"]) != "rcon" }
pub enum Ruta { Bedrock, Juego, Rcon(Value) }
pub fn ruta(cfg: &Value) -> Ruta {
    let s = &cfg["settings"];
    if js(&s["mcMode"]) == "bedrock" { Ruta::Bedrock } else if !fuera(cfg) { Ruta::Rcon(s["rcon"].clone()) } else if js(&s["fuera"]["via"]) == "rcon" { Ruta::Rcon(s["fuera"]["rcon"].clone()) } else { Ruta::Juego }
}
/// Pasa una orden al servidor en el que está el jugador y espera su respuesta.
pub async fn manda(orden: &str) -> anyhow::Result<String> {
    let o = orden.trim().trim_start_matches('/'); let (tx, rx) = oneshot::channel();
    let id = {
        let mut e = E.lock(); let Some((n, t, estado)) = e.elige().map(|(n, j)| (n, j.tx.clone(), j.estado.clone())) else { anyhow::bail!(motivo("cerrado", &Value::Null)) };
        let f = js(&estado["falta"]); if !estado.is_null() && !f.is_empty() { anyhow::bail!(motivo(&f, &estado)); }
        e.id = if e.id >= 1_000_000_000 { 1 } else { e.id + 1 }; let id = e.id; e.espera.insert(id, (n, tx));
        if t.send(json!({ "k": "orden", "id": id, "o": o }).to_string()).is_err() { e.espera.remove(&id); anyhow::bail!(motivo("cerrado", &Value::Null)); }
        id
    };
    match tokio::time::timeout(Duration::from_secs(10), rx).await {
        Ok(Ok(Ok(r))) => Ok(r),
        Ok(Ok(Err(f))) => { let e = E.lock().elige().map(|(_, j)| j.estado.clone()).unwrap_or_default(); anyhow::bail!(motivo(&f, &e)) }
        Ok(Err(_)) => anyhow::bail!(motivo("cerrado", &Value::Null)),
        Err(_) => { E.lock().espera.remove(&id); anyhow::bail!("El servidor de Minecraft no respondió") }
    }
}
fn motivo(f: &str, e: &Value) -> String {
    match f {
        "cerrado" => "Abre tu Minecraft con el mod de LiveTok".into(),
        "fuera" => "Entra con tu Minecraft en tu servidor o en tu mundo".into(),
        "sinmod" => "El servidor en el que estás no lleva el mod de LiveTok".into(),
        "viejo" => format!("El servidor lleva un mod de LiveTok antiguo: pon el {}", js(&mcserver::ficha()["mod"])),
        "permiso" => format!("Te falta ser operador en ese servidor: escribe «op {}» en su consola", so(&e["jugador"], "tu nombre")),
        "pausa" => "Minecraft está en pausa".into(),
        "larga" => "Ese comando es demasiado largo".into(),
        _ => "Minecraft no pudo hacerlo".into(),
    }
}
/// Para el panel: si hay un Minecraft unido, dónde está y qué le falta.
pub fn vista() -> Value {
    let e = E.lock(); let j = e.elige().map(|(_, j)| j); let con = j.is_some(); let (estado, lejos) = j.map_or((Value::Null, false), |j| (j.estado.clone(), j.lejos));
    let falta = if !con { "cerrado".to_string() } else if estado.is_null() { "espera".into() } else { js(&estado["falta"]) };
    let mut v = if estado.is_object() { estado.clone() } else { json!({}) }; v["conectado"] = json!(con); v["falta"] = json!(falta); v["lejos"] = json!(lejos); v["motivo"] = json!(if falta.is_empty() || falta == "espera" { String::new() } else { motivo(&falta, &estado) }); v
}

#[cfg(test)]
mod pruebas {
    use super::*;
    static UNO: Lazy<tokio::sync::Mutex<()>> = Lazy::new(|| tokio::sync::Mutex::new(()));
    fn conecta(n: u64, estado: Value) -> mpsc::UnboundedReceiver<String> { let (tx, rx) = mpsc::unbounded_channel(); E.lock().juegos.insert(n, Juego { tx, estado, lejos: false, oido: now_ms() }); rx }
    #[tokio::test]
    async fn el_codigo_vale_una_vez() {
        let _g = UNO.lock().await; let c = codigo(); assert_eq!(c.len(), 6); assert!(gasta(&c)); assert!(!gasta(&c), "el mismo código no vale dos veces");
        let c = codigo(); let malo = if c == "000000" { "000001" } else { "000000" }; for _ in 0..5 { assert!(!gasta(malo)); } assert!(!gasta(&c), "tras cinco fallos se anula");
        let c = codigo(); E.lock().codigo.as_mut().unwrap().1 = now_ms() - 1; assert!(!gasta(&c), "caducado");
    }
    #[tokio::test]
    async fn la_orden_va_y_vuelve() {
        let _g = UNO.lock().await; crate::store::de_prueba();
        E.lock().juegos.clear(); let mut rx = conecta(1, json!({ "falta": "", "jugador": "Ana" })); let t = tokio::spawn(async { manda("/lt e tnt 3").await });
        let m: Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap(); assert_eq!(m["o"], "lt e tnt 3"); recibe(1, &json!({ "k": "resp", "id": 999_999, "r": "de otra" })); recibe(2, &json!({ "k": "resp", "id": m["id"], "r": "de otro juego" })); recibe(1, &json!({ "k": "resp", "id": m["id"], "r": "TNT ×3" })); assert_eq!(t.await.unwrap().unwrap(), "TNT ×3");
        let t = tokio::spawn(async { manda("give @p dirt").await }); let m: Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap(); recibe(1, &json!({ "k": "resp", "id": m["id"], "e": "permiso" })); assert!(t.await.unwrap().unwrap_err().to_string().contains("op Ana")); assert!(E.lock().espera.is_empty());
        // Con dos Minecraft abiertos manda el que está listo, aunque el otro llegara después.
        let _menu = conecta(2, json!({ "falta": "fuera" })); assert_eq!(vista()["jugador"], "Ana"); let _otro = conecta(3, json!({ "falta": "", "jugador": "Leo" })); assert_eq!(vista()["jugador"], "Leo");
        E.lock().juegos.clear(); let _rx = conecta(4, json!({ "falta": "sinmod" })); assert!(manda("list").await.unwrap_err().to_string().contains("no lleva el mod"));
        E.lock().juegos.clear(); assert!(manda("list").await.unwrap_err().to_string().contains("Abre tu Minecraft")); assert_eq!(vista()["falta"], "cerrado");
    }
    #[test]
    fn cada_orden_a_su_sitio() {
        let c = |s: Value| json!({ "settings": s }); let r = |s: Value| match ruta(&c(s)) { Ruta::Bedrock => "bedrock".to_string(), Ruta::Juego => "juego".into(), Ruta::Rcon(v) => js(&v["host"]) };
        assert_eq!(r(json!({ "mcMode": "java", "rcon": { "host": "127.0.0.1" } })), "127.0.0.1"); assert_eq!(r(json!({ "mcMode": "java", "mcDonde": "pc", "fuera": { "via": "juego" }, "rcon": { "host": "127.0.0.1" } })), "127.0.0.1");
        assert_eq!(r(json!({ "mcMode": "java", "mcDonde": "fuera", "fuera": { "via": "juego" } })), "juego"); assert_eq!(r(json!({ "mcMode": "java", "mcDonde": "fuera", "fuera": { "via": "rcon", "rcon": { "host": "mc.ejemplo.gg" } }, "rcon": { "host": "127.0.0.1" } })), "mc.ejemplo.gg");
        assert_eq!(r(json!({ "mcMode": "bedrock", "mcDonde": "fuera" })), "bedrock");
    }
}
