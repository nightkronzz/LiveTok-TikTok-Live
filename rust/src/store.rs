//! Persistencia en <datos>/config.json (formato en JSON):
//! ajustes, perfiles con reglas, metas, puntos.
use crate::state::{State, ST};
use crate::util::*;
use once_cell::sync::OnceCell;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static DATA: OnceCell<PathBuf> = OnceCell::new();
pub fn set_paths(data: PathBuf) { let _ = DATA.set(data); }
/// Carpeta propia para las pruebas: la misma para todas, porque solo se puede elegir una vez.
#[cfg(test)]
pub fn de_prueba() -> PathBuf { let d = std::env::temp_dir().join(format!("lt-pruebas-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); set_paths(d.clone()); d }
pub fn data_dir() -> &'static Path { DATA.get().expect("data") }
fn file() -> PathBuf { data_dir().join("config.json") }


/// Ajustes de fábrica de lo que llegó con la 2.5.0 (aparte: todo junto es demasiado para una sola macro).
fn novedades() -> Value {
    json!({
      "settings": { "mcDonde": "", "fuera": { "via": "juego", "rcon": { "host": "", "port": 25575, "password": "" } }, "discord": { "enabled": false, "url": "", "texto": "¡{canal} está en directo! Ven a verlo:\n{enlace}", "mencion": false, "resumen": false },
        "luces": { "on": true, "lista": [] } },
      "clanes": {}, "dias": { "n": 0, "d": "" }, "mascota": { "xp": 0 },
      "features": {
        "pausa": { "key": "", "alSeguir": "sigue" }, "cadenas": [], "retos": [],
        "clip": { "enabled": false, "minCoins": 1000, "espera": 4, "cooldown": 30, "aviso": true, "key": "" },
        "animo": { "enabled": true, "baja": 35, "minimo": 20, "espera": 10 },
        "racha": { "enabled": true, "puntos": 10, "max": 7 },
        "bienvenida": { "enabled": false, "top": 10, "minCoins": 1000, "alerta": true, "text": "¡Bienvenido de nuevo! Puesto {puesto} de quienes más apoyan", "voz": true, "dice": "¡Bienvenido, {nick}!", "sound": "", "rule": "" },
        "logros": { "enabled": true, "puntos": 50, "aviso": true, "list": crate::publico::logros_de_serie() },
        "clanes": { "enabled": false, "libres": true },
        "tienda": { "enabled": false, "list": crate::publico::tienda_de_serie() },
        "juegos": { "auto": false, "cada": 20, "premio": 100, "segundos": 60, "hasta": 100, "tipos": ["trivia", "ahorcado", "numero"], "preguntas": [], "palabras": "", "soloMias": false, "rule": "" },
        "jefe": { "nombre": "Ogro de piedra", "vida": 1000, "sube": 50, "likes": 50, "puntos": 100, "rule": "" },
        "mascota": { "nombre": "Chispa", "especie": "dragon" },
        "energia": { "enabled": false, "nombre": "Energía", "monedas": 1, "likes": 1, "chat": 0.5, "follow": 3, "share": 2, "sub": 15, "baja": 0.6, "adapta": true, "segundos": 10, "rule": "" },
        "carrera": { "meta": 500, "monedas": 10, "premio": 100, "rule": "" },
        "mapa": { "monedas": 3000, "rule": "" },
        "duelo": { "formato": "h", "likes": true, "sonido": true, "volumen": 60, "equipos": [
          { "name": "CHICAS", "gift": "Rose", "super": "Rosa", "superCoins": 10, "palabras": "g, chicas, chica, girl" },
          { "name": "CHICOS", "gift": "TikTok", "super": "Tiny Diny", "palabras": "b, chicos, chico, boy" } ] },
        "tts": { "pronuncia": [] },
        "fidelidad": { "callado": 20 },
        "commands": { "clan": "!clan", "shop": "!tienda", "buy": "!comprar", "streak": "!racha", "time": "!horas", "timeOn": true, "clanOn": true, "shopOn": true, "buyOn": true, "streakOn": true },
        "chatbot": { "templates": {
          "shop": "@{user} tienda: {items}. Escribe {buy} y el número", "shopOk": "@{user} canjeó {item} por {cost} {currency}", "shopNo": "@{user} no se pudo: {reason}",
          "clan": "@{user} está en el clan {clan}, con {points} puntos en este live", "clanNo": "@{user} {reason}. Escribe {clanCmd} y un nombre para entrar en uno",
          "streak": "@{user} llevas {days} lives seguidos, {visits} en total", "time": "@{user} llevas {tiempo} en este canal, en {lives}. Puesto {rank}", "logro": "@{user} consiguió el logro «{logro}» (+{amount} {currency})",
          "ruleNoPoints": "@{user} necesitas {cost} {currency} para eso y tienes {points}",
          "juego": "{texto}", "juegoGana": "@{user} acertó: {respuesta}. Gana {amount} {currency}"
        } }
      }
    })
}
pub fn defaults() -> Value { merge(de_siempre(), novedades()) }
fn de_siempre() -> Value {
    json!({
      "settings": {
        "username": "", "apiKey": "", "mcMode": "java",
        "rcon": { "host": "127.0.0.1", "port": 25575, "password": "" },
        "bedrockPort": 19131, "minecraftPlayer": "@p",
        "obs": { "enabled": false, "host": "127.0.0.1", "port": 4455, "password": "" },
        "pointsPerCoin": 10, "pointsPerFollow": 50, "pointsPerShare": 20, "pointsPerLikes": 1,
        "ttsVoice": "", "ttsRate": 0, "ttsChatAll": false, "maxRepeat": 30, "conservar": "directo", "blocked": [], "silenciados": [],
        "flotante": { "usado": false, "auto": false, "x": null, "y": null, "w": 0, "h": 0, "fondo": 82, "letra": 14, "privado": true, "oficial": { "tiktok": false, "kick": false, "twitch": false }, "sitios": {}, "keyVer": "Ctrl+Alt+C", "keyFantasma": "Ctrl+Alt+X",
          "ver": { "follows": true, "shares": true, "likes": false, "regalos": true, "entra": true } },
        "lan": { "enabled": false, "token": "", "ip": "" },
        "agent": { "keys": "auto", "tts": "local" },
        "mcChat": { "enabled": true, "gifts": true, "follows": true },
        "server": { "ram": 4, "version": "", "motd": "LiveTok Server", "gamemode": "survival", "difficulty": "normal" }
      },
      "goals": [
        { "id": "likes", "label": "Meta de likes", "metric": "likes", "target": 10000 },
        { "id": "coins", "label": "Meta de monedas", "metric": "coins", "target": 1000 },
        { "id": "follows", "label": "Meta de seguidores", "metric": "follows", "target": 50 }
      ],
      "wheels": [
        { "id": "ruleta", "name": "Ruleta del caos", "segments": [
          { "label": "💣 TNT", "color": "#ef4444", "command": "execute at {player} run summon tnt ~ ~2 ~ {fuse:40}" },
          { "label": "🧟 Zombis", "color": "#22c55e", "command": "execute at {player} run summon zombie ~2 ~ ~" },
          { "label": "🍗 Comida", "color": "#f59e0b", "command": "give {player} minecraft:cooked_beef 8" },
          { "label": "⚡ Rayo", "color": "#3b82f6", "command": "execute at {player} run summon lightning_bolt ~2 ~ ~" },
          { "label": "💎 Diamante", "color": "#06b6d4", "command": "give {player} minecraft:diamond 1" },
          { "label": "🙈 Ceguera", "color": "#a855f7", "command": "effect give {player} minecraft:blindness 8 0" }
        ] }
      ],
      "profiles": [], "activeProfile": "principal", "points": {}, "txlog": [], "overlays": { "all": null, "d": {} },
      "features": {
        "currency": "puntos", "pointsPerChatMinute": 1, "subMultiplier": 1.5, "levelBase": 100, "levelMult": 1.25, "resetSessionGoals": true,
        "tts": {
          "enabled": false, "voice": "", "randomVoice": false, "rate": 0, "pitch": "medium", "volume": 100, "tiktokVoices": false,
          "who": "all", "minLevel": 0, "topGifters": 3, "list": [],
          "platforms": {
            "tiktok": { "on": true, "who": ["all"], "fanLevel": 1 },
            "kick": { "on": true, "who": ["all"] },
            "twitch": { "on": true, "who": ["all"], "subTier": 1 }
          },
          "mode": "all", "command": "!tts", "cost": 0,
          "special": [], "userCooldown": 0, "cola": 40, "emojis": true, "maxLength": 150, "filterSpam": true, "filterMentions": true, "filterCommands": true,
          "template": "{nick} dice: {comment}",
          "thanks": { "on": false, "minCoins": 1, "text": "¡Muchas gracias {nick} por tu regalo, {regalo}!\n¡{nick}, gracias por {regalo}!\n¡Mil gracias por el apoyo, {nick}!" }
        },
        "sounds": { "enabled": true, "simultaneous": false, "maxQueue": 10, "list": [] },
        "commands": { "help": "!ayuda", "score": "!puntos", "send": "!dar", "spin": "!girar", "drop": "!coger", "list": "!comandos",
          "helpOn": true, "scoreOn": true, "sendOn": true, "spinOn": true, "dropOn": true, "listOn": true,
          "songPlay": "!cancion", "songRevoke": "!quitar", "songSkip": "!saltar" },
        "chatbot": {
          "enabled": false, "kick": false, "twitch": false, "voz": false, "sessionId": "", "ttTargetIdc": "", "maxPerMinute": 5, "off": [],
          "templates": {
            "help": "@{user} comandos: {score} para ver tus {currency} · {send} [cantidad] [@usuario] para regalar · {spin} para girar la ruleta · {list} para ver más",
            "list": "@{user} comandos disponibles: {commands}",
            "scoreTop": "@{user} tienes {points} {currency} (nivel {level}) y vas en el puesto #{rank}",
            "score": "@{user} tienes {points} {currency} (nivel {level})",
            "sendOk": "@{user} le diste {amount} {currency} a @{target}",
            "sendFail": "@{user} no se pudo enviar: {reason}",
            "spinNoPoints": "@{user} necesitas {cost} {currency} para girar",
            "spinWait": "@{user} espera {minutes} min para volver a girar",
            "spinWin": "@{user} ganó {amount} {currency} en la ruleta",
            "dropGot": "@{user} atrapó {amount} {currency}",
            "levelUp": "🎉 @{user} subió al nivel {level}",
            "song": "@{user} 🎵 {result}",
            "welcome": ""
          }
        },
        "likeathon": { "decay": false, "percent": 10 },
        "timer": { "start": 600, "perCoin": 1, "perSub": 60, "perFollow": 10, "perShare": 5, "perLike": 0.05, "perChat": 0, "multOn": false, "multiplier": 2, "expireRule": "", "step": 60, "keyToggle": "", "keyPlus": "", "keyMinus": "" },
        "days": { "auto": true, "day": 1, "date": "", "hour": "00:00", "total": 0 },
        "wheelGame": { "enabled": true, "cost": 50, "maxWin": 100, "jackpot": 500, "jackpotRule": "", "cooldown": 1, "custom": false, "fields": [], "bet": false, "maxBet": 1000 },
        "drop": { "value": 10, "count": 10, "timeout": 60, "onePerUser": true, "auto": false, "interval": 15 },
        "battle": { "duration": 180, "auto": true, "teams": [{ "name": "Equipo Rosa", "color": "#ec4899", "gift": "Rose" }, { "name": "Equipo GG", "color": "#22d3ee", "gift": "GG" }] },
        "match": { "title": "Subasta", "duration": 120 },
        "intervals": [],
        "screens": [10, 10, 10, 10, 10, 10, 10, 10],
        "customGoals": [
          { "id": "c1", "label": "Meta personalizada 1", "value": 0, "target": 100, "onReach": "none", "step": 100, "rule": "" },
          { "id": "c2", "label": "Meta personalizada 2", "value": 0, "target": 100, "onReach": "none", "step": 100, "rule": "" },
          { "id": "c3", "label": "Meta personalizada 3", "value": 0, "target": 100, "onReach": "none", "step": 100, "rule": "" }
        ],
        "customGoalPoll": false, "counters": [], "counterReset": true, "counterPoll": false,
        "social": [{ "icon": "📸", "text": "@tu_instagram" }, { "icon": "▶", "text": "youtube.com/@tucanal" }, { "icon": "💬", "text": "discord.gg/tuserver" }],
        "followersLabel": "Seguidores",
        "streamerbot": { "enabled": false, "host": "127.0.0.1", "port": 8080, "password": "" },
        "eventApi": { "enabled": true, "port": 21213 },
        "wins": { "win": 0, "lose": 0, "target": 5, "rule": "", "autoReset": false, "keyWin": "Alt+Equal", "keyLose": "Alt+Minus", "history": [] },
        "frenzy": { "auto": false, "spike": 300, "target": 5000, "seconds": 30, "rule": "" },
        "ranks": [
          { "name": "Bronce", "coins": 10, "color": "#cd7f32" }, { "name": "Plata", "coins": 100, "color": "#cbd5e1" },
          { "name": "Oro", "coins": 500, "color": "#fbbf24" }, { "name": "Platino", "coins": 1000, "color": "#67e8f9" },
          { "name": "Diamante", "coins": 5000, "color": "#a78bfa" }, { "name": "Leyenda", "coins": 20000, "color": "#f472b6" }
        ],
        "polls": [ { "question": "¿Qué hacemos ahora?", "seconds": 60, "options": [ { "text": "Seguir jugando" }, { "text": "Reto difícil" }, { "text": "Cambiar de juego" } ] } ],
        "spinners": [ { "id": "sp1", "name": "Cofre del caos", "seconds": 6, "items": [
          { "label": "Zombi", "icon": "🧟", "rarity": "common", "rule": "" }, { "label": "Comida", "icon": "🍗", "rarity": "common", "rule": "" },
          { "label": "TNT", "icon": "💣", "rarity": "rare", "rule": "" }, { "label": "Rayo", "icon": "⚡", "rarity": "rare", "rule": "" },
          { "label": "Warden", "icon": "👹", "rarity": "epic", "rule": "" }, { "label": "Diamantes", "icon": "💎", "rarity": "legendary", "rule": "" }
        ] } ],
        "spotify": { "source": "", "maxMinutes": 8, "links": false, "seguir": false, "clientId": "", "windowsSource": true, "playOn": true, "playCost": 0, "skipOn": true, "skipCost": 0, "skipRequested": false, "explicit": false, "maxQueue": 20, "maxPerUser": 3, "who": "all", "alwaysShow": true }
      }
    })
}

/// Mezcla en profundidad objetos simples (los arrays guardados sustituyen a los por defecto).
pub fn merge(def: Value, saved: Value) -> Value {
    match (def, saved) {
        (Value::Object(mut d), Value::Object(s)) => {
            // insert sobre una clave existente conserva su posición (igual que { ...def } en JS).
            for (k, v) in s { let dv = d.get(&k).cloned().unwrap_or(Value::Null); d.insert(k, if dv.is_object() { merge(dv, v) } else { v }); }
            Value::Object(d)
        }
        (_, s) => s,
    }
}

pub fn uid(p: &str) -> String { format!("{}-{}{}", p, to36(now_ms()), rand_hex(2)) }

fn read_preset(id: &str) -> anyhow::Result<Value> {
    let name = Path::new(id).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let text = crate::assets::text(&format!("presets/{name}.json")).ok_or_else(|| anyhow::anyhow!("Preset no encontrado"))?;
    Ok(serde_json::from_str(&text)?)
}

/// Hasta la 1.9.0 «quién» valía para todas las plataformas: seguidores, suscriptores y moderadores pasan a cada una.
pub fn tts_by_platform(t: &mut Value) {
    // Hasta la 2.2.5 solo podían esperar 5 mensajes y los demás se perdían; se respeta a quien lo hubiera cambiado.
    if let Some(n) = t.as_object_mut().and_then(|m| m.remove("maxQueue")) { if num(&n) > 0.0 && num(&n) != 5.0 { t["cola"] = n; } }
    let w = js(&t["who"]);
    if !["followers", "subscribers", "moderators"].contains(&w.as_str()) { return; }
    for p in ["tiktok", "kick", "twitch"] { t["platforms"][p]["who"] = json!([w]); }
    t["who"] = json!("all");
}

/// Hasta la 2.7.0 un solo interruptor valía para escribir en TikTok y en Twitch.
pub fn respuestas_por_plataforma(guardado: &mut Value) {
    if let Some(c) = guardado.pointer_mut("/features/chatbot").filter(|c| c.is_object() && c.get("twitch").is_none()) { c["twitch"] = json!(truthy(&c["enabled"])); }
}

#[cfg(test)]
#[test]
fn escribir_en_cada_chat_por_separado() {
    let mut v = json!({ "features": { "chatbot": { "enabled": true } } }); respuestas_por_plataforma(&mut v); assert_eq!(v["features"]["chatbot"]["twitch"], json!(true));
    v["features"]["chatbot"]["twitch"] = json!(false); respuestas_por_plataforma(&mut v); assert_eq!(v["features"]["chatbot"]["twitch"], json!(false));
    let mut v = json!({ "features": { "chatbot": {} } }); respuestas_por_plataforma(&mut v); assert_eq!(v["features"]["chatbot"]["twitch"], json!(false)); respuestas_por_plataforma(&mut json!({}));
}

/// Hasta la 2.5.0 solo había un RCON. Si apuntaba a un servidor que no creó LiveTok, sigue valiendo desde su sitio nuevo.
pub fn donde_juega(s: &mut Value, creado: bool) {
    if ["pc", "fuera"].contains(&js(&s["mcDonde"]).as_str()) { return; }
    let h = js(&s["rcon"]["host"]).trim().to_lowercase(); let aqui = ["127.0.0.1", "localhost", "::1", "", "null"].contains(&h.as_str());
    if truthy(&s["rcon"]["password"]) && (!aqui || !creado) { s["fuera"] = json!({ "via": "rcon", "rcon": s["rcon"] }); s["mcDonde"] = json!("fuera"); } else { s["mcDonde"] = json!("pc"); }
}

/// Carga (o crea) la configuración. Se llama una vez al arrancar.
pub fn load_config() -> Value {
    let _ = std::fs::create_dir_all(data_dir());
    let disco = std::fs::read(file()).ok();
    let saved: Option<Value> = disco.as_deref().and_then(|s| serde_json::from_slice(s).ok()).filter(Value::is_object);
    // El archivo está, pero no se puede leer (un apagón, el disco lleno…): se sigue con la última copia buena.
    let saved = if disco.is_some() && saved.is_none() { crate::copias::rescata() } else { saved };
    if let Some(s) = &saved { crate::copias::al_abrir(s); }
    let st = prepara(saved.unwrap_or_else(|| json!({})));
    write(&texto(&st), turno());
    st
}
/// Pone al día unos ajustes guardados: añade lo que falte y convierte lo de versiones anteriores.
pub fn prepara(mut saved: Value) -> Value {
    respuestas_por_plataforma(&mut saved);
    let mut st = merge(defaults(), saved);
    tts_by_platform(&mut st["features"]["tts"]);
    let srv = data_dir().join("minecraft-server"); donde_juega(&mut st["settings"], srv.join("livetok.json").exists() || srv.join("paper.jar").exists());
    // Las metas antiguas pasan a tener comportamiento al alcanzarse.
    if let Some(goals) = st["goals"].as_array_mut() {
        for gl in goals {
            if gl.get("onReach").map_or(true, |v| v.is_null()) { gl["onReach"] = json!("none"); }
            if gl.get("step").map_or(true, |v| v.is_null()) { gl["step"] = gl["target"].clone(); }
            if gl.get("rule").map_or(true, |v| v.is_null()) { gl["rule"] = json!(""); }
        }
    }
    if !truthy(&st["settings"]["lan"]["token"]) { st["settings"]["lan"]["token"] = json!(rand_b64url(9)); }
    if truthy(&st["settings"]["ttsChatAll"]) {
        st["features"]["tts"]["enabled"] = json!(true);
        if !truthy(&st["features"]["tts"]["voice"]) { st["features"]["tts"]["voice"] = st["settings"]["ttsVoice"].clone(); }
        st["features"]["tts"]["rate"] = st["settings"]["ttsRate"].clone();
        if let Some(m) = st["settings"].as_object_mut() { m.remove("ttsChatAll"); }
    }
    if arr(&st["profiles"]).is_empty() {
        let rules = if st["rules"].is_array() { st["rules"].clone() } else {
            Value::Array(read_preset("basico-alertas").map(|p| arr(&p["rules"]).iter().map(|r| spread(r, json!({ "id": uid("r") }))).collect()).unwrap_or_default())
        };
        st["profiles"] = json!([{ "id": "principal", "name": "Principal", "color": "#a855f7", "rules": rules }]);
        st["activeProfile"] = json!("principal");
    }
    if let Some(m) = st.as_object_mut() { m.remove("rules"); }
    let act = js(&st["activeProfile"]);
    if !arr(&st["profiles"]).iter().any(|p| js(&p["id"]) == act) { st["activeProfile"] = st["profiles"][0]["id"].clone(); }
    st
}

/// Índice del perfil activo.
pub fn active_idx(cfg: &Value) -> usize {
    let act = js(&cfg["activeProfile"]);
    arr(&cfg["profiles"]).iter().position(|p| js(&p["id"]) == act).unwrap_or(0)
}
pub fn active_rules(cfg: &Value) -> &Value { &cfg["profiles"][active_idx(cfg)]["rules"] }
pub fn active_rules_mut(cfg: &mut Value) -> &mut Value { let i = active_idx(cfg); &mut cfg["profiles"][i]["rules"] }

fn texto(cfg: &Value) -> Vec<u8> { serde_json::to_vec(cfg).unwrap_or_default() }
/// Cada guardado lleva un número: si uno tarda, no puede pisar a otro más nuevo.
static TURNO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn turno() -> u64 { TURNO.fetch_add(1, Ordering::SeqCst) + 1 }
fn write(t: &[u8], n: u64) {
    static ESCRITO: parking_lot::Mutex<u64> = parking_lot::Mutex::new(0);
    let mut e = ESCRITO.lock();
    if n < *e || t.is_empty() { return; }
    match crate::copias::escribe(&file(), t) { Ok(()) => *e = n, Err(x) => eprintln!("No se pudieron guardar los ajustes: {x}") }
}
static DIRTY: AtomicBool = AtomicBool::new(false);
/// Guarda ya.
pub fn save_now(st: &State) { DIRTY.store(false, Ordering::SeqCst); write(&texto(&st.cfg), turno()); crate::teclas_mira(st); }
/// Guarda en unos segundos: en un live los puntos cambian sin parar y basta con escribirlos de vez en cuando.
pub fn save() {
    if DIRTY.swap(true, Ordering::SeqCst) { return; }
    tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(4000)).await;
        if !DIRTY.swap(false, Ordering::SeqCst) { return; }
        // Se escribe fuera del cerrojo: el disco no frena el live.
        let (t, n) = { let st = ST.lock(); (texto(&st.cfg), turno()) };
        let _ = tokio::task::spawn_blocking(move || write(&t, n)).await;
    });
}
/// Al salir.
pub fn flush() { if let Some(st) = once_cell::sync::Lazy::get(&ST) { let st = st.lock(); save_now(&st); } }

