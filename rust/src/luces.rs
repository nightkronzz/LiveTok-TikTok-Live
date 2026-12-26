//! Luces de casa: WLED, Philips Hue, Govee y LIFX. Todo va por la red local, sin cuentas ni internet.
//! Una regla pide un color y un efecto; al terminar, cada luz vuelve a como estaba.
//! Ningún efecto cambia más de dos veces por segundo, para no molestar a personas fotosensibles.
use crate::state::{log, ST};
use crate::store;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UdpSocket;

type Rgb = [u8; 3];
const TIPOS: [&str; 4] = ["wled", "hue", "govee", "lifx"];
const EFECTOS: [&str; 6] = ["fijo", "parpadeo", "respira", "arcoiris", "sirena", "fiesta"];

// ===================================================================== direcciones
/// Solo aparatos de la red de casa: «192.168.1.40», con puerto si hace falta.
fn direccion(ip: &str, puerto: u16) -> anyhow::Result<SocketAddr> {
    let t = ip.trim().trim_start_matches("http://").trim_end_matches('/');
    let (h, p) = match t.split_once(':') { Some((h, p)) => (h, p.parse().ok()), None => (t, Some(puerto)) };
    let a: Option<Ipv4Addr> = h.parse().ok();
    match (a, p) {
        (Some(a), Some(p)) if a.is_private() || a.is_link_local() || (cfg!(any(test, feature = "prueba")) && a.is_loopback()) => Ok(SocketAddr::from((a, p))),
        _ => anyhow::bail!("Escribe la dirección de la luz en tu red, por ejemplo 192.168.1.40"),
    }
}
async fn web(m: reqwest::Method, u: String, b: Option<Value>) -> anyhow::Result<Value> {
    let mut r = http().request(m, u).timeout(Duration::from_secs(4));
    if let Some(b) = b { r = r.json(&b); }
    let r = r.send().await.map_err(|_| anyhow::anyhow!("no responde. Comprueba que esté encendida y en la misma red"))?;
    Ok(r.json().await.unwrap_or(Value::Null))
}
use reqwest::Method;

// ===================================================================== colores
pub fn rgb(s: &str) -> Option<Rgb> {
    let h = s.strip_prefix('#')?; if h.len() != 6 || !h.is_ascii() { return None; }
    let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([b(0)?, b(2)?, b(4)?])
}
fn tono(h: f64) -> Rgb {
    let f = |n: f64| { let k = (n + h / 60.0) % 6.0; ((1.0 - (k.min(4.0 - k)).clamp(0.0, 1.0)) * 255.0).round() as u8 };
    [f(5.0), f(3.0), f(1.0)]
}
/// Tono (0-1), saturación (0-1) y luz (0-1).
fn hsb([r, g, b]: Rgb) -> (f64, f64, f64) {
    let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b)); let d = mx - mn;
    let h = if d == 0.0 { 0.0 } else if mx == r { ((g - b) / d).rem_euclid(6.0) } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h / 6.0, if mx == 0.0 { 0.0 } else { d / mx }, mx)
}
/// Coordenadas de color que usan las bombillas Hue.
fn xy([r, g, b]: Rgb) -> [f64; 2] {
    let l = |c: u8| { let c = c as f64 / 255.0; if c > 0.04045 { ((c + 0.055) / 1.055).powf(2.4) } else { c / 12.92 } };
    let (r, g, b) = (l(r), l(g), l(b));
    let (x, y, z) = (r * 0.664511 + g * 0.154324 + b * 0.162028, r * 0.283881 + g * 0.668433 + b * 0.047685, r * 0.000088 + g * 0.072310 + b * 0.986039);
    let s = x + y + z; if s == 0.0 { return [0.3127, 0.3290]; }
    let q = |v: f64| (v / s * 10_000.0).round() / 10_000.0; [q(x), q(y)]
}
/// Cuánto vale el regalo, en color: azul, morado, rosa, dorado y rojo.
fn por_monedas(m: f64) -> Rgb { match m as i64 { i64::MIN..=9 => [40, 120, 255], 10..=99 => [140, 60, 255], 100..=999 => [255, 40, 160], 1000..=9999 => [255, 170, 0], _ => [255, 20, 20] } }

// ===================================================================== efectos
#[derive(Clone)]
struct Pedido { color: Rgb, efecto: String, brillo: f64, segundos: f64 }
/// Color, brillo (0-1) y cuánto dura el paso `n` del efecto. None = no hay más pasos: se queda así.
fn paso(p: &Pedido, n: usize) -> Option<(Rgb, f64, u64)> {
    let par = n % 2 == 0; let b = p.brillo;
    Some(match p.efecto.as_str() {
        "parpadeo" => (p.color, if par { b } else { b * 0.08 }, 550),
        "respira" => (p.color, if par { b } else { b * 0.2 }, 1100),
        "arcoiris" => (tono((n * 40 % 360) as f64), b, 600),
        "sirena" => (if par { [255, 0, 0] } else { [0, 40, 255] }, b, 600),
        "fiesta" => (tono((n * 137 % 360) as f64), b, 700),
        _ => { if n > 0 { return None; } (p.color, b, 0) }
    })
}

