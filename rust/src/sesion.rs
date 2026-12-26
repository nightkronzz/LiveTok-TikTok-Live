//! La sesión del directo: tops, contadores, temporizador, subasta y batalla se guardan en «directo.json» para que
//! cerrar LiveTok (o actualizarlo, o un corte de luz) no los reinicie.
//! Ajuste `settings.conservar`: «directo» (siguen mientras sea el mismo directo), «siempre» o «nunca».
use crate::platforms as pf;
use crate::state::{log, State, ST};
use crate::{store, util::*, vivo};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Un corte más breve que esto es el mismo directo, aunque la plataforma lo cuente como otro.
const CORTE: i64 = 15 * 60_000;
/// Si no se sabe a qué hora empezó el directo (Twitch sin cuenta vinculada), lo que puede pasar desde la última vez.
const SIN_HORA: i64 = 4 * 3_600_000;
const PLATAFORMAS: [&str; 3] = ["tiktok", "kick", "twitch"];

/// De qué directo son los datos: `live` = { tiktok: { u: canal, id: sala u hora de inicio } }, `ult` = última vez en directo.
#[derive(Default)]
struct Meta { live: Map<String, Value>, ult: i64, visto: HashSet<String>, mirando: HashSet<String>, tiempo: Option<f64> }
static META: Lazy<Mutex<Meta>> = Lazy::new(|| Mutex::new(Meta::default()));
static CAMBIOS: AtomicBool = AtomicBool::new(false);
static ESCRIBE: Mutex<()> = Mutex::new(());

#[derive(Serialize)]
struct Foto<'a> {
    t: i64, ult: i64, live: Map<String, Value>,
    stats: &'a Value, puntos: f64, regalos: &'a Map<String, Value>, likes: &'a Map<String, Value>,
    ultimo: &'a Value, mejor: &'a Value, una_vez: &'a HashMap<String, HashSet<String>>, acumulado: &'a HashMap<String, f64>,
    tiempo: f64, inicio: f64, corre: bool, subasta: &'a Value, batalla: &'a Value, extra: &'a Value, vivo: Value,
}

fn file() -> PathBuf { store::data_dir().join("directo.json") }
pub fn modo(cfg: &Value) -> String { so(&cfg["settings"]["conservar"], "directo") }
/// Algo ha cambiado: se guardará en unos segundos.
pub fn toca() { CAMBIOS.store(true, Ordering::Relaxed); }

fn emite(p: &str) -> bool {
    if p == "tiktok" { return crate::tiktok::status() == "conectado"; }
    let s = pf::status(p);
    s["status"] == "conectado" && s["live"] != json!(false)
}

/// ¿Se está transmitiendo ahora en alguna plataforma?
pub fn en_vivo() -> bool { PLATAFORMAS.into_iter().any(emite) }

// ---------- ¿es el mismo directo? ----------
/// `antes` = lo guardado de esa plataforma; `otras` = otra plataforma sigue en este mismo directo.
fn es_nuevo(antes: &Value, quien: &str, id: Option<&str>, desde: i64, otras: bool) -> bool {
    if antes.is_null() { return !otras; }
    if antes["u"] != quien { return true; }
    let mismo = match id { Some(i) if !antes["id"].is_null() => antes["id"] == i, _ => desde < SIN_HORA };
    !(mismo || otras || desde < CORTE)
}

/// Una plataforma está en directo. `id` = sala u hora de inicio, si se sabe. Si es otro directo, empieza de cero.
pub fn directo(p: &str, quien: &str, id: Option<&str>) {
    // Kick da el nombre unas veces con guion bajo y otras con guion.
    let quien = quien.trim().trim_start_matches('@').to_lowercase().replace('_', "-");
    let emiten: Vec<&str> = PLATAFORMAS.into_iter().filter(|x| *x != p && emite(x)).collect();
    let t = now_ms();
    let nuevo = {
        let mut m = META.lock();
        let antes = m.live.get(p).cloned().unwrap_or(Value::Null);
        if m.visto.contains(p) && antes["u"] == quien && (id.is_none() || antes["id"] == id.unwrap_or("")) { return; }
        let otras = emiten.iter().any(|x| m.visto.contains(*x));
        let nuevo = es_nuevo(&antes, &quien, id, t - m.ult, otras);
        if nuevo { m.live.retain(|k, _| emiten.contains(&k.as_str())); }
        let id = match id { Some(i) => json!(i), None if !nuevo => antes["id"].clone(), None => Value::Null };
        m.live.insert(p.into(), json!({ "u": quien, "id": id }));
        m.visto.insert(p.into()); m.ult = t;
        nuevo
    };
    toca();
    if !nuevo { ST.lock().live_vuelve(); return; }
    {
        let mut st = ST.lock();
        match modo(&st.cfg).as_str() {
            "nunca" => {}
            "siempre" => st.metas_del_live(),
            _ => { let tiempo = META.lock().tiempo.take(); st.directo_nuevo(tiempo); log("Directo nuevo: los tops y contadores empiezan de cero"); }
        }
        st.live_empieza();
    }
    crate::avisos::live();
}

