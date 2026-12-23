//! Lista de regalos: catálogo completo + los que traiga la sala al conectar (por si hay alguno regional).
use crate::giftcatalog::{build_index, load_catalog, refresh_catalog, sort_gifts};
use crate::state::{broadcast, log};
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

struct G { catalog: Value, room: Vec<Value>, list: Vec<Value>, index: HashMap<String, HashSet<String>>, custom: Value }
static GS: Lazy<RwLock<G>> = Lazy::new(|| RwLock::new(G { catalog: json!({ "updated": 0, "gifts": [] }), room: vec![], list: vec![], index: HashMap::new(), custom: json!({}) }));

pub fn init() { GS.write().catalog = load_catalog(); rebuild(); }
fn rebuild() {
    let mut g = GS.write();
    // Como un Map de JS por id: un id repetido conserva la posición del primero y el valor del último.
    let mut by: Vec<Value> = vec![];
    let mut pos: HashMap<String, usize> = HashMap::new();
    for x in arr(&g.catalog["gifts"]) {
        let id = js(&x["id"]);
        match pos.get(&id) { Some(&i) => by[i] = x.clone(), None => { pos.insert(id, by.len()); by.push(x.clone()); } }
    }
    for x in &g.room { let id = js(&x["id"]); if !pos.contains_key(&id) { pos.insert(id, by.len()); by.push(spread(x, json!({ "en": "", "combo": false }))); } }
    sort_gifts(&mut by);
    g.index = build_index(&by);
    // Nombre e imagen propios de cada regalo (Regalos → Personalizar). Se guarda el original para poder volver.
    let custom = g.custom.clone();
    for x in by.iter_mut() {
        let id = js(&x["id"]);
        let c = &custom[&id];
        if !c.is_object() { continue; }
        if truthy(&c["name"]) {
            x["origName"] = x["name"].clone(); x["name"] = c["name"].clone();
            g.index.entry(js(&c["name"]).to_lowercase()).or_default().insert(id.clone());
        }
        if truthy(&c["image"]) { x["origImage"] = x["image"].clone(); x["image"] = c["image"].clone(); }
        x["custom"] = json!(true);
    }
    g.list = by;
}
/// Cambia los nombres e imágenes propios ({ "<id>": { name, image } }) y avisa al panel y a los overlays.
pub fn set_custom(c: &Value) { GS.write().custom = if c.is_object() { c.clone() } else { json!({}) }; push(); }
/// Aplica el nombre e imagen propios a un regalo de un evento (lo ven las alertas, los overlays y los textos {gift}).
pub fn apply_custom(gift: &mut Value) {
    let g = GS.read();
    let c = &g.custom[&js(&gift["id"])];
    if !c.is_object() { return; }
    if truthy(&c["name"]) {
        if js(&gift["name"]) != js(&c["name"]) { gift["origName"] = gift["name"].clone(); }
        else if let Some(o) = g.list.iter().find(|x| js(&x["id"]) == js(&gift["id"])).map(|x| x["origName"].clone()) { gift["origName"] = o; }
        gift["name"] = c["name"].clone();
    }
    if truthy(&c["image"]) { gift["image"] = c["image"].clone(); }
}
pub fn list() -> Value { Value::Array(GS.read().list.clone()) }
/// Regalo del catálogo por id, con su nombre en español o el que le hayas puesto.
pub fn by_id(id: &str) -> Option<Value> { GS.read().list.iter().find(|x| js(&x["id"]) == id).cloned() }
/// Imagen del regalo elegido en el panel (por nombre y, si hay varios iguales, por precio).
pub fn image(name: &Value, coins: &Value) -> Value {
    let n = js(name).to_lowercase(); let g = GS.read(); let ids = g.index.get(&n);
    let all: Vec<&Value> = g.list.iter().filter(|x| { let id = js(&x["id"]); id == n || ids.map_or(false, |i| i.contains(&id)) }).collect();
    all.iter().find(|x| truthy(coins) && n0(&x["coins"]) == num(coins)).or(all.first()).map_or(Value::Null, |x| x["image"].clone())
}
pub fn updated() -> Value { GS.read().catalog["updated"].clone() }
pub fn ids(name: &str) -> Option<HashSet<String>> { GS.read().index.get(name).cloned() }
pub fn set_room(gifts: Vec<Value>) { GS.write().room = gifts; push(); }
pub fn push() { rebuild(); broadcast(json!({ "kind": "gifts", "gifts": list(), "updated": updated() })); }
pub fn count() -> usize { GS.read().list.len() }

/// Busca un regalo por nombre/id (para el simulador).
pub fn find(q: &Value) -> Value {
    let s = so(q, "Rosa").to_lowercase();
    let g = GS.read();
    let ids = g.index.get(&s);
    g.list.iter().find(|x| js(&x["id"]) == s || ids.map_or(false, |i| i.contains(&js(&x["id"]))))
        .or_else(|| g.list.iter().find(|x| n0(&x["coins"]) == 1.0)).or(g.list.first()).cloned().unwrap_or(Value::Null)
}

pub async fn update_catalog(force: bool) -> anyhow::Result<()> {
    if let Some(c) = refresh_catalog(force).await? {
        let n = arr(&c["gifts"]).len();
        GS.write().catalog = c; push();
        log(format!("🎁 Catálogo de regalos actualizado: {n} regalos"));
    }
    Ok(())
}