// ===================================================================== WLED
async fn wled_pon(a: SocketAddr, c: Rgb, b: f64, ms: u64) -> anyhow::Result<()> {
    web(Method::POST, format!("http://{a}/json/state"), Some(json!({ "on": true, "bri": (b * 255.0).round().max(1.0) as u8, "transition": ms / 100, "seg": [{ "id": 0, "col": [c], "fx": 0 }] }))).await.map(|_| ())
}
async fn wled_lee(a: SocketAddr) -> anyhow::Result<Value> {
    let v = web(Method::GET, format!("http://{a}/json/state"), None).await?;
    if !v["on"].is_boolean() { anyhow::bail!("no parece una luz WLED"); }
    let seg: Vec<Value> = arr(&v["seg"]).iter().filter(|s| s["id"].is_number()).map(|s| { let mut o = json!({}); for k in ["id", "on", "bri", "col", "fx", "sx", "ix", "pal"] { if !s[k].is_null() { o[k] = s[k].clone(); } } o }).collect();
    let mut o = json!({ "on": v["on"], "bri": v["bri"], "transition": 7, "seg": seg });
    if n0(&v["ps"]) > 0.0 { o["ps"] = v["ps"].clone(); }
    Ok(o)
}

// ===================================================================== Philips Hue
struct Hue { a: SocketAddr, clave: String, luz: String }
impl Hue {
    async fn pide(&self, m: Method, r: &str, b: Option<Value>) -> anyhow::Result<Value> {
        let v = web(m, format!("http://{}/api/{}/{r}", self.a, self.clave), b).await?;
        // El error traería la clave del puente dentro de la dirección: solo se dice qué pasó.
        if let Some(e) = arr(&v).iter().find(|x| x["error"].is_object()) { anyhow::bail!("{}", if n0(&e["error"]["type"]) == 1.0 { "el puente ya no reconoce a LiveTok. Enlázalo otra vez".into() } else { format!("el puente respondió: {}", js(&e["error"]["description"])) }); }
        Ok(v)
    }
    /// Qué bombillas toca: «l3» una, «g2» una habitación, vacío todas.
    async fn bombillas(&self) -> anyhow::Result<Vec<String>> {
        Ok(match self.luz.split_at(self.luz.len().min(1)) {
            ("l", n) => vec![n.into()],
            ("g", n) => arr(&self.pide(Method::GET, &format!("groups/{n}"), None).await?["lights"]).iter().map(js).collect(),
            _ => self.pide(Method::GET, "lights", None).await?.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default(),
        })
    }
    async fn pon(&self, c: Rgb, b: f64, ms: u64) -> anyhow::Result<()> {
        let r = match self.luz.split_at(self.luz.len().min(1)) { ("l", n) => format!("lights/{n}/state"), ("g", n) => format!("groups/{n}/action"), _ => "groups/0/action".into() };
        self.pide(Method::PUT, &r, Some(json!({ "on": true, "bri": (b * 254.0).round().max(1.0) as u8, "xy": xy(c), "transitiontime": ms / 100 }))).await.map(|_| ())
    }
    async fn lee(&self) -> anyhow::Result<Value> {
        let l = self.pide(Method::GET, "lights", None).await?; let mut o = json!({});
        for id in self.bombillas().await? {
            let s = &l[&id]["state"]; if !s["on"].is_boolean() { continue; }
            // Apagada: el puente no acepta color ni brillo, solo que se apague.
            o[&id] = if s["on"] == json!(false) { json!({ "on": false }) } else {
                let mut e = json!({ "on": true }); if !s["bri"].is_null() { e["bri"] = s["bri"].clone(); }
                let k = match js(&s["colormode"]).as_str() { "ct" => "ct", _ => "xy" }; if !s[k].is_null() { e[k] = s[k].clone(); } e
            };
        }
        Ok(o)
    }
    async fn vuelve(&self, antes: &Value) -> anyhow::Result<()> {
        for (id, e) in antes.as_object().into_iter().flatten() { self.pide(Method::PUT, &format!("lights/{id}/state"), Some(spread(e, json!({ "transitiontime": 6 })))).await?; tokio::time::sleep(Duration::from_millis(60)).await; }
        Ok(())
    }
}

