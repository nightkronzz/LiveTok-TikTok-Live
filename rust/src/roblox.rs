//! Juegos de Roblox: envía las acciones de las reglas al juego a través del puente (ver supabase/roblox.sql).
//!
//! Los servidores de Roblox no pueden conectarse a este PC, así que LiveTok deja los eventos en el puente y el juego
//! los recoge con el código que escribe el jugador. Solo viajan el nombre del espectador y la acción: ni regalos ni monedas.
use crate::state::{log, ST};
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::time::Duration;

/// Acciones que entienden nuestros mapas. Cualquier otra se rechaza antes de salir del PC.
pub const ACTIONS: [&str; 38] = ["subir", "bajar", "inicio", "final", "escudo", "turbo", "lento", "supersalto", "gravedad", "congelar", "invertir", "niebla", "temblor", "empujon", "lluvia", "tnt", "confeti", "tornado", "tsunami", "volcan", "tormenta", "meteoritos", "ventisca", "esfera", "rayoenergia", "aura", "dragon", "puno", "corte", "clones", "agujero", "ilusion", "fenix", "rival", "gigante", "mini", "baile", "fuegos"];
/// Juegos del mapa: id y letra con la que empieza su código. La lista coincide con Juegos.luau.
pub const GAMES: [(&str, &str); 9] = [("torre", "T"), ("rey", "R"), ("isla", "I"), ("autopista", "A"), ("rieles", "V"), ("cielo", "C"), ("parkour", "P"), ("bola", "B"), ("domino", "D")];
/// Acciones cuya cantidad se puede sumar cuando llegan seguidas del mismo espectador (racha de regalos).
const SUM: [&str; 4] = ["subir", "bajar", "escudo", "dragon"];
const MAX_QUEUE: usize = 400;
const BATCH: usize = 50;

struct Q { items: Vec<Value>, running: bool, last_error: String, warned: String }
static Q: Lazy<Mutex<Q>> = Lazy::new(|| Mutex::new(Q { items: vec![], running: false, last_error: String::new(), warned: String::new() }));

/// Juego elegido en LiveTok. El código y los eventos solo valen para ese.
pub fn selected(cfg: &Value) -> &'static str { let g = js(&cfg["roblox"]["juego"]); GAMES.iter().find(|x| x.0 == g).unwrap_or(&GAMES[0]).0 }
fn game() -> &'static str { selected(&ST.lock().cfg) }
/// Cambia el juego elegido. Devuelve false si no existe o ya era ese.
pub fn select(cfg: &mut Value, id: &str) -> bool {
    if !GAMES.iter().any(|x| x.0 == id) || (selected(cfg) == id && js(&cfg["roblox"]["juego"]) == id) { return false; }
    cfg["roblox"] = spread(&cfg["roblox"], json!({ "juego": id }));
    true
}
/// Avisa al mapa abierto de cuál es el juego elegido, para que diga si no es el suyo.
pub fn announce() {
    if !crate::cloud::bridge_ready() { return; }
    tokio::spawn(async { let g = game(); let _ = crate::cloud::rpc("rbx_push", json!({ "p_events": [{ "a": "juego", "g": g }] })).await; });
}
/// Marca cada evento con su juego: el mapa ignora los que no son del suyo.
fn tag(mut batch: Vec<Value>, g: &str) -> Vec<Value> { for e in &mut batch { e["g"] = json!(g); } batch }

/// Convierte la acción de una regla en el evento corto que recibe el juego.
fn event(a: &Value, nick: &str) -> anyhow::Result<Value> {
    let act = so(&a["accion"], "subir");
    if !ACTIONS.contains(&act.as_str()) { anyhow::bail!("Acción de Roblox desconocida: {act}"); }
    let n = clampf(nd(&a["cantidad"], 1.0), 1.0, 1000.0).round();
    let style: String = so(&a["estilo"], "").chars().filter(|c| c.is_ascii_alphanumeric()).take(16).collect();
    let by: String = nick.chars().filter(|c| !c.is_control()).take(24).collect();
    Ok(json!({ "a": act, "n": jn(n), "s": style, "by": by }))
}
/// Añade un evento a la cola, sumándolo al anterior si es la misma acción del mismo espectador.
fn enqueue(items: &mut Vec<Value>, ev: Value) -> bool {
    if let Some(last) = items.last_mut() {
        if SUM.contains(&js(&ev["a"]).as_str()) && last["a"] == ev["a"] && last["s"] == ev["s"] && last["by"] == ev["by"] {
            last["n"] = jn((n0(&last["n"]) + n0(&ev["n"])).min(1000.0));
            return true;
        }
    }
    if items.len() >= MAX_QUEUE { return false; }
    items.push(ev);
    true
}

