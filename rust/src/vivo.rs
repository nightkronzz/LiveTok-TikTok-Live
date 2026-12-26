//! «En directo»: guarda lo último que pasó en el live (chat, donaciones, entradas…) para que el panel lo enseñe
//! aunque se abra a mitad del directo, y sabe desde cuándo se transmite y cuánta gente mira en cada plataforma.
use crate::platforms as pf;
use crate::state::{broadcast, ST};
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, VecDeque};

const MAX_FEED: usize = 400;
/// Las entradas llegan de golpe: van en su propia lista para no tapar chat ni donaciones.
const MAX_JOINS: usize = 60;
const MAX_POINTS: usize = 360;

#[derive(Default)]
struct Live { feed: VecDeque<Value>, joins: VecDeque<Value>, points: VecDeque<Value>, pf: HashMap<String, (Option<i64>, Option<f64>)>, since: i64, fijo: Option<Value> }
static LV: Lazy<Mutex<Live>> = Lazy::new(|| Mutex::new(Live::default()));

pub fn reset() { let mut l = LV.lock(); l.feed.clear(); l.joins.clear(); l.points.clear(); l.fijo = None; l.since = now_ms(); }

/// Para seguir donde estaba al volver a abrir LiveTok (sesion.rs).
pub fn guarda() -> Value { let l = LV.lock(); json!({ "feed": l.feed, "joins": l.joins, "points": l.points, "since": l.since }) }
pub fn recupera(g: &Value) {
    let lista = |k: &str| arr(&g[k]).iter().cloned().collect::<VecDeque<_>>();
    let mut l = LV.lock();
    l.feed = lista("feed"); l.joins = lista("joins"); l.points = lista("points");
    l.since = g["since"].as_i64().unwrap_or_else(now_ms);
}

/// Cuánta gente ha habido: (cuándo, cuántos), un punto cada 20 s.
pub fn puntos() -> Vec<(i64, f64)> { LV.lock().points.iter().map(|p| (n0(&p[0]) as i64, n0(&p[1]))).collect() }

pub fn on_event(ev: &Value) {
    let t = js(&ev["type"]);
    let p = so(&ev["platform"], "tiktok");
    if t == "viewers" { set(&p, None, Some(n0(&ev["viewers"]))); return; }
    if t == "pk" { return; }
    let mut e = ev.clone();
    e["t"] = json!(now_ms());
    let mut l = LV.lock();
    if t == "join" { l.joins.push_back(e); if l.joins.len() > MAX_JOINS { l.joins.pop_front(); } return; }
    // Los likes seguidos de la misma persona se juntan en una sola línea.
    if t == "like" {
        if let Some(last) = l.feed.back_mut() {
            if last["type"] == "like" && last["user"]["id"] == e["user"]["id"] { last["likes"] = jn(n0(&last["likes"]) + n0(&e["likes"])); last["t"] = e["t"].clone(); return; }
        }
    }
    l.feed.push_back(e);
    if l.feed.len() > MAX_FEED { l.feed.pop_front(); }
}

/// Los tops se mandan con cada evento: van sin las imágenes de las insignias.
pub fn sin_insignias(u: &Value) -> Value { let mut u = u.clone(); if let Some(o) = u.as_object_mut() { for k in ["insignias", "otras"] { o.remove(k); } } u }

/// Mensaje fijado en el chat de TikTok, para quien abra el overlay después. Con `seg` se quita solo.
pub fn fija(x: &mut Value) {
    if let Some(s) = x["seg"].as_i64() { x["hasta"] = json!(now_ms() + s * 1000); }
    LV.lock().fijo = if truthy(&x["quita"]) { None } else { Some(x.clone()) };
}
pub fn fijo() -> Option<Value> { LV.lock().fijo.clone().filter(|x| x["hasta"].as_i64().map_or(true, |h| h > now_ms())) }

/// Quita un mensaje o todos los de una persona (moderar.rs).
pub fn borra(mid: &str, id: &str) {
    let suyo = |e: &Value| (!mid.is_empty() && js(&e["mid"]) == mid) || (!id.is_empty() && js(&e["user"]["id"]).to_lowercase() == id);
    let mut l = LV.lock();
    l.feed.retain(|e| !(["chat", "sticker", "pregunta", "resp"].contains(&js(&e["type"]).as_str()) && suyo(e)));
    if l.fijo.as_ref().map_or(false, suyo) { l.fijo = None; }
    drop(l);
    crate::sesion::toca();
}
/// Quién tiene ese número de usuario, según lo último que escribió.
pub fn id_de(uid: &str) -> String { LV.lock().feed.iter().rev().find(|e| js(&e["user"]["uid"]) == uid).map(|e| js(&e["user"]["id"]).to_lowercase()).unwrap_or_default() }