// ---------- presets ----------
pub fn list_presets() -> Value {
    // Mismo orden que el explorador de Windows / readdir: por nombre de archivo completo (con «.json»).
    let ids: Vec<String> = crate::assets::presets().into_iter().filter(|f| f.ends_with(".json"))
        .map(|f| f.trim_start_matches("presets/").trim_end_matches(".json").to_string()).collect();
    Value::Array(ids.into_iter().filter_map(|id| {
        let p = read_preset(&id).ok()?;
        Some(json!({
            "id": id, "name": p["name"], "game": so(&p["game"], "General"), "icon": so(&p["icon"], "🎮"),
            "description": p["description"], "requirements": so(&p["requirements"], ""), "tags": if p["tags"].is_array() { p["tags"].clone() } else { json!([]) },
            "hasSetup": !arr(&p["setup"]).is_empty(), "count": arr(&p["rules"]).len(),
            "sounds": p["sounds"].as_object().map_or(0, |m| m.len()),
            "rules": arr(&p["rules"]).iter().map(|r| json!({ "name": r["name"], "trigger": r["trigger"] })).collect::<Vec<_>>()
        }))
    }).collect())
}
pub fn preset_rules(id: &str) -> anyhow::Result<Vec<Value>> {
    Ok(arr(&read_preset(id)?["rules"]).iter().map(|r| spread(r, json!({ "id": uid("r") }))).collect())
}
pub fn preset_sounds(id: &str) -> Map<String, Value> { read_preset(id).ok().and_then(|p| p["sounds"].as_object().cloned()).unwrap_or_default() }
pub fn preset_timer(id: &str) -> Option<Value> { read_preset(id).ok().map(|p| p["timer"].clone()).filter(|t| t.is_object()) }
/// Juego de Roblox al que pertenece el preset.
pub fn preset_roblox(id: &str) -> Option<String> { read_preset(id).ok().map(|p| js(&p["roblox"])).filter(|g| !g.is_empty() && g != "null") }
pub fn preset_setup(id: &str) -> Vec<String> { read_preset(id).map(|p| arr(&p["setup"]).iter().map(js).collect()).unwrap_or_default() }