pub fn send(a: &Value, nick: &str) -> anyhow::Result<()> {
    if !crate::cloud::bridge_ready() { anyhow::bail!("Para usar Roblox inicia sesión en Ajustes → Mi cuenta"); }
    let ev = event(a, nick)?;
    let mut q = Q.lock();
    if !enqueue(&mut q.items, ev) { anyhow::bail!("Demasiados eventos de Roblox en espera"); }
    if !q.running { q.running = true; tokio::spawn(flush()); }
    Ok(())
}

/// Agrupa lo que llega en 250 ms en un solo envío. Termina cuando la cola queda vacía.
async fn flush() {
    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;
        let batch: Vec<Value> = { let mut q = Q.lock(); if q.items.is_empty() { q.running = false; return; } let n = q.items.len().min(BATCH); q.items.drain(..n).collect() };
        let n = batch.len();
        let batch = tag(batch, game());
        let e = match crate::cloud::rpc("rbx_push", json!({ "p_events": batch })).await {
            Ok(r) if truthy(&r["online"]) => String::new(),
            Ok(_) => "No hay ningún juego de Roblox conectado con tu código".to_string(),
            Err(e) => format!("{n} evento(s) no llegaron al juego: {e}"),
        };
        // El mismo aviso no se repite en cada regalo.
        let changed = { let mut q = Q.lock(); let c = q.last_error != e; q.last_error = e.clone(); c };
        if changed && !e.is_empty() { log(format!("🟥 Roblox: {e}")); }
    }
}

/// Estado para el panel: código, juego conectado y último error.
pub async fn status(new_code: bool) -> anyhow::Result<Value> {
    let g = game();
    if !crate::cloud::bridge_ready() { return Ok(json!({ "loggedIn": false, "game": g })); }
    let r = crate::cloud::rpc("rbx_room", json!({ "p_new": new_code })).await?;
    if new_code { log("🟥 Roblox: código nuevo"); }
    let letter = GAMES.iter().find(|x| x.0 == g).map_or("", |x| x.1);
    // El mapa abierto es otro: se le avisa una sola vez.
    let map = js(&r["seen"]["mapa"]);
    let other = truthy(&r["online"]) && map != g && GAMES.iter().any(|x| x.0 == map);
    let warn = { let mut q = Q.lock(); let k = if other { format!("{map}>{g}") } else { String::new() }; let c = q.warned != k; q.warned = k; c && other };
    if warn { announce(); }
    Ok(json!({ "loggedIn": true, "game": g, "code": format!("{letter}-{}", js(&r["code"])), "online": r["online"], "seen": r["seen"], "other": other }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn event_is_limited() {
        let e = event(&json!({ "accion": "subir", "cantidad": 99999, "estilo": "cohete<script>" }), "Ana\n\u{0007}con-un-nombre-larguísimo-de-verdad").unwrap();
        assert_eq!(e["n"], 1000);
        assert_eq!(e["s"], "cohetescript");
        let by = e["by"].as_str().unwrap();
        assert_eq!(by.chars().count(), 24);
        assert!(!by.chars().any(|c| c.is_control()));
        assert!(event(&json!({ "accion": "borrar" }), "x").is_err());
    }
    #[test]
    fn game_is_selected_and_tagged() {
        let mut cfg = json!({});
        assert_eq!(selected(&cfg), "torre");
        assert!(select(&mut cfg, "rey"));
        assert!(!select(&mut cfg, "rey"));
        assert!(!select(&mut cfg, "inventado"));
        assert_eq!(selected(&cfg), "rey");
        let b = tag(vec![json!({ "a": "tnt" }), json!({ "a": "subir" })], "rey");
        assert!(b.iter().all(|e| e["g"] == "rey"));
        // Letras distintas: es lo que permite saber de qué juego es un código.
        let l: std::collections::HashSet<_> = GAMES.iter().map(|g| g.1).collect();
        assert_eq!(l.len(), GAMES.len());
    }
    #[test]
    fn presets_use_valid_actions() {
        for (id, _) in GAMES {
            let name = format!("roblox-{id}");
            assert_eq!(crate::store::preset_roblox(&name).as_deref(), Some(id));
            let rules = crate::store::preset_rules(&name).unwrap();
            assert!(rules.len() > 10);
            for a in rules.iter().flat_map(|r| arr(&r["actions"]).iter()) { event(a, "x").unwrap(); }
        }
    }
    #[test]
    fn combos_are_summed() {
        let mut v = vec![];
        for _ in 0..5 { assert!(enqueue(&mut v, json!({ "a": "subir", "n": 2, "s": "cohete", "by": "Ana" }))); }
        assert!(enqueue(&mut v, json!({ "a": "subir", "n": 2, "s": "cohete", "by": "Luis" })));
        // Las que no se suman quedan una por una.
        for _ in 0..2 { assert!(enqueue(&mut v, json!({ "a": "tnt", "n": 1, "s": "", "by": "Luis" }))); }
        assert_eq!(v.len(), 4);
        assert_eq!(v[0]["n"], 10);
    }
}