// ===================================================================== Govee
const GOVEE_VUELTA: u16 = 4002;
/// Las luces Govee contestan siempre a este puerto: se usa de una en una.
static GOVEE: Lazy<tokio::sync::Mutex<()>> = Lazy::new(|| tokio::sync::Mutex::new(()));
fn govee(cmd: &str, data: Value) -> Vec<u8> { json!({ "msg": { "cmd": cmd, "data": data } }).to_string().into_bytes() }
async fn govee_manda(a: SocketAddr, m: Vec<Vec<u8>>) -> anyhow::Result<()> {
    let s = UdpSocket::bind("0.0.0.0:0").await?;
    for x in m { s.send_to(&x, a).await?; tokio::time::sleep(Duration::from_millis(30)).await; }
    Ok(())
}
async fn govee_pon(a: SocketAddr, c: Rgb, b: f64) -> anyhow::Result<()> {
    govee_manda(a, vec![govee("turn", json!({ "value": 1 })), govee("colorwc", json!({ "color": { "r": c[0], "g": c[1], "b": c[2] }, "colorTemInKelvin": 0 })), govee("brightness", json!({ "value": (b * 100.0).round().max(1.0) as u8 }))]).await
}
async fn govee_lee(a: SocketAddr) -> anyhow::Result<Value> {
    let _uno = GOVEE.lock().await;
    let s = UdpSocket::bind(("0.0.0.0", GOVEE_VUELTA)).await.map_err(|_| anyhow::anyhow!("otro programa está usando las luces Govee en este PC"))?;
    s.send_to(&govee("devStatus", json!({})), a).await?;
    let mut b = [0u8; 2048];
    let r = tokio::time::timeout(Duration::from_millis(1500), async { loop { let (n, de) = s.recv_from(&mut b).await?; if de.ip() == a.ip() { let v: Value = serde_json::from_slice(&b[..n]).unwrap_or(Value::Null); if v["msg"]["cmd"] == "devStatus" { return Ok::<Value, std::io::Error>(v["msg"]["data"].clone()); } } } }).await;
    match r { Ok(Ok(v)) => Ok(v), _ => anyhow::bail!("no responde. En la app Govee Home, activa «LAN Control» en los ajustes de la luz") }
}
async fn govee_vuelve(a: SocketAddr, v: &Value) -> anyhow::Result<()> {
    if n0(&v["onOff"]) == 0.0 { return govee_manda(a, vec![govee("turn", json!({ "value": 0 }))]).await; }
    govee_manda(a, vec![govee("colorwc", json!({ "color": v["color"], "colorTemInKelvin": jn(n0(&v["colorTemInKelvin"])) })), govee("brightness", json!({ "value": jn(nd(&v["brightness"], 100.0)) }))]).await
}

// ===================================================================== LIFX
const LIFX: u16 = 56700;
fn lifx(tipo: u16, todos: bool, datos: &[u8]) -> Vec<u8> {
    let mut m = Vec::with_capacity(36 + datos.len());
    m.extend(((36 + datos.len()) as u16).to_le_bytes());
    m.extend((if todos { 0x3400u16 } else { 0x1400 }).to_le_bytes());
    m.extend(0x4C54_4F4Bu32.to_le_bytes());
    m.extend([0u8; 14]); // a quién (0 = quien lo reciba) y reservado
    m.push(if matches!(tipo, 2 | 101) { 1 } else { 0 }); m.push(1);
    m.extend([0u8; 8]); m.extend(tipo.to_le_bytes()); m.extend([0u8; 2]);
    m.extend(datos);
    m
}
fn lifx_color(h: u16, s: u16, b: u16, k: u16, ms: u32) -> Vec<u8> {
    let mut d = vec![0u8]; for x in [h, s, b, k] { d.extend(x.to_le_bytes()); } d.extend(ms.to_le_bytes()); lifx(102, false, &d)
}
fn lifx_poder(si: bool) -> Vec<u8> { let mut d = (if si { 65535u16 } else { 0 }).to_le_bytes().to_vec(); d.extend(300u32.to_le_bytes()); lifx(117, false, &d) }
async fn lifx_manda(a: SocketAddr, m: &[Vec<u8>]) -> anyhow::Result<()> { let s = UdpSocket::bind("0.0.0.0:0").await?; for x in m { s.send_to(x, a).await?; } Ok(()) }
async fn lifx_pon(a: SocketAddr, c: Rgb, b: f64, ms: u64) -> anyhow::Result<()> {
    let (h, s, _) = hsb(c); let u = |x: f64| (x * 65535.0).round() as u16;
    lifx_manda(a, &[lifx_poder(true), lifx_color(u(h), u(s), u(b.max(0.01)), 3500, ms as u32)]).await
}
/// { h, s, b, k, on, nombre }
fn lifx_estado(m: &[u8]) -> Option<Value> {
    if m.len() < 88 || u16::from_le_bytes([m[32], m[33]]) != 107 { return None; }
    let d = &m[36..]; let w = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]);
    Some(json!({ "h": w(0), "s": w(2), "b": w(4), "k": w(6), "on": w(10) > 0, "nombre": String::from_utf8_lossy(&d[12..44]).trim_end_matches('\0').trim() }))
}
async fn lifx_lee(a: SocketAddr) -> anyhow::Result<Value> {
    let s = UdpSocket::bind("0.0.0.0:0").await?; let mut b = [0u8; 512];
    for _ in 0..2 {
        s.send_to(&lifx(101, false, &[]), a).await?;
        if let Ok(Ok((n, _))) = tokio::time::timeout(Duration::from_millis(900), s.recv_from(&mut b)).await { if let Some(v) = lifx_estado(&b[..n]) { return Ok(v); } }
    }
    anyhow::bail!("no responde. Comprueba que esté encendida y en la misma red")
}
async fn lifx_vuelve(a: SocketAddr, v: &Value) -> anyhow::Result<()> {
    let u = |k: &str| n0(&v[k]) as u16; let mut m = vec![lifx_color(u("h"), u("s"), u("b"), u("k"), 600)];
    if v["on"] == json!(false) { m.push(lifx_poder(false)); }
    lifx_manda(a, &m).await
}