/// Cada 10 s: mientras hay live se apunta hasta cuándo dura; al dejar de haberlo, su resumen.
fn vigila(v: &mut (i64, i64)) {
    let t = now_ms();
    if en_vivo() {
        let mut st = ST.lock(); st.live_sigue();
        if v.0 == 0 { v.1 = t; }
        v.0 = t;
        // De vez en cuando se guarda ya, por si se va la luz.
        if t - v.1 >= 300_000 { v.1 = t; st.historial_guarda(); }
    } else if v.0 > 0 && t - v.0 > 40_000 && !crate::server::reconecta() { v.0 = 0; ST.lock().live_acaba(); }
}

/// Kick y Twitch: al empezar a conectar se olvida lo visto; ya conectados, se mira a qué hora empezó el directo.
pub fn espera(p: &str) { META.lock().visto.remove(p); }
pub fn conecta(p: &str) {
    { let mut m = META.lock(); if m.visto.contains(p) || !m.mirando.insert(p.into()) { return; } }
    let p = p.to_string();
    tokio::spawn(async move {
        if p == "kick" { crate::kick::poll_stream().await } else { crate::twitch::poll_stream().await }
        let visto = { let mut m = META.lock(); m.mirando.remove(&p); m.visto.contains(&p) };
        if !visto && emite(&p) { directo(&p, &js(&pf::status(&p)["channel"]), None); }
    });
}

// ---------- guardar ----------
pub fn guarda() {
    let _uno = ESCRIBE.lock();
    let texto = {
        let st = ST.lock();
        if modo(&st.cfg) == "nunca" { None } else {
            let (live, ult) = { let m = META.lock(); (m.live.clone(), m.ult) };
            serde_json::to_vec(&Foto {
                t: now_ms(), ult, live, stats: &st.stats, puntos: st.session_earned, regalos: &st.top_gifters, likes: &st.top_likers,
                ultimo: &st.lastx, mejor: &st.best, una_vez: &st.once_users, acumulado: &st.like_acc,
                tiempo: st.timer_remaining, inicio: n0(&st.cfg["features"]["timer"]["start"]), corre: st.timer_running,
                subasta: &st.mtch, batalla: &st.battle, extra: &st.extra, vivo: vivo::guarda(),
            }).ok()
        }
    };
    let Some(texto) = texto else { let _ = std::fs::remove_file(file()); return };
    let tmp = file().with_extension("json.tmp");
    let escrito = std::fs::File::create(&tmp).and_then(|mut f| { f.write_all(&texto)?; f.sync_all() });
    if escrito.is_ok() { let _ = std::fs::rename(&tmp, file()); }
}
fn en_directo() {
    let emiten: Vec<&str> = PLATAFORMAS.into_iter().filter(|p| emite(p)).collect();
    let mut m = META.lock();
    if emiten.iter().any(|p| m.visto.contains(*p)) { m.ult = now_ms(); toca(); }
}
/// Guarda cada 10 s si algo cambió.
pub fn start() {
    tokio::spawn(async {
        let mut v = (0, 0);
        loop {
            tokio::time::sleep(Duration::from_secs(10)).await;
            en_directo(); vigila(&mut v);
            if CAMBIOS.swap(false, Ordering::Relaxed) { let _ = tokio::task::spawn_blocking(guarda).await; }
        }
    });
}
pub fn cierra() { en_directo(); { let mut st = ST.lock(); if en_vivo() { st.live_sigue(); } st.historial_guarda(); } guarda(); }

