//! Diseño de los overlays. Se guarda aquí (config.json → overlays) y no en la URL: al cambiarlo en el panel llega
//! por WebSocket a las fuentes que ya están abiertas en OBS o LIVE Studio, que siguen con la misma dirección.
//!
//! overlays = { "all": diseño para los que no tienen uno propio, "d": { "top.html?mode=likes": diseño, … } }
//! diseño   = { "m": modelo del editor, "q": parámetros que aplica el overlay, "own": parámetros propios de ese overlay,
//!              "mig": viene de una versión anterior y aún no se ha tocado (una URL con su diseño dentro manda sobre él) }
use crate::state::{broadcast, ST};
use crate::store;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// Cambia en cada arranque: así un overlay abierto sabe que LiveTok se reinició y vuelve a cargarse.
static BOOT: Lazy<String> = Lazy::new(|| rand_b64url(6));
const MAX_ENTRY: usize = 96 * 1024;
const MAX_COUNT: usize = 500;

/// Parámetro que distingue a dos overlays que comparten página (Top donadores y Top likes son top.html).
fn variant(file: &str) -> Option<&'static str> {
    match file { "top.html" | "info.html" => Some("mode"), "card.html" | "topgift.html" | "fx.html" => Some("type"), "goal.html" | "dock.html" => Some("id"), "frame.html" => Some("style"), "espera.html" => Some("que"), _ => None }
}
/// Nombre con el que se guarda el diseño: «chat.html», «top.html?mode=likes»… El panel usa el mismo.
pub fn id(file: &str, query: &str) -> String {
    let own = variant(file).and_then(|k| query.split('&').find(|p| p.split_once('=').map_or(false, |(a, v)| a == k && !v.is_empty())));
    match own { Some(p) => format!("{file}?{p}"), None => file.to_string() }
}
fn valid_id(id: &str) -> bool {
    static RE: Lazy<regex::Regex> = Lazy::new(|| regex::Regex::new(r"^[a-z]{2,20}\.html(\?[a-z]{2,6}=[A-Za-z0-9_.%~!*'()-]{1,160})?$").unwrap());
    RE.is_match(id)
}

static OPEN: Lazy<Mutex<HashMap<String, usize>>> = Lazy::new(|| Mutex::new(HashMap::new()));
/// Overlay conectado (en OBS, LIVE Studio…). Deja de contar al soltarlo.
pub struct Open(String);
pub fn opened(id: &str) -> Option<Open> { if !valid_id(id) { return None; } *OPEN.lock().entry(id.into()).or_default() += 1; Some(Open(id.into())) }
impl Drop for Open {
    fn drop(&mut self) { let mut o = OPEN.lock(); if let Some(n) = o.get_mut(&self.0) { *n -= 1; if *n == 0 { o.remove(&self.0); } } }
}
pub fn abiertos() -> usize { OPEN.lock().values().sum() }
/// Botones «Recargar overlays» y «Recargar» (solo el overlay `id`): por OBS se recuperan también los que están en blanco; el resto se recarga por su conexión.
pub async fn recarga(id: &str) -> anyhow::Result<Value> {
    if !id.is_empty() && !valid_id(id) { anyhow::bail!("Overlay no válido"); }
    let cfg = ST.lock().cfg["settings"]["obs"].clone();
    let n = if id.is_empty() { abiertos() } else { OPEN.lock().get(id).copied().unwrap_or(0) };
    broadcast(json!({ "kind": "recarga", "ov": id }));
    if !truthy(&cfg["enabled"]) { return Ok(json!({ "abiertos": n, "obs": null })); }
    Ok(match crate::obs::recarga(&cfg, false, id).await {
        Ok(o) => json!({ "abiertos": n, "obs": o }),
        Err(e) => json!({ "abiertos": n, "obs": null, "error": e.to_string() }),
    })
}
pub fn is_open(id: &str) -> bool { OPEN.lock().contains_key(id) }

/// Lo que aplica un overlay: su diseño o, si no tiene, el de todos.
pub fn design(cfg: &Value, id: &str) -> Value {
    let o = &cfg["overlays"];
    let e = if o["d"][id].is_object() { &o["d"][id] } else { &o["all"] };
    if !e.is_object() { return Value::Null; }
    json!({ "q": js(&e["q"]), "own": if e["own"].is_array() { e["own"].clone() } else { json!([]) }, "mig": truthy(&e["mig"]) })
}
/// Primer mensaje a cada overlay: con qué versión y arranque habla y qué diseño le toca ahora.
pub fn hello(id: &str) -> Value { json!({ "kind": "hola", "v": crate::assets::overlay_version(), "boot": *BOOT, "dis": design(&ST.lock().cfg, id) }) }
pub fn changed(id: &str) -> Value { json!({ "kind": "diseno", "dis": design(&ST.lock().cfg, id) }) }