// ===================================================================== una luz cualquiera
struct Luz { tipo: String, a: SocketAddr, hue: Option<Hue> }
impl Luz {
    fn de(l: &Value) -> anyhow::Result<Luz> {
        let tipo = js(&l["tipo"]);
        let a = direccion(&js(&l["ip"]), match tipo.as_str() { "govee" => 4003, "lifx" => LIFX, _ => 80 })?;
        let hue = if tipo == "hue" { let clave = so(&l["clave"], ""); if clave.is_empty() { anyhow::bail!("falta enlazar el puente Hue"); } Some(Hue { a, clave, luz: so(&l["luz"], "") }) } else { None };
        Ok(Luz { tipo, a, hue })
    }
    async fn pon(&self, c: Rgb, b: f64, ms: u64) -> anyhow::Result<()> {
        match (self.tipo.as_str(), &self.hue) { ("hue", Some(h)) => h.pon(c, b, ms).await, ("govee", _) => govee_pon(self.a, c, b).await, ("lifx", _) => lifx_pon(self.a, c, b, ms).await, _ => wled_pon(self.a, c, b, ms).await }
    }
    async fn lee(&self) -> anyhow::Result<Value> {
        match (self.tipo.as_str(), &self.hue) { ("hue", Some(h)) => h.lee().await, ("govee", _) => govee_lee(self.a).await, ("lifx", _) => lifx_lee(self.a).await, _ => wled_lee(self.a).await }
    }
    async fn vuelve(&self, v: &Value) -> anyhow::Result<()> {
        match (self.tipo.as_str(), &self.hue) { ("hue", Some(h)) => h.vuelve(v).await, ("govee", _) => govee_vuelve(self.a, v).await, ("lifx", _) => lifx_vuelve(self.a, v).await, _ => web(Method::POST, format!("http://{}/json/state", self.a), Some(v.clone())).await.map(|_| ()) }
    }
    /// Lo mínimo entre dos órdenes: el puente Hue solo acepta una por segundo para una habitación.
    fn ritmo(&self) -> u64 { match &self.hue { Some(h) if !h.luz.starts_with('l') => 1000, _ => 0 } }
}

/// Qué está haciendo cada luz: el número del último efecto y cómo estaba antes de empezar.
#[derive(Default)]
struct Turno { n: u64, antes: Option<Value> }
static TURNOS: Lazy<Mutex<HashMap<String, Arc<(Mutex<Turno>, tokio::sync::Mutex<()>)>>>> = Lazy::new(|| Mutex::new(HashMap::new()));

async fn efecto(l: Value, p: Pedido) -> anyhow::Result<()> {
    let luz = Luz::de(&l)?;
    let t = TURNOS.lock().entry(js(&l["id"])).or_default().clone();
    let mio = { let mut x = t.0.lock(); x.n += 1; x.n };
    let sigue = || t.0.lock().n == mio;
    {
        // Solo el primero mira cómo estaba: los demás encontrarían los colores de otro efecto.
        let _uno = t.1.lock().await;
        if t.0.lock().antes.is_none() { let v = luz.lee().await?; t.0.lock().antes = Some(v); }
    }
    let fin = tokio::time::Instant::now() + Duration::from_millis((p.segundos * 1000.0) as u64);
    let mut n = 0;
    while sigue() {
        let Some((c, b, ms)) = paso(&p, n) else { break };
        let ms = if ms == 0 { 0 } else { ms.max(luz.ritmo()) };
        luz.pon(c, b, if ms == 0 { 200 } else if p.efecto == "respira" { ms } else { 0 }).await?;
        n += 1;
        if ms == 0 { break; }
        tokio::time::sleep_until((tokio::time::Instant::now() + Duration::from_millis(ms)).min(fin)).await;
        if p.segundos > 0.0 && tokio::time::Instant::now() >= fin { break; }
    }
    // Con 0 segundos el color se queda: a partir de ahora, esa es la luz normal.
    if p.segundos <= 0.0 { if sigue() { t.0.lock().antes = None; } return Ok(()); }
    tokio::time::sleep_until(fin).await;
    let _uno = t.1.lock().await;
    let antes = { let mut x = t.0.lock(); if x.n == mio { x.antes.take() } else { None } };
    match antes { Some(v) => luz.vuelve(&v).await, None => Ok(()) }
}