// ---------- recuperar ----------
fn lee() -> Option<Value> { serde_json::from_slice::<Value>(&std::fs::read(file()).ok()?).ok().filter(|g| g["stats"].is_object()) }

/// Al abrir LiveTok: sigue donde se quedó, o empieza de cero si no hay nada guardado.
pub fn abre() {
    let mut st = ST.lock();
    let g = if modo(&st.cfg) == "nunca" { None } else { lee() };
    let Some(g) = g else { st.reset_session(); return };
    {
        let mut m = META.lock();
        m.live = g["live"].as_object().cloned().unwrap_or_default();
        m.ult = n0(&g["ult"]) as i64;
        m.tiempo = Some(n0(&g["tiempo"]));
    }
    st.recupera(&g, now_ms());
    if !st.top_gifters.is_empty() || !st.top_likers.is_empty() { log("Tops y contadores recuperados: siguen donde estaban"); }
}

/// Lo que tiene cuenta atrás sigue con el tiempo que le quedaba, pero solo si LiveTok se cerró un momento.
fn sigue(x: &mut Value, parado: i64) {
    if !truthy(&x["active"]) { return; }
    if parado >= CORTE { x["active"] = json!(false); }
    else if n0(&x["endsAt"]) > 0.0 { x["endsAt"] = json!(n0(&x["endsAt"]) as i64 + parado); }
}

impl State {
    fn recupera(&mut self, g: &Value, t: i64) {
        let parado = (t - n0(&g["t"]) as i64).max(0);
        let mapa = |v: &Value| v.as_object().cloned().unwrap_or_default();
        self.stats = spread(&crate::engine::cero(), g["stats"].clone());
        self.stats["viewers"] = json!(0);
        self.session_earned = n0(&g["puntos"]);
        self.top_gifters = mapa(&g["regalos"]); self.top_likers = mapa(&g["likes"]);
        if g["ultimo"].is_object() { self.lastx = g["ultimo"].clone(); }
        if g["mejor"].is_object() { self.best = g["mejor"].clone(); }
        self.once_users = mapa(&g["una_vez"]).iter().map(|(k, v)| (k.clone(), arr(v).iter().map(js).collect())).collect();
        self.like_acc = mapa(&g["acumulado"]).iter().map(|(k, v)| (k.clone(), n0(v))).collect();
        self.timer_running = truthy(&g["corre"]) && parado < CORTE;
        // Si el temporizador estaba sin estrenar, vale el tiempo inicial que haya ahora en Ajustes.
        if truthy(&g["corre"]) || n0(&g["tiempo"]) != n0(&g["inicio"]) { self.timer_remaining = n0(&g["tiempo"]).max(0.0); }
        if g["subasta"].is_object() { self.mtch = g["subasta"].clone(); sigue(&mut self.mtch, parado); }
        if g["batalla"].is_object() { self.battle = g["batalla"].clone(); sigue(&mut self.battle, parado); }
        let mut extra = json!({ "followers": arr(&g["extra"]["followers"]), "startedAt": g["extra"]["startedAt"] });
        for k in ["vivoIni", "vivoFin", "base", "momento", "clips", "acabado", "retos", "clanes", "ganadores", "tiempo", "jefe", "carrera", "mapa"] { let x = &g["extra"][k]; if !x.is_null() { extra[k] = x.clone(); } }
        if parado < CORTE { for k in ["poll", "frenzy", "bonus"] { let mut x = g["extra"][k].clone(); if x.is_object() { sigue(&mut x, parado); extra[k] = x; } } }
        self.extra = extra;
        vivo::recupera(&g["vivo"]);
        self.push_extras(); self.push_timer(); self.push_match(); self.push_battle(); self.push_stats();
    }