/// Dato nuevo de una plataforma: cuándo empezó el directo (ms) y cuánta gente mira.
pub fn set(p: &str, started: Option<i64>, viewers: Option<f64>) {
    // Kick y Twitch: la hora de inicio dice si es el mismo directo (en TikTok lo dice la sala).
    if let (Some(t), true) = (started, p != "tiktok") { crate::sesion::directo(p, &js(&pf::status(p)["channel"]), Some(&t.to_string())); }
    let now = now_ms();
    let changed = {
        let mut l = LV.lock();
        let e = l.pf.entry(p.to_string()).or_default();
        let old = *e;
        if started.is_some() { e.0 = started; }
        if viewers.is_some() { e.1 = viewers; }
        let changed = old != *e;
        // Un punto de la gráfica cada 20 s como mucho.
        let total: f64 = l.pf.values().filter_map(|x| x.1).sum();
        if l.points.back().map_or(true, |x| now - x[0].as_i64().unwrap_or(0) >= 20_000) {
            l.points.push_back(json!([now, jn(total)]));
            if l.points.len() > MAX_POINTS { l.points.pop_front(); }
        }
        changed
    };
    if changed { broadcast(json!({ "kind": "live", "live": summary() })); }
}
pub fn clear(p: &str) { if LV.lock().pf.remove(p).is_some() { broadcast(json!({ "kind": "live", "live": summary() })); } }

/// En qué plataformas se está transmitiendo ahora: [{ p, u, v, t }].
pub fn channels() -> Vec<Value> {
    let (tt, kk, tw) = { let st = ST.lock(); let s = &st.cfg["settings"]; (so(&s["username"], ""), so(&s["kick"]["channel"], ""), so(&s["twitch"]["channel"], "")) };
    let l = LV.lock();
    let mut out = vec![];
    for (p, u) in [("tiktok", tt), ("kick", kk), ("twitch", tw)] {
        if u.is_empty() { continue; }
        let st = if p == "tiktok" { json!({ "status": crate::tiktok::status(), "live": true }) } else { pf::status(p) };
        if st["status"] != "conectado" || st["live"] != json!(true) { continue; }
        let (t, v) = l.pf.get(p).copied().unwrap_or((None, None));
        let u = u.trim().trim_end_matches('/').rsplit('/').next().unwrap_or("").trim_start_matches('@').to_string();
        out.push(json!({ "p": p, "u": u, "v": v.map(jn), "t": t }));
    }
    out
}
fn summary() -> Value {
    let l = LV.lock();
    let mut m = Map::new();
    for (k, (t, v)) in &l.pf { m.insert(k.clone(), json!({ "t": t, "v": v.map(jn) })); }
    json!({ "pf": m, "points": l.points, "since": l.since })
}
pub fn view() -> Value {
    let mut v = summary();
    let l = LV.lock();
    v["feed"] = json!(l.feed); v["joins"] = json!(l.joins);
    v
}

/// Espectadores de Twitch (con la cuenta vinculada) y de Kick (si Kick deja consultarlos).
pub fn start() {
    tokio::spawn(async {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(40)).await;
            if pf::status("twitch")["status"] == "conectado" { crate::twitch::poll_stream().await; } else { clear("twitch"); }
            if pf::status("kick")["status"] == "conectado" { crate::kick::poll_stream().await; } else { clear("kick"); }
            if crate::tiktok::status() != "conectado" { clear("tiktok"); }
        }
    });
}

/// El registro es uno solo: las pruebas que lo usan van de una en una.
#[cfg(test)]
pub static TURNO: parking_lot::Mutex<()> = parking_lot::Mutex::new(());
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn junta_likes_y_separa_entradas() {
        let _turno = TURNO.lock();
        reset();
        let u = json!({ "id": "ana", "nick": "Ana" });
        for _ in 0..3 { on_event(&json!({ "type": "like", "user": u, "likes": 10 })); }
        on_event(&json!({ "type": "chat", "user": u, "comment": "hola" }));
        for _ in 0..(MAX_JOINS + 5) { on_event(&json!({ "type": "join", "user": u })); }
        let v = view();
        assert_eq!(v["feed"].as_array().unwrap().len(), 2);
        assert_eq!(v["feed"][0]["likes"], 30);
        assert_eq!(v["joins"].as_array().unwrap().len(), MAX_JOINS);
        // Borrar mensajes no toca lo demás.
        let m = |mid: &str, id: &str| on_event(&json!({ "type": "chat", "user": { "id": id, "uid": "77" }, "comment": "x", "mid": mid }));
        m("a", "Leo"); m("b", "Leo"); m("c", "Sol"); borra("a", "");
        assert_eq!(view()["feed"].as_array().unwrap().iter().filter_map(|e| e["mid"].as_str()).collect::<Vec<_>>(), ["b", "c"]);
        assert_eq!(id_de("77"), "sol"); assert_eq!(id_de("1"), "");
        borra("", "leo"); borra("", "ana"); let v = view(); let f = v["feed"].as_array().unwrap(); assert_eq!(f.len(), 2); assert_eq!(f[0]["type"], "like"); assert_eq!(f[1]["mid"], "c");
    }
}