fn pedido(a: &Value, ev: &Value) -> Pedido {
    let color = match js(&a["color"]).as_str() { "azar" => tono(rand_f() * 360.0), "monedas" => por_monedas(n0(&ev["gift"]["coins"]) * nd(&ev["gift"]["count"], 1.0)), c => rgb(c).unwrap_or([168, 85, 247]) };
    let efecto = so(&a["efecto"], "fijo"); let segundos = if a["segundos"].is_null() { 4.0 } else { clampf(n0(&a["segundos"]), 0.0, 600.0) };
    let efecto = if EFECTOS.contains(&efecto.as_str()) { efecto } else { "fijo".into() };
    // Un efecto que se mueve no puede quedarse para siempre.
    let segundos = if segundos == 0.0 && efecto != "fijo" { 4.0 } else { segundos };
    Pedido { color, efecto, brillo: clampf(nd(&a["brillo"], 100.0), 1.0, 100.0) / 100.0, segundos }
}
/// Desde una regla: no se espera a que termine, para no frenar lo demás.
pub fn accion(a: &Value, ev: &Value) -> anyhow::Result<()> {
    let l = { let st = ST.lock(); let x = &st.cfg["settings"]["luces"]; if x["on"] == json!(false) { return Ok(()); } arr(&x["lista"]).to_vec() };
    if l.is_empty() { anyhow::bail!("No hay ninguna luz. Añádela en Ajustes → Luces"); }
    let cual = so(&a["luz"], ""); let p = pedido(a, ev);
    for x in l.into_iter().filter(|x| cual.is_empty() || js(&x["id"]) == cual) {
        let p = p.clone();
        tokio::spawn(async move { let n = js(&x["nombre"]); if let Err(e) = efecto(x, p).await { log(format!("✖ Luz «{n}»: {e}")); } });
    }
    Ok(())
}