    /// Otro directo: todo a cero. El temporizador, la subasta y la batalla solo si eran los del directo anterior.
    fn directo_nuevo(&mut self, tiempo: Option<f64>) {
        self.reset_session();
        let Some(tiempo) = tiempo else { return };
        if !self.timer_running && self.timer_remaining == tiempo { self.timer_control("reset", 0.0); }
        if !truthy(&self.mtch["active"]) { self.reset_match(); }
        if !truthy(&self.battle["active"]) { self.reset_battle(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const H: i64 = 3_600_000;

    #[test]
    fn mismo_directo_o_no() {
        let a = json!({ "u": "ana", "id": "100" });
        assert!(es_nuevo(&Value::Null, "ana", Some("100"), i64::MAX, false), "la primera vez se borran las pruebas");
        assert!(!es_nuevo(&a, "ana", Some("100"), 9 * H, false), "misma sala aunque pasen horas");
        assert!(es_nuevo(&a, "ana", Some("200"), H, false), "otra sala");
        assert!(!es_nuevo(&a, "ana", Some("200"), 5 * 60_000, false), "se cortó y volvió enseguida");
        assert!(es_nuevo(&a, "luis", Some("200"), 60_000, false), "otra cuenta");
        assert!(!es_nuevo(&Value::Null, "ana", Some("1"), i64::MAX, true), "se suma una plataforma al mismo directo");
        assert!(!es_nuevo(&a, "ana", None, H, false) && es_nuevo(&a, "ana", None, 9 * H, false), "sin saber la hora de inicio");
    }

    #[tokio::test]
    async fn sigue_donde_estaba() {
        let _turno = vivo::TURNO.lock();
        let d = store::de_prueba();
        let regalo = |id: &str, n: i64| json!({ "type": "gift", "user": { "id": id, "nick": id, "avatar": "" }, "gift": { "id": "5655", "name": "Rose", "coins": 1, "count": n } });
        let coins = |id: &str| n0(&ST.lock().top_gifters[id]["coins"]);
        let olvida = |st: &mut State| { st.stats = json!({}); st.top_gifters.clear(); st.top_likers.clear(); st.timer_remaining = 0.0; st.timer_running = false; st.mtch = json!({}); };
        abre();
        directo("tiktok", "@Ana", Some("100"));
        { let mut st = ST.lock(); st.handle(&regalo("eva", 30)); st.handle(&regalo("leo", 5)); st.start_match(&json!("Puja"), 60.0); st.handle(&regalo("leo", 7)); st.timer_control("set", 500.0); st.timer_control("start", 0.0); }
        guarda();
        // Se cierra y se abre: todo igual.
        olvida(&mut ST.lock()); *META.lock() = Meta::default(); abre();
        assert_eq!((coins("eva"), coins("leo")), (30.0, 12.0));
        { let st = ST.lock(); assert_eq!(n0(&st.stats["coins"]), 42.0); assert_eq!(n0(&st.mtch["bids"]["leo"]["coins"]), 7.0); assert!(truthy(&st.mtch["active"]) && st.timer_running && st.timer_remaining == 500.0); }
        // Se conecta al mismo directo: sigue. Horas después, a otro: de cero.
        directo("tiktok", "ana", Some("100")); assert_eq!(coins("eva"), 30.0);
        { let mut m = META.lock(); m.visto.clear(); m.ult -= 9 * H; } ST.lock().timer_control("pause", 0.0);
        directo("tiktok", "ana", Some("200"));
        { let st = ST.lock(); assert!(st.top_gifters.is_empty()); assert_eq!(n0(&st.stats["coins"]), 0.0); assert_eq!(st.timer_remaining, n0(&st.cfg["features"]["timer"]["start"])); }
        // «Siempre»: también en otro directo. «Nunca»: ni al abrir.
        ST.lock().cfg["settings"]["conservar"] = json!("siempre"); ST.lock().handle(&regalo("eva", 9));
        { let mut m = META.lock(); m.visto.clear(); m.ult -= 9 * H; }
        directo("tiktok", "ana", Some("300")); assert_eq!(coins("eva"), 9.0); guarda(); assert!(file().exists());
        ST.lock().cfg["settings"]["conservar"] = json!("nunca"); guarda(); assert!(!file().exists());
        abre(); assert!(ST.lock().top_gifters.is_empty());
        // Un archivo roto no impide abrir.
        ST.lock().cfg["settings"]["conservar"] = json!("directo"); std::fs::write(file(), "{ \"stats\": ").unwrap(); abre(); assert_eq!(n0(&ST.lock().stats["coins"]), 0.0);
        let _ = std::fs::remove_dir_all(d);
    }
}