fn entry(v: &Value) -> anyhow::Result<Value> {
    if !v["m"].is_object() || !v["q"].is_string() { anyhow::bail!("El diseño no es válido"); }
    let own: Vec<String> = arr(&v["own"]).iter().map(js).filter(|k| !k.is_empty() && k.len() <= 20).take(40).collect();
    let mut e = json!({ "m": v["m"], "q": v["q"], "own": own });
    if truthy(&v["mig"]) { e["mig"] = json!(true); }
    if e.to_string().len() > MAX_ENTRY { anyhow::bail!("El diseño ocupa demasiado"); }
    Ok(e)
}
/// Cuerpo: { all?: diseño, d?: { id: diseño } }. Lo que viene de una versión anterior nunca pisa lo que ya hay.
pub fn save(body: &Value) -> anyhow::Result<()> {
    let all = if body["all"].is_object() { Some(entry(&body["all"])?) } else { None };
    let mut list = Map::new();
    if let Some(d) = body["d"].as_object() {
        for (k, v) in d { if !valid_id(k) { anyhow::bail!("Overlay no válido"); } list.insert(k.clone(), entry(v)?); }
    }
    let mut out = json!({ "kind": "diseno", "d": {} });
    {
        let mut st = ST.lock();
        if !st.cfg["overlays"]["d"].is_object() { st.cfg["overlays"] = json!({ "all": null, "d": {} }); }
        let o = &mut st.cfg["overlays"];
        if let Some(a) = all { if !(truthy(&a["mig"]) && o["all"].is_object()) { o["all"] = a.clone(); out["all"] = a; } }
        for (k, v) in list {
            let had = o["d"][&k].is_object();
            if had && truthy(&v["mig"]) { continue; }
            if !had && o["d"].as_object().map_or(0, |m| m.len()) >= MAX_COUNT { anyhow::bail!("Hay demasiados diseños guardados"); }
            o["d"][&k] = v.clone(); out["d"][&k] = v;
        }
        store::save();
    }
    broadcast(out);
    Ok(())
}

/// Otras direcciones de este PC por si cambia su IP: el overlay las prueba solo y no hay que volver a copiar la URL.
fn hosts() -> Value {
    if !truthy(&ST.lock().cfg["settings"]["lan"]["enabled"]) { return json!([]); }
    let p = crate::server::port();
    json!(crate::access::pc_names().into_iter().chain(crate::access::lan_ips()).map(|h| format!("{h}:{p}")).collect::<Vec<_>>())
}
/// Pone en la página su versión y su diseño, para que salga ya con él.
pub fn page(html: &str, file: &str, query: &str) -> String {
    let id = id(file, query);
    let dis = design(&ST.lock().cfg, &id);
    let data = json!({ "id": id, "v": crate::assets::overlay_version(), "dis": dis, "hosts": hosts() }).to_string().replace('<', "\\u003c");
    let v = crate::assets::overlay_version();
    html.replacen("href=\"theme.css\"", &format!("href=\"theme.css?v={v}\""), 1)
        .replacen("<script src=\"common.js\">", &format!("<script>window.LT_PAGE={data}</script><script src=\"common.js?v={v}\">"), 1)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn cada_overlay_encuentra_su_diseno() {
        assert_eq!(id("top.html", "view=list&n=5&key=abc"), "top.html");
        assert_eq!(id("top.html", "scale=1.2&mode=likes&key=abc"), "top.html?mode=likes");
        assert_eq!(id("card.html", "type=follow"), "card.html?type=follow");
        assert_eq!(id("frame.html", "style=2&text=@yo"), "frame.html?style=2");
        assert_eq!(id("timer.html", "style=ring"), "timer.html");
        assert_eq!(id("top.html", "mode="), "top.html");
        let cfg = json!({ "overlays": { "all": { "m": {}, "q": "plain=1" }, "d": { "top.html?mode=likes": { "m": { "x": 1 }, "q": "n=3", "own": ["n"] } } } });
        assert_eq!(design(&cfg, "top.html?mode=likes"), json!({ "q": "n=3", "own": ["n"], "mig": false }));
        assert_eq!(design(&cfg, "top.html")["q"], "plain=1");
        assert_eq!(design(&json!({}), "top.html"), Value::Null);
    }
    #[test]
    fn solo_se_guardan_overlays_de_verdad() {
        for ok in ["chat.html", "goal.html?id=g-m1x2", "frame.html?style=1", "goal.html?id=meta%20uno"] { assert!(valid_id(ok), "{ok}"); }
        for mal in ["", "../x.html", "chat.html?a=<b", "chat.html?mode=a&b=1", "chat.js"] { assert!(!valid_id(mal), "{mal}"); }
        assert!(entry(&json!({ "m": {}, "q": 3 })).is_err());
        assert!(entry(&json!({ "m": {}, "q": "x".repeat(MAX_ENTRY) })).is_err());
    }
}