#[cfg(test)]
mod pruebas_donde {
    use super::*;
    #[test]
    fn el_rcon_de_antes_sigue_valiendo() {
        let ve = |host: &str, pass: &str, creado: bool, donde: &str| { let mut s = json!({ "mcDonde": donde, "fuera": { "via": "juego", "rcon": { "host": "" } }, "rcon": { "host": host, "port": 25575, "password": pass } }); donde_juega(&mut s, creado); (js(&s["mcDonde"]), js(&s["fuera"]["via"]), js(&s["fuera"]["rcon"]["host"])) };
        let t = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(ve("127.0.0.1", "", false, ""), t("pc", "juego", ""), "recién instalado");
        assert_eq!(ve("127.0.0.1", "abc", true, ""), t("pc", "juego", ""), "con el servidor de LiveTok");
        assert_eq!(ve("192.168.1.20", "abc", true, ""), t("fuera", "rcon", "192.168.1.20"), "con uno en otro PC");
        assert_eq!(ve("127.0.0.1", "abc", false, ""), t("fuera", "rcon", "127.0.0.1"), "con uno propio en este PC");
        assert_eq!(ve("192.168.1.20", "abc", false, "pc"), t("pc", "juego", ""), "lo que ya eligió no se toca");
    }
}

pub fn save_gifts(gifts: &Value) {
    if !arr(gifts).is_empty() { let _ = std::fs::write(data_dir().join("gifts.json"), gifts.to_string()); }
}
