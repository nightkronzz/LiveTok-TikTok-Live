//! Estado compartido de LiveTok. Lo que vive en memoria (motor de reglas,
//! usuarios, funciones) está aquí, protegido por un único cerrojo que nunca se mantiene durante un `await`.
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use tokio::sync::broadcast;

pub struct Job { pub action: Value, pub ev: Value, pub rule: String, pub unit: usize }

pub struct Drop { pub left: i64, pub value: f64, pub until: i64, pub one_per_user: bool, pub takers: HashSet<String> }

/// Lo que solo hace falta mientras LiveTok está abierto (retos.rs, publico.rs, minijuegos.rs y escena.rs).
#[derive(Default)]
pub struct Rt {
    pub cadenas: HashMap<String, HashMap<usize, i64>>, // regla en cadena y persona → qué regalos llegaron y cuándo
    pub clip: i64, pub animo: i64, pub idea: String,
    pub tops: bool, pub clanes: bool,                  // hay cambios por mandar
    pub tienda: HashMap<String, i64>, pub letras: HashMap<String, i64>, pub vistas: VecDeque<String>, pub juego: i64,
    pub escena: std::collections::BTreeSet<&'static str>,
    pub vistos: HashMap<String, i64>,                  // última señal de cada persona en este live (fidelidad.rs)
    pub disparos: HashMap<String, u64>,                // cuántas veces saltó cada regla en este live
}

pub struct State {
    pub cfg: Value,
    // motor
    pub stats: Value,
    pub top_gifters: Map<String, Value>,
    pub top_likers: Map<String, Value>,
    pub cooldowns: HashMap<String, i64>,
    pub user_cooldowns: HashMap<String, i64>,
    pub once_users: HashMap<String, HashSet<String>>,
    pub like_acc: HashMap<String, f64>,
    pub like_rest: HashMap<String, f64>, // likes que aún no llegan a un punto
    pub queue: VecDeque<Job>,
    pub running: bool,
    // usuarios
    pub session_earned: f64,
    // funciones
    pub lastx: Value,
    pub best: Value,
    pub timer_remaining: f64,
    pub timer_running: bool,
    pub drop: Option<Drop>,
    pub mtch: Value,            // { active, title, endsAt, bids:{}, winner }
    pub battle: Value,          // { active, endsAt, scores:[], winner, auto, next }
    pub battle_combo: HashMap<String, f64>, // rachas en marcha: cuánto se ha sumado ya de cada una
    pub duelo: crate::duelo::Duelo, // chicas contra chicos
    pub thanks: Vec<Value>,     // regalos que la voz todavía no ha agradecido
    pub spin_cd: HashMap<String, i64>,
    pub tts_cd: HashMap<String, i64>,
    pub chat_minute: HashMap<String, i64>,
    pub bot_sent: HashMap<&'static str, Vec<i64>>, // respuestas escritas en cada plataforma en el último minuto
    pub bot_log: Vec<Value>,
    pub tts_log: Vec<Value>,
    pub last_interval: HashMap<String, i64>,
    pub followers: f64,
    pub voices: Vec<String>,
    pub last_auto_drop: i64,
    pub live: bool,             // ¿conectado a TikTok? (isLive)
    pub pausa: bool,            // todo parado: acciones, sonidos y voz
    pub rt: Rt,
    pub extra: Value,           // encuesta, sprint de likes, bonus, PK, últimos seguidores… (extras.rs)
}

pub static ST: Lazy<Mutex<State>> = Lazy::new(|| Mutex::new(nuevo(crate::store::load_config())));
pub fn nuevo(cfg: Value) -> State {
    let start = n0(&cfg["features"]["timer"]["start"]);
    let title = cfg["features"]["match"]["title"].clone();
    State {
        cfg,
        stats: json!({}), top_gifters: Map::new(), top_likers: Map::new(),
        cooldowns: HashMap::new(), user_cooldowns: HashMap::new(), once_users: HashMap::new(), like_acc: HashMap::new(), like_rest: HashMap::new(),
        queue: VecDeque::new(), running: false, session_earned: 0.0,
        lastx: json!({}), best: json!({ "gift": null, "streak": null }),
        timer_remaining: start, timer_running: false, drop: None,
        mtch: json!({ "active": false, "endsAt": 0, "bids": {}, "title": title, "winner": null }),
        battle: json!({ "active": false, "endsAt": 0, "scores": [], "winner": null }), battle_combo: HashMap::new(), duelo: Default::default(), thanks: vec![],
        spin_cd: HashMap::new(), tts_cd: HashMap::new(), chat_minute: HashMap::new(),
        bot_sent: HashMap::new(), bot_log: vec![], tts_log: vec![], last_interval: HashMap::new(),
        followers: 0.0, voices: vec![], last_auto_drop: 0, live: false, pausa: false, rt: Rt::default(), extra: json!({}),
    }
}

// ---------- difusión al panel y a los overlays ----------
pub static BUS: Lazy<broadcast::Sender<Arc<str>>> = Lazy::new(|| broadcast::channel(4096).0);
pub static LOGS: Lazy<Mutex<VecDeque<Value>>> = Lazy::new(|| Mutex::new(VecDeque::new()));

pub fn broadcast(msg: Value) { let _ = BUS.send(Arc::from(msg.to_string())); }

pub fn log(text: impl Into<String>) {
    let text = text.into();
    let entry = json!({ "t": now_ms(), "text": text });
    { let mut l = LOGS.lock(); l.push_back(entry.clone()); if l.len() > 300 { l.pop_front(); } }
    println!("{text}");
    broadcast(json!({ "kind": "log", "entry": entry }));
}
pub fn logs() -> Value { Value::Array(LOGS.lock().iter().cloned().collect()) }