// ===================================================================== buscar
/// Pregunta por un servicio en la red (mDNS): quien lo tiene contesta directamente.
fn mdns(servicio: &str) -> Vec<u8> {
    let mut m = vec![0u8, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for p in [servicio, "_tcp", "local"] { m.push(p.len() as u8); m.extend(p.as_bytes()); }
    m.extend([0, 0, 12, 0x80, 1]); m
}
async fn oye(s: &UdpSocket, ms: u64, mut f: impl FnMut(&[u8], SocketAddr)) {
    let fin = tokio::time::Instant::now() + Duration::from_millis(ms); let mut b = [0u8; 4096];
    while let Ok(r) = tokio::time::timeout_at(fin, s.recv_from(&mut b)).await { if let Ok((n, de)) = r { f(&b[..n], de); } }
}
async fn nombre_wled(a: SocketAddr) -> Option<String> { let v = web(Method::GET, format!("http://{a}/json/info"), None).await.ok()?; if v["leds"].is_object() { Some(so(&v["name"], "WLED")) } else { None } }
async fn nombre_hue(a: SocketAddr) -> Option<String> { let v = web(Method::GET, format!("http://{a}/api/0/config"), None).await.ok()?; if v["bridgeid"].is_string() { Some(so(&v["name"], "Puente Hue")) } else { None } }
/// Lo que hay en la red de casa, en unos 3 segundos. Solo se busca cuando el usuario lo pide.
pub async fn busca() -> anyhow::Result<Value> {
    let ips: Vec<Ipv4Addr> = crate::access::lan_ips().iter().filter_map(|x| x.parse().ok()).collect();
    if ips.is_empty() { anyhow::bail!("Este PC no está conectado a ninguna red"); }
    let mut halladas: Vec<(&str, String, String)> = vec![];
    let web_ = async {
        let mut v: Vec<(&'static str, Ipv4Addr)> = vec![];
        for ip in &ips {
            let Ok(s) = UdpSocket::bind((*ip, 0)).await else { continue };
            for _ in 0..2 { for x in ["_wled", "_hue"] { let _ = s.send_to(&mdns(x), "224.0.0.251:5353").await; } tokio::time::sleep(Duration::from_millis(120)).await; }
            oye(&s, 1800, |m, de| { if let std::net::IpAddr::V4(d) = de.ip() { let tiene = |t: &[u8]| m.windows(t.len()).any(|w| w == t); for (k, t) in [("wled", &b"_wled"[..]), ("hue", &b"_hue"[..])] { if tiene(t) && !v.contains(&(k, d)) { v.push((k, d)); } } } }).await;
        }
        let mut o = vec![];
        for (k, d) in v { let a = SocketAddr::from((d, 80)); if let Some(n) = if k == "wled" { nombre_wled(a).await } else { nombre_hue(a).await } { o.push((k, d.to_string(), n)); } }
        o
    };
    let gov = async {
        let _uno = GOVEE.lock().await; let mut o = vec![];
        for ip in &ips {
            let Ok(s) = UdpSocket::bind((*ip, GOVEE_VUELTA)).await else { continue };
            let _ = s.send_to(&govee("scan", json!({ "account_topic": "reserve" })), "239.255.255.250:4001").await;
            oye(&s, 1800, |m, de| { let v: Value = serde_json::from_slice(m).unwrap_or(Value::Null); let d = de.ip().to_string(); if v["msg"]["cmd"] == "scan" && !o.iter().any(|x: &(&str, String, String)| x.1 == d) { o.push(("govee", d, format!("Govee {}", so(&v["msg"]["data"]["sku"], "")).trim().to_string())); } }).await;
        }
        o
    };
    let lfx = async {
        let mut o: Vec<(&str, String, String)> = vec![];
        for ip in &ips {
            let Ok(s) = UdpSocket::bind((*ip, 0)).await else { continue }; let _ = s.set_broadcast(true);
            let _ = s.send_to(&lifx(101, true, &[]), (Ipv4Addr::BROADCAST, LIFX)).await;
            oye(&s, 1500, |m, de| { let d = de.ip().to_string(); if let Some(v) = lifx_estado(m) { if !o.iter().any(|x| x.1 == d) { o.push(("lifx", d, so(&v["nombre"], "LIFX"))); } } }).await;
        }
        o
    };
    let (a, b, c) = tokio::join!(web_, gov, lfx);
    halladas.extend(a); halladas.extend(b); halladas.extend(c);
    let ya: Vec<String> = arr(&ST.lock().cfg["settings"]["luces"]["lista"]).iter().map(|l| js(&l["ip"])).collect();
    Ok(Value::Array(halladas.into_iter().map(|(t, ip, n)| json!({ "tipo": t, "puesta": ya.contains(&ip), "ip": ip, "nombre": n })).collect()))
}
/// ¿Qué luz hay en esa dirección?
async fn reconoce(ip: &str) -> anyhow::Result<(&'static str, String)> {
    if let Some(n) = nombre_wled(direccion(ip, 80)?).await { return Ok(("wled", n)); }
    if let Some(n) = nombre_hue(direccion(ip, 80)?).await { return Ok(("hue", n)); }
    if let Ok(v) = lifx_lee(direccion(ip, LIFX)?).await { return Ok(("lifx", so(&v["nombre"], "LIFX"))); }
    if govee_lee(direccion(ip, 4003)?).await.is_ok() { return Ok(("govee", "Govee".into())); }
    anyhow::bail!("En esa dirección no hay ninguna luz WLED, Hue, Govee o LIFX")
}

// ===================================================================== panel
pub fn vista() -> Value {
    let st = ST.lock(); let x = &st.cfg["settings"]["luces"];
    json!({ "on": x["on"] != json!(false), "lista": arr(&x["lista"]).iter().map(|l| json!({ "id": l["id"], "tipo": l["tipo"], "nombre": l["nombre"], "ip": l["ip"], "luz": so(&l["luz"], ""), "lista": truthy(&l["clave"]) || l["tipo"] != "hue" })).collect::<Vec<_>>() })
}
fn cambia(f: impl FnOnce(&mut Vec<Value>)) { let mut st = ST.lock(); let x = ensure_obj(&mut st.cfg["settings"], "luces"); f(ensure_arr(x, "lista")); store::save_now(&st); }
fn una(id: &str) -> anyhow::Result<Value> { arr(&ST.lock().cfg["settings"]["luces"]["lista"]).iter().find(|l| js(&l["id"]) == id).cloned().ok_or_else(|| anyhow::anyhow!("Esa luz ya no está")) }
/// { op: "pon" | "quita" | "edita" | "enlaza" | "bombillas" | "prueba" | "on", … }
pub async fn op(v: &Value) -> anyhow::Result<Value> {
    let id = js(&v["id"]);
    match js(&v["op"]).as_str() {
        "on" => { let mut st = ST.lock(); ensure_obj(&mut st.cfg["settings"], "luces")["on"] = json!(truthy(&v["si"])); store::save_now(&st); }
        "pon" => {
            let ip = js(&v["ip"]).trim().trim_start_matches("http://").trim_end_matches('/').to_string(); direccion(&ip, 80)?;
            if arr(&ST.lock().cfg["settings"]["luces"]["lista"]).iter().any(|l| js(&l["ip"]) == ip && js(&l["tipo"]) != "hue") { anyhow::bail!("Esa luz ya está en la lista"); }
            let (tipo, n) = match TIPOS.iter().find(|t| **t == js(&v["tipo"])) { Some(t) if truthy(&v["nombre"]) => (*t, js(&v["nombre"])), _ => reconoce(&ip).await? };
            let nueva = json!({ "id": store::uid("l"), "tipo": tipo, "nombre": cut(&n, 40), "ip": ip });
            cambia(|l| if l.len() < 20 { l.push(nueva) });
        }
        "quita" => { cambia(|l| l.retain(|x| js(&x["id"]) != id)); TURNOS.lock().remove(&id); }
        "edita" => { let n = cut(js(&v["nombre"]).trim(), 40); let luz = js(&v["luz"]); let vale = luz.is_empty() || (luz.len() <= 6 && luz.starts_with(['l', 'g']) && luz[1..].bytes().all(|b| b.is_ascii_digit()));
            cambia(|l| if let Some(x) = l.iter_mut().find(|x| js(&x["id"]) == id) { if v["nombre"].is_string() && !n.is_empty() { x["nombre"] = json!(n); } if v["luz"].is_string() && vale { x["luz"] = json!(luz); } }); }
        // El botón del puente es el permiso: hay que pulsarlo justo antes.
        "enlaza" => {
            let l = una(&id)?; let a = direccion(&js(&l["ip"]), 80)?;
            let r = web(Method::POST, format!("http://{a}/api"), Some(json!({ "devicetype": "livetok#pc" }))).await?;
            let k = js(&r[0]["success"]["username"]);
            if !(8..=80).contains(&k.len()) || !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') { anyhow::bail!("Pulsa el botón redondo del puente Hue y, antes de 30 segundos, vuelve a darle a «Enlazar»"); }
            cambia(|l| if let Some(x) = l.iter_mut().find(|x| js(&x["id"]) == id) { x["clave"] = json!(k); });
        }
        "bombillas" => {
            let l = Luz::de(&una(&id)?)?; let Some(h) = l.hue else { return Ok(json!([])) };
            let g = h.pide(Method::GET, "groups", None).await?; let b = h.pide(Method::GET, "lights", None).await?;
            let mut o = vec![json!(["", "Todas"])];
            for (k, x) in g.as_object().into_iter().flatten() { if ["Room", "Zone"].contains(&js(&x["type"]).as_str()) { o.push(json!([format!("g{k}"), js(&x["name"])])); } }
            for (k, x) in b.as_object().into_iter().flatten() { o.push(json!([format!("l{k}"), js(&x["name"])])); }
            return Ok(Value::Array(o));
        }
        "prueba" => {
            let l = una(&id)?; let mut p = pedido(v, &json!({})); if p.segundos <= 0.0 { p.segundos = 3.0; }
            Luz::de(&l)?.lee().await?; // si no contesta se dice ya, no al terminar
            tokio::spawn(async move { let n = js(&l["nombre"]); if let Err(e) = efecto(l, p).await { log(format!("✖ Luz «{n}»: {e}")); } });
        }
        _ => anyhow::bail!("Acción desconocida"),
    }
    Ok(vista())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn solo_la_red_de_casa() {
        for si in ["192.168.1.40", " 10.0.0.7:8080 ", "http://172.16.3.4/", "169.254.3.3"] { assert!(direccion(si, 80).is_ok(), "{si}"); }
        for no in ["8.8.8.8", "wled.local", "example.com", "", "192.168.1.300", "1.1.1.1:80", "192.168.1.4/json", "172.32.0.1"] { assert!(direccion(no, 80).is_err(), "{no}"); }
        assert_eq!(direccion("192.168.1.40", 4003).unwrap().port(), 4003); assert_eq!(direccion("10.0.0.7:81", 80).unwrap().port(), 81);
    }
    #[test]
    fn colores() {
        assert_eq!(rgb("#ff8000"), Some([255, 128, 0])); for no in ["ff8000", "#ff80", "#gg0000", "#ñabc", ""] { assert_eq!(rgb(no), None, "{no}"); }
        assert_eq!((tono(0.0), tono(120.0), tono(240.0)), ([255, 0, 0], [0, 255, 0], [0, 0, 255]));
        let (h, s, b) = hsb([0, 255, 0]); assert!((h - 1.0 / 3.0).abs() < 1e-9 && s == 1.0 && b == 1.0); assert_eq!(hsb([0, 0, 0]), (0.0, 0.0, 0.0));
        let r = xy([255, 0, 0]); assert!((r[0] - 0.70).abs() < 0.01 && (r[1] - 0.30).abs() < 0.01, "{r:?}"); assert!((xy([255, 255, 255])[0] - 0.3227).abs() < 0.01);
        assert_ne!(por_monedas(5.0), por_monedas(5000.0));
    }
    #[test]
    fn ningun_efecto_va_deprisa() {
        for e in EFECTOS { let p = Pedido { color: [255, 0, 0], efecto: e.into(), brillo: 1.0, segundos: 5.0 }; for n in 0..40 { if let Some((_, b, ms)) = paso(&p, n) { assert!(ms == 0 || ms >= 500, "{e}"); assert!((0.0..=1.0).contains(&b)); } } }
        assert!(paso(&Pedido { color: [1, 2, 3], efecto: "fijo".into(), brillo: 0.5, segundos: 5.0 }, 1).is_none());
        assert_eq!(pedido(&json!({ "efecto": "sirena", "segundos": 0 }), &json!({})).segundos, 4.0, "lo que se mueve termina"); assert_eq!(pedido(&json!({ "segundos": 0 }), &json!({})).segundos, 0.0);
    }
    #[test]
    fn mensajes_de_lifx_y_mdns() {
        let m = lifx_color(0x1234, 65535, 32768, 3500, 200);
        assert_eq!(m.len(), 49); assert_eq!(&m[..4], &[49, 0, 0, 0x14]); assert_eq!(&m[32..34], &[102, 0]); assert_eq!(&m[37..39], &[0x34, 0x12]); assert_eq!(&m[45..], &[200, 0, 0, 0]);
        let mut e = lifx(107, false, &[0; 52]); e[36] = 7; e[46] = 255; e[48..53].copy_from_slice(b"Techo"); let v = lifx_estado(&e).unwrap(); assert_eq!((v["h"].clone(), v["on"].clone(), v["nombre"].clone()), (json!(7), json!(true), json!("Techo")));
        assert!(lifx_estado(&e[..60]).is_none()); assert_eq!(&mdns("_hue")[12..], b"\x04_hue\x04_tcp\x05local\0\0\x0c\x80\x01");
    }
    async fn mini_wled(l: tokio::net::TcpListener, visto: Arc<Mutex<Vec<Value>>>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        loop {
            let (mut s, _) = l.accept().await.unwrap(); let mut b = vec![]; let mut t = [0u8; 2048];
            loop { let n = s.read(&mut t).await.unwrap(); b.extend(&t[..n]); let x = String::from_utf8_lossy(&b).into_owned(); let largo = x.to_lowercase().split("content-length: ").nth(1).and_then(|y| y.split("\r\n").next()?.parse::<usize>().ok()).unwrap_or(0); if n == 0 || x.split_once("\r\n\r\n").map_or(false, |(_, c)| c.len() >= largo) { break; } }
            let x = String::from_utf8_lossy(&b).into_owned(); let c = x.split_once("\r\n\r\n").map(|p| p.1).unwrap_or("");
            if x.starts_with("POST") { visto.lock().push(serde_json::from_str(c).unwrap()); }
            let r = json!({ "on": true, "bri": 77, "ps": -1, "seg": [{ "id": 0, "col": [[1, 2, 3]], "fx": 9, "len": 30 }] }).to_string();
            let _ = s.write_all(format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{r}", r.len()).as_bytes()).await;
        }
    }
    #[tokio::test]
    async fn al_terminar_vuelve_a_como_estaba() {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap(); let ip = l.local_addr().unwrap().to_string();
        let visto = Arc::new(Mutex::new(vec![])); tokio::spawn(mini_wled(l, visto.clone()));
        let luz = json!({ "id": "x1", "tipo": "wled", "ip": ip }); let p = |c: Rgb, s: f64| Pedido { color: c, efecto: "fijo".into(), brillo: 1.0, segundos: s };
        // Dos seguidos: el segundo manda y solo se vuelve una vez, a como estaba al principio.
        let a = tokio::spawn(efecto(luz.clone(), p([255, 0, 0], 0.5))); tokio::time::sleep(Duration::from_millis(250)).await;
        efecto(luz, p([0, 255, 0], 0.6)).await.unwrap(); a.await.unwrap().unwrap();
        let v = visto.lock().clone();
        assert_eq!(v.len(), 3, "{v:?}"); assert_eq!(v[0]["seg"][0]["col"][0], json!([255, 0, 0])); assert_eq!(v[1]["seg"][0]["col"][0], json!([0, 255, 0]));
        assert_eq!((v[2]["bri"].clone(), v[2]["seg"][0]["col"][0].clone(), v[2]["seg"][0]["fx"].clone()), (json!(77), json!([1, 2, 3]), json!(9)));
    }
}
