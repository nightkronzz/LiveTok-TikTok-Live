//! Compartir reglas y diseños con un código, y la comunidad donde se publican (supabase/comunidad.sql).
//!
//! Un código es «LT1.» + JSON comprimido. Puede venir de cualquiera, así que al crearlo y también al leerlo pasa por la
//! misma limpieza: solo quedan los campos conocidos y las acciones que no pueden salir del juego ni del directo.
//! Fuera quedan los webhooks, Streamer.bot, OBS, las imágenes de internet, los enlaces, los atajos con Ctrl o Alt y los
//! comandos de Minecraft que administran el servidor.
use crate::state::{log, ST};
use crate::util::*;
use crate::{cloud, store};
use base64::engine::{general_purpose::URL_SAFE_NO_PAD, Engine};
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};

const MARCA: &str = "LT1.";
/// Lo mismo que admite el servidor de la comunidad.
const MAX_CODIGO: usize = 60_000;
const MAX_ABIERTO: u64 = 1_500_000;
const MAX_REGLAS: usize = 150;

// ===================================================================== código
fn cierra(v: &Value) -> anyhow::Result<String> {
    let mut e = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::best());
    e.write_all(v.to_string().as_bytes())?;
    let c = format!("{MARCA}{}", URL_SAFE_NO_PAD.encode(e.finish()?));
    if c.len() > MAX_CODIGO { anyhow::bail!("Son demasiadas reglas para un solo código. Elige menos."); }
    Ok(c)
}
fn abre(codigo: &str) -> anyhow::Result<Value> {
    let c: String = codigo.chars().filter(|c| !c.is_whitespace()).collect();
    let mal = || anyhow::anyhow!("Ese código no es de LiveTok o está incompleto");
    let c = c.strip_prefix(MARCA).ok_or_else(mal)?;
    if c.len() > MAX_CODIGO { return Err(mal()); }
    let b = URL_SAFE_NO_PAD.decode(c).map_err(|_| mal())?;
    let mut t = vec![];
    flate2::read::ZlibDecoder::new(&b[..]).take(MAX_ABIERTO + 1).read_to_end(&mut t).map_err(|_| mal())?;
    if t.len() as u64 > MAX_ABIERTO { return Err(mal()); }
    serde_json::from_slice(&t).map_err(|_| mal())
}

// ===================================================================== limpieza
/// Qué se acepta en un campo.
enum Q { Texto(usize), Lineas(usize, usize), Num(f64, f64), Si, Uno(&'static [&'static str]), Sonido, Voz, Mc, Teclas, Ref(char), Forma(&'static str) }
use Q::*;

const PLATAFORMAS: &[&str] = &["tiktok", "kick", "twitch"];
fn campos(tipo: &str) -> Option<&'static [(&'static str, Q)]> {
    const PANTALLA: (&str, Q) = ("screen", Num(1.0, 8.0));
    Some(match tipo {
        "alert" => &[("title", Texto(80)), ("text", Texto(200)), ("image", Uno(&["gift", ""])), ("sound", Sonido), ("duration", Num(1.0, 30.0)), ("style", Uno(&["default", "gift", "follow", "share", "danger", "info", "gold"])), ("wait", Si), PANTALLA],
        "effect" => &[("effect", Uno(&["confetti", "rain", "hearts", "fireworks", "shake", "flash"])), ("amount", Num(1.0, 10.0)), PANTALLA],
        "sound" => &[("file", Sonido), ("volume", Num(0.0, 1.0)), PANTALLA],
        "media" => &[("url", Uno(&["jumpscare"])), ("sound", Sonido), ("duration", Num(1.0, 15.0)), ("volume", Num(0.0, 1.0)), ("fullscreen", Si), ("wait", Si), PANTALLA],
        "tts" => &[("text", Texto(200)), ("voice", Voz)],
        "minecraft" => &[("command", Mc), ("repeat", Num(1.0, 64.0)), ("delayMs", Num(0.0, 10_000.0))],
        "keys" => &[("keys", Teclas), ("holdMs", Num(10.0, 5_000.0)), ("delayMs", Num(0.0, 10_000.0))],
        "wheel" => &[("wheel", Ref('w')), ("spinSeconds", Num(1.0, 20.0)), PANTALLA],
        "spinner" => &[("spinner", Ref('s')), PANTALLA],
        "roblox" => &[("accion", Forma(r"^[a-z]{2,16}$")), ("cantidad", Num(1.0, 500.0)), ("estilo", Forma(r"^[a-z]{2,16}$"))],
        "points" => &[("amount", Num(-100_000.0, 100_000.0))],
        "wait" => &[("ms", Num(0.0, 120_000.0))],
        "timer" => &[("op", Uno(&["add", "start", "pause", "toggle", "reset", "set"])), ("seconds", Num(-86_400.0, 86_400.0)), ("per", Uno(&["", "coin", "viewer", "count"]))],
        "goal" => &[("goal", Forma(r"^c\d{1,2}$")), ("op", Uno(&["add", "sub", "set", "reset"])), ("amount", Num(-1e6, 1e6)), ("useCount", Si)],
        "drop" => &[("count", Num(1.0, 50.0)), ("value", Num(1.0, 1_000.0)), ("timeout", Num(5.0, 600.0))],
        "chat" => &[("text", Texto(150))],
        "battle" => &[("op", Uno(&["start", "stop", "reset"])), ("seconds", Num(10.0, 3_600.0))],
        "wins" => &[("op", Uno(&["win", "lose", "unwin", "unlose", "reset"])), ("amount", Num(1.0, 100.0))],
        "poll" => &[("op", Uno(&["start", "close"])), ("question", Texto(100)), ("options", Lineas(8, 60)), ("seconds", Num(10.0, 900.0))],
        "frenzy" => &[("op", Uno(&["start", "stop"])), ("target", Num(10.0, 1e6)), ("seconds", Num(5.0, 600.0)), ("rule", Ref('r'))],
        "bonus" => &[("op", Uno(&["start", "stop"])), ("mult", Num(1.0, 10.0)), ("seconds", Num(5.0, 3_600.0))],
        "captcha" => &[("captcha", Uno(&["random", "checkbox", "runaway", "images", "endless", "slider", "rotate", "text", "math"])), ("window", Si)],
        "rule" => &[("rule", Ref('r'))],
        "clip" => &[("name", Texto(40))],
        "luces" => &[("color", Forma(r"^(?:#[0-9a-fA-F]{6}|azar|monedas)$")), ("efecto", Uno(&["fijo", "parpadeo", "respira", "arcoiris", "sirena", "fiesta"])), ("brillo", Num(1.0, 100.0)), ("segundos", Num(0.0, 600.0))],
        "destaca" => &[("seconds", Num(0.0, 600.0))],
        "mcvoto" => &[("seconds", Num(10.0, 900.0)), ("cuantos", Num(2.0, 6.0))],
        "mcmodo" => &[("modo", Forma(r"^[a-z0-9]{2,20}$")), ("op", Uno(&["start", "stop", "reset"]))],
        "juego" => &[("juego", Uno(&["azar", "trivia", "ahorcado", "numero"]))],
        _ => return None,
    })
}
/// Sin estos campos la acción no hace nada: se quita entera.
fn hace_falta(tipo: &str) -> &'static [&'static str] {
    match tipo { "sound" => &["file"], "media" => &["url"], "tts" | "chat" => &["text"], "minecraft" => &["command"], "keys" => &["keys"], "wheel" => &["wheel"], "spinner" => &["spinner"], "roblox" => &["accion"], "mcmodo" => &["modo"], "goal" => &["goal"], "rule" => &["rule"], _ => &[] }
}
const DISPARO: &[(&str, Q)] = &[("gift", Texto(60)), ("giftCoins", Num(0.0, 1e6)), ("minCoins", Num(0.0, 1e6)), ("likes", Num(1.0, 1e6)), ("command", Texto(40)), ("platform", Uno(PLATAFORMAS)), ("reward", Texto(60)), ("minViewers", Num(0.0, 1e6)), ("maxCoins", Num(0.0, 1e6)),
    ("metrica", Uno(crate::momentos::METRICAS)), ("valor", Num(1.0, 1e9)), ("repite", Si), ("monedas", Num(1.0, 1e6)), ("momento", Uno(&["empieza", "acaba"]))];
const REGLA: &[(&str, Q)] = &[("name", Texto(60)), ("enabled", Si), ("cooldown", Num(0.0, 86_400.0)), ("userCooldown", Num(0.0, 86_400.0)), ("oncePerUser", Si), ("minQuantity", Num(1.0, 1e5)), ("perUnit", Si), ("cost", Num(0.0, 1e6)), ("fallback", Si), ("chance", Num(1.0, 100.0))];
const TIPOS: &[&str] = &["gift", "like", "follow", "share", "chat", "join", "subscribe", "redeem", "raid", "hito", "suma", "live"];

/// Quita lo que no se ve, los enlaces y lo que sobra.
fn texto(s: &str, max: usize) -> String {
    static RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)\b(?:[a-z]{2,12}://|www\.)\S+|\b[a-z0-9-]+(?:\.[a-z0-9-]+)*\.(?:com|net|org|gg|io|me|tv|xyz|link|app|site|shop|store|live|top|ru|cn|ly|co|info|biz|online|club|dev)\b(?:/\S*)?").unwrap());
    let s: String = s.chars().filter(|c| !c.is_control() && !matches!(*c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')).collect();
    cut(RE.replace_all(&s, "").trim(), max)
}
/// Comandos que cambian el mundo, a la gente o la pantalla del juego. Los que administran el servidor no están.
const MC: &[&str] = &["give", "effect", "summon", "execute", "title", "titleraw", "tellraw", "playsound", "stopsound", "particle", "time", "weather", "tp", "teleport", "kill", "xp", "experience", "clear", "setblock", "fill", "difficulty", "gamemode", "enchant",
    "say", "attribute", "spreadplayers", "item", "damage", "ride", "bossbar", "scoreboard", "tag", "loot", "place", "gamerule", "fillbiome", "rotate", "camerashake", "fog", "playanimation", "replaceitem", "structure", "event", "lt"];
fn mc_ok(c: &str) -> bool {
    let c = c.trim().trim_start_matches('/');
    if c.is_empty() || c.chars().count() > 600 || c.chars().any(char::is_control) { return false; }
    let bajo = c.to_lowercase();
    if bajo.contains("://") || bajo.contains("click") || bajo.contains("command_block") || bajo.contains("run_command") { return false; }
    let primera = |s: &str| s.split_whitespace().next().unwrap_or("").trim_start_matches("minecraft:").to_string();
    // Cada «run» de un execute lleva otro comando dentro.
    MC.contains(&primera(&bajo).as_str()) && bajo.split_whitespace().collect::<Vec<_>>().windows(2).filter(|w| w[0] == "run").all(|w| MC.contains(&w[1].trim_start_matches("minecraft:")))
}
fn mc(s: &str) -> String { s.split('\n').map(|c| c.trim()).filter(|c| mc_ok(c)).take(40).collect::<Vec<_>>().join("\n") }
/// Una tecla suelta, o con Mayús. Con Ctrl o Alt se pueden cerrar programas.
fn teclas_ok(s: &str) -> bool {
    let k: Vec<String> = s.to_lowercase().split('+').map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect();
    crate::system::parse_keys(s).is_ok() && k.len() <= 3 && (k.len() == 1 || !k.iter().any(|x| x == "ctrl" || x == "alt"))
}
fn sonido_ok(s: &str) -> bool { static RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^[\p{L}\p{N}_ ()',!-][\p{L}\p{N}_ .()',!-]{0,79}\.(mp3|wav|ogg)$").unwrap()); RE.is_match(s) && !s.contains("..") }
fn color(v: &Value) -> Value { static RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^#[0-9a-fA-F]{6}$").unwrap()); let c = js(v); if RE.is_match(&c) { json!(c) } else { json!("#a855f7") } }

type Ids = HashMap<char, HashMap<String, String>>;
fn campo(q: &Q, v: &Value, ids: &Ids) -> Option<Value> {
    if v.is_null() || v.is_object() || v.is_array() { return None; }
    let s = js(v);
    Some(match q {
        Texto(n) => json!(texto(&s, *n)),
        Lineas(n, m) => json!(s.split('\n').map(|l| texto(l, *m)).filter(|l| !l.is_empty()).take(*n).collect::<Vec<_>>().join("\n")),
        Num(a, b) => { let x = num(v); if !x.is_finite() || (v.is_string() && s.trim().is_empty()) { return None; } jn(clampf(x, *a, *b)) }
        Si => json!(truthy(v)),
        Uno(l) => json!(l.iter().find(|x| **x == s)?),
        Sonido => if s.is_empty() || sonido_ok(&s) { json!(s) } else { return None },
        Voz => if s.starts_with("tiktok:") && s.len() <= 60 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b":_-#".contains(&b)) { json!(s) } else { return None },
        Mc => json!(mc(&s)),
        Teclas => if teclas_ok(&s) { json!(s.to_lowercase()) } else { return None },
        Ref(t) => json!(ids.get(t).and_then(|m| m.get(&s))?),
        Forma(re) => if Regex::new(re).ok()?.is_match(&s) { json!(s) } else { return None },
    })
}
fn filtra(v: &Value, l: &[(&str, Q)], ids: &Ids) -> Map<String, Value> { l.iter().filter_map(|(k, q)| campo(q, &v[*k], ids).map(|x| (k.to_string(), x))).collect() }

/// Las reglas que lanzan otras: solo se deja un nivel, para que dos reglas no se llamen entre sí sin fin.
fn lanza_otra(r: &Value) -> bool { arr(&r["actions"]).iter().any(|a| matches!(js(&a["type"]).as_str(), "rule" | "spinner" | "frenzy")) }

/// Deja solo lo permitido. `nuevo(tipo, n)` pone el nombre interno de cada regla ('r'), ruleta ('w') y ruleta de rareza ('s').
fn limpia(v: &Value, nuevo: &dyn Fn(char, usize) -> String) -> anyhow::Result<(Value, usize)> {
    let mut quitado = 0usize;
    let cab = json!({ "v": 1, "name": texto(&js(&v["name"]), 50), "desc": if v["desc"].is_string() { texto(&js(&v["desc"]), 300) } else { String::new() }, "game": if v["game"].is_string() { texto(&js(&v["game"]), 30) } else { String::new() } });
    if js(&v["tipo"]) == "diseno" { return Ok((spread(&cab, json!({ "tipo": "diseno", "ov": diseno_ov(&js(&v["ov"]))?, "m": diseno(&v["m"]) })), 0)); }
    if js(&v["tipo"]) != "reglas" { anyhow::bail!("Ese código es de una versión más nueva de LiveTok"); }
    let (reglas, ruletas, rarezas) = (arr(&v["rules"]), arr(&v["wheels"]), arr(&v["spinners"]));
    if reglas.len() > MAX_REGLAS { anyhow::bail!("Un código puede llevar hasta {MAX_REGLAS} reglas"); }
    let nombres = |l: &[Value], t: char, solo: &dyn Fn(&Value) -> bool| l.iter().enumerate().filter(|(_, x)| truthy(&x["id"]) && solo(x)).map(|(i, x)| (js(&x["id"]), nuevo(t, i))).collect::<HashMap<_, _>>();
    // Todas las reglas tienen nombre nuevo, pero solo se puede lanzar una que no lance otra.
    let todas = nombres(reglas, 'r', &|_| true);
    let mut ids: Ids = HashMap::new();
    ids.insert('r', nombres(reglas, 'r', &|r| !lanza_otra(r)));
    ids.insert('w', nombres(ruletas, 'w', &|w| !arr(&w["segments"]).is_empty()));
    ids.insert('s', nombres(rarezas, 's', &|w| !arr(&w["items"]).is_empty()));

    let mut out = vec![];
    for r in reglas {
        let tipo = js(&r["trigger"]["type"]);
        if !TIPOS.contains(&tipo.as_str()) { quitado += 1; continue; }
        let mut acciones = vec![];
        for a in arr(&r["actions"]).iter().take(30) {
            let t = js(&a["type"]);
            let Some(l) = campos(&t) else { quitado += 1; continue };
            let x = filtra(a, l, &ids);
            if hace_falta(&t).iter().any(|k| !x.get(*k).map_or(false, truthy)) { quitado += 1; continue; }
            if t == "minecraft" && js(&x["command"]).lines().count() < js(&a["command"]).lines().filter(|l| !l.trim().is_empty()).count() { quitado += 1; }
            acciones.push(spread(&json!({ "type": t }), Value::Object(x)));
        }
        if acciones.is_empty() { if !arr(&r["actions"]).is_empty() { continue; } quitado += 1; continue; }
        let mut n = filtra(r, REGLA, &ids);
        n.insert("id".into(), json!(todas.get(&js(&r["id"])).cloned().unwrap_or_else(|| nuevo('r', MAX_REGLAS + out.len()))));
        if !n.contains_key("enabled") { n.insert("enabled".into(), json!(true)); }
        if n.get("name").map_or(true, |x| !truthy(x)) { n.insert("name".into(), json!("Regla")); }
        let mut d = filtra(&r["trigger"], DISPARO, &ids); d.insert("type".into(), json!(tipo)); n.insert("trigger".into(), Value::Object(d));
        let modo = js(&r["who"]["mode"]);
        if r["who"].is_object() && modo != "all" {
            // «Solo estas personas» no se comparte: lleva los nombres de quienes eligió otro.
            if modo == "list" || !Regex::new(r"^[a-zA-Z]{2,20}$").unwrap().is_match(&modo) { quitado += 1; } else {
                let mut w = filtra(&r["who"], &[("minLevel", Num(1.0, 1000.0)), ("topGifters", Num(1.0, 100.0))], &ids); w.insert("mode".into(), json!(modo)); n.insert("who".into(), Value::Object(w));
            }
        }
        n.insert("actions".into(), Value::Array(acciones));
        out.push(Value::Object(n));
    }
    if out.is_empty() { anyhow::bail!("Ahí no hay ninguna regla que se pueda compartir"); }
    // Solo viajan las ruletas que usa alguna regla.
    let usa: HashSet<String> = out.iter().flat_map(|r| arr(&r["actions"]).iter()).flat_map(|a| [js(&a["wheel"]), js(&a["spinner"])]).collect();
    let casillas = |w: &Value| -> Vec<Value> { arr(&w["segments"]).iter().take(24).map(|s| {
        let mut x = filtra(s, &[("label", Texto(40)), ("command", Mc), ("keys", Teclas)], &ids); x.retain(|k, v| k == "label" || truthy(v)); x.insert("color".into(), color(&s["color"])); Value::Object(x) }).collect() };
    let w: Vec<Value> = ruletas.iter().filter_map(|w| { let id = ids[&'w'].get(&js(&w["id"]))?; usa.contains(id).then(|| json!({ "id": id, "name": texto(&so(&w["name"], "Ruleta"), 40), "segments": casillas(w) })) }).take(20).collect();
    let s: Vec<Value> = rarezas.iter().filter_map(|w| { let id = ids[&'s'].get(&js(&w["id"]))?; usa.contains(id).then(|| json!({ "id": id, "name": texto(&so(&w["name"], "Ruleta de rareza"), 40), "seconds": jn(clampf(nd(&w["seconds"], 6.0), 2.0, 20.0)),
        "items": arr(&w["items"]).iter().take(30).map(|i| { let mut x = filtra(i, &[("label", Texto(40)), ("icon", Texto(12)), ("rarity", Uno(&["common", "rare", "epic", "legendary", "none"])), ("rule", Ref('r'))], &ids); if !x.contains_key("rule") { x.insert("rule".into(), json!("")); } Value::Object(x) }).collect::<Vec<_>>() })) }).take(20).collect();
    let g = js(&v["roblox"]); let g = crate::roblox::GAMES.iter().find(|x| x.0 == g).map(|x| x.0);
    let mut fin = spread(&cab, json!({ "tipo": "reglas", "rules": out, "wheels": w, "spinners": s }));
    if let Some(g) = g { fin["roblox"] = json!(g); }
    Ok((fin, quitado))
}

/// Página del overlay al que pertenece un diseño («top.html?mode=likes»). El número de una meta o de un marco es de cada uno.
fn diseno_ov(ov: &str) -> anyhow::Result<String> {
    static RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[a-z]{2,20}\.html(\?(mode|type|style|que)=[A-Za-z0-9_-]{1,30})?$").unwrap());
    let ov = if ov.starts_with("goal.html") || ov.starts_with("dock.html") { ov.split('?').next().unwrap_or("") } else { ov };
    if !RE.is_match(ov) { anyhow::bail!("Ese diseño no es válido"); }
    Ok(ov.to_string())
}
/// El diseño, sin CSS propio, sin lo movido a mano y sin nada que apunte fuera.
fn diseno(m: &Value) -> Value {
    static VAL: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[A-Za-z0-9#.,% _-]{0,40}$").unwrap());
    static CLAVE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9]{0,15}$").unwrap());
    let simple = |v: &Value| match v { Value::Number(_) | Value::Bool(_) => Some(v.clone()), Value::String(s) if VAL.is_match(s) => Some(v.clone()), _ => None };
    let plano = |v: &Value, no: &[&str]| -> Map<String, Value> { v.as_object().map(|o| o.iter().filter(|(k, _)| CLAVE.is_match(k) && !no.contains(&k.as_str())).filter_map(|(k, x)| simple(x).map(|x| (k.clone(), x))).take(80).collect()).unwrap_or_default() };
    let mut out = plano(m, &["d", "opt", "ttl"]);
    out.insert("opt".into(), Value::Object(plano(&m["opt"], &["screen", "text", "url", "img", "image", "social", "user"])));
    let mut d = plano(&m["d"], &["css", "el", "tx", "hide", "st"]);
    d.insert("hide".into(), Value::Array(arr(&m["d"]["hide"]).iter().filter(|x| CLAVE.is_match(&js(x))).take(20).cloned().collect()));
    d.insert("st".into(), Value::Object(m["d"]["st"].as_object().map(|o| o.iter().filter(|(k, _)| CLAVE.is_match(k)).take(20).map(|(k, x)| (k.clone(), Value::Object(plano(x, &[])))).collect()).unwrap_or_default()));
    out.insert("d".into(), Value::Object(d));
    Value::Object(out)
}

// ===================================================================== crear, mirar y poner
fn sonidos(p: &Value) -> Vec<String> {
    let mut l: Vec<String> = arr(&p["rules"]).iter().flat_map(|r| arr(&r["actions"]).iter()).flat_map(|a| [so(&a["file"], ""), so(&a["sound"], "")]).filter(|s| !s.is_empty()).collect();
    l.sort(); l.dedup(); l
}
/// Los sonidos que ya usan los presets de LiveTok: se sabe cuáles son y se pueden descargar solos.
fn catalogo() -> Map<String, Value> { arr(&store::list_presets()).iter().flat_map(|p| store::preset_sounds(&js(&p["id"]))).collect() }
fn vista(p: Value, quitado: usize) -> Value {
    let m = store::data_dir().join("media"); let cat = if js(&p["tipo"]) == "reglas" { catalogo() } else { Map::new() };
    let faltan: Vec<String> = sonidos(&p).into_iter().filter(|s| !m.join(s).exists() && !cat.contains_key(s)).collect();
    spread(&p, json!({ "quitado": quitado, "faltan": faltan }))
}
fn corto(t: char, i: usize) -> String { format!("{t}{i}") }

/// { tipo: "reglas", reglas?: [ids], name, desc, game } · { tipo: "diseno", ov, m, name, desc }
pub fn crea(b: &Value) -> anyhow::Result<Value> {
    if texto(&js(&b["name"]), 50).chars().count() < 3 || !b["name"].is_string() { anyhow::bail!("Ponle un nombre de al menos 3 letras"); }
    let p = if js(&b["tipo"]) == "diseno" { b.clone() } else {
        let st = ST.lock();
        let quiere: Option<HashSet<String>> = b["reglas"].as_array().map(|l| l.iter().map(js).collect());
        let perfil = &st.cfg["profiles"][store::active_idx(&st.cfg)];
        let rules: Vec<Value> = arr(&perfil["rules"]).iter().filter(|r| quiere.as_ref().map_or(true, |q| q.contains(&js(&r["id"])))).cloned().collect();
        if rules.is_empty() { anyhow::bail!("Elige al menos una regla"); }
        let usa_rbx = rules.iter().any(|r| arr(&r["actions"]).iter().any(|a| a["type"] == "roblox"));
        json!({ "tipo": "reglas", "name": b["name"], "desc": b["desc"], "game": b["game"], "rules": rules, "wheels": st.cfg["wheels"], "spinners": st.cfg["features"]["spinners"], "roblox": if usa_rbx { json!(crate::roblox::selected(&st.cfg)) } else { Value::Null } })
    };
    let (p, quitado) = limpia(&p, &corto)?;
    Ok(json!({ "codigo": cierra(&p)?, "preset": vista(p, quitado) }))
}
pub fn mira(codigo: &str) -> anyhow::Result<Value> { let (p, n) = limpia(&abre(codigo)?, &corto)?; Ok(vista(p, n)) }

/// Copia las reglas de un código: { codigo, modo: "new" | "append" }. Los diseños los pone el panel.
pub async fn pon(b: &Value) -> anyhow::Result<Value> {
    // Nombres internos nuevos, para no chocar con los que ya hay.
    let base = format!("{}{}", to36(now_ms()), rand_hex(3));
    let (p, quitado) = limpia(&abre(&js(&b["codigo"]))?, &|t, i| format!("{t}-{base}{}", to36(i as i64)))?;
    if js(&p["tipo"]) != "reglas" { anyhow::bail!("Ese código es de un diseño de overlay"); }
    let nombre = so(&p["name"], "Preset");
    {
        let mut st = ST.lock();
        if js(&b["modo"]) == "append" {
            let r = store::active_rules_mut(&mut st.cfg); if !r.is_array() { *r = json!([]); }
            r.as_array_mut().unwrap().extend(arr(&p["rules"]).iter().cloned());
        } else {
            let mut n = json!({ "id": store::uid("p"), "name": cut(&nombre, 40), "color": "#22d3ee", "rules": p["rules"] });
            if truthy(&p["roblox"]) { n["roblox"] = p["roblox"].clone(); }
            st.cfg["activeProfile"] = n["id"].clone(); ensure_arr(&mut st.cfg, "profiles").push(n);
        }
        ensure_arr(&mut st.cfg, "wheels").extend(arr(&p["wheels"]).iter().cloned());
        ensure_arr(&mut st.cfg["features"], "spinners").extend(arr(&p["spinners"]).iter().cloned());
        if truthy(&p["roblox"]) && crate::roblox::select(&mut st.cfg, &js(&p["roblox"])) { crate::roblox::announce(); }
        store::save_now(&st);
        crate::state::broadcast(json!({ "kind": "timervalues", "values": st.timer_values() }));
    }
    log(format!("Preset copiado: {nombre}"));
    let mut cat = catalogo(); let usa = sonidos(&p); cat.retain(|k, _| usa.contains(k));
    let s = crate::sounds::ensure_preset_sounds(&store::data_dir().join("media"), &cat).await;
    let faltan = vista(p, 0)["faltan"].clone();
    Ok(json!({ "nombre": nombre, "sounds": s, "faltan": faltan, "quitado": quitado }))
}

// ===================================================================== comunidad
fn aviso(e: anyhow::Error) -> anyhow::Error { if e.to_string().contains("todavía no está activada") { anyhow::anyhow!("La comunidad se abrirá muy pronto. Mientras tanto puedes compartir con códigos.") } else { e } }
fn con_cuenta() -> anyhow::Result<()> { if cloud::bridge_ready() { Ok(()) } else { anyhow::bail!("Inicia sesión en Cuenta para hacer esto") } }

pub async fn lista(m: &HashMap<String, String>) -> anyhow::Result<Value> {
    let g = |k: &str, n: usize| cut(m.get(k).map(|s| s.trim()).unwrap_or(""), n);
    let tipo = if g("tipo", 10) == "diseno" { "diseno" } else { "reglas" };
    let mut l = cloud::rpc_open("lt_com_lista", json!({ "p_tipo": tipo, "p_orden": g("orden", 12), "p_buscar": g("q", 40), "p_juego": g("juego", 30), "p_desde": g("desde", 6).parse::<i64>().unwrap_or(0).clamp(0, 5000) })).await.map_err(aviso)?;
    // De los diseños llega también el código, para enseñarlos sin abrirlos. Se limpia igual que cualquier otro.
    if let Some(a) = l["list"].as_array_mut() { for x in a { if x["codigo"].is_string() { x["preset"] = mira(&js(&x["codigo"])).unwrap_or(Value::Null); } } }
    Ok(spread(&l, json!({ "cuenta": cloud::bridge_ready() })))
}
pub async fn ver(id: i64) -> anyhow::Result<Value> {
    let r = cloud::rpc_open("lt_com_ver", json!({ "p_id": id })).await.map_err(aviso)?;
    if !r["codigo"].is_string() { anyhow::bail!("Ese preset ya no está publicado"); }
    let p = mira(&js(&r["codigo"]))?;
    Ok(spread(&r, json!({ "preset": p })))
}
/// { codigo, autor }. Lo que se publica es lo que queda después de limpiarlo.
pub async fn publica(b: &Value) -> anyhow::Result<Value> {
    con_cuenta()?;
    let (p, _) = limpia(&abre(&js(&b["codigo"]))?, &corto)?;
    let autor = texto(js(&b["autor"]).trim_start_matches('@'), 30);
    if autor.chars().count() < 2 { anyhow::bail!("Escribe tu nombre para que se sepa de quién es"); }
    let desc = js(&p["desc"]); if desc.chars().count() < 10 { anyhow::bail!("Cuenta en una frase qué hace (10 letras o más)"); }
    cloud::rpc("lt_com_publica", json!({ "p_tipo": p["tipo"], "p_autor": autor, "p_nombre": p["name"], "p_desc": desc, "p_juego": if js(&p["tipo"]) == "diseno" { p["ov"].clone() } else { json!(so(&p["game"], "General")) }, "p_reglas": arr(&p["rules"]).len(), "p_codigo": cierra(&p)? })).await.map_err(aviso)
}
/// { op: "gusta", si } · copia · reporta { motivo } · quita · oculta
pub async fn haz(id: i64, b: &Value) -> anyhow::Result<Value> {
    let op = js(&b["op"]);
    // Copiar no necesita cuenta; solo con ella se cuenta (una vez por persona).
    if op == "copia" { return if cloud::bridge_ready() { cloud::rpc("lt_com_copia", json!({ "p_id": id })).await.map_err(aviso) } else { Ok(json!({ "ok": true })) }; }
    con_cuenta()?;
    match op.as_str() {
        "gusta" => cloud::rpc("lt_com_gusta", json!({ "p_id": id, "p_si": truthy(&b["si"]) })).await,
        "reporta" => cloud::rpc("lt_com_reporta", json!({ "p_id": id, "p_motivo": texto(&so(&b["motivo"], ""), 200) })).await,
        "quita" => cloud::rpc("lt_com_quita", json!({ "p_id": id })).await,
        "oculta" => cloud::rpc("lt_com_oculta", json!({ "p_id": id, "p_si": b["si"] != json!(false) })).await,
        _ => anyhow::bail!("Eso no se puede hacer"),
    }.map_err(aviso)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn regla(a: Value) -> Value { json!({ "id": "x1", "name": "Hola", "enabled": true, "trigger": { "type": "gift", "gift": "Rosa" }, "actions": a }) }
    fn pasa(r: Vec<Value>) -> anyhow::Result<(Value, usize)> { limpia(&json!({ "tipo": "reglas", "name": "Prueba", "rules": r, "wheels": [{ "id": "ru", "name": "R", "segments": [{ "label": "A", "color": "#112233", "command": "op Ana\nsay hola" }] }, { "id": "otra", "name": "Sin usar", "segments": [{ "label": "B" }] }] }), &corto) }

    #[test]
    fn el_codigo_va_y_vuelve() {
        let (p, q) = pasa(vec![regla(json!([{ "type": "alert", "title": "{nick}", "text": "envió {gift}", "image": "gift", "duration": 4 }, { "type": "wheel", "wheel": "ru" }]))]).unwrap();
        assert_eq!(q, 0);
        let c = cierra(&p).unwrap(); assert!(c.starts_with("LT1."));
        let v = abre(&format!("  {}\n{} ", &c[..20], &c[20..])).unwrap(); assert_eq!(v, p, "aguanta espacios y saltos de línea");
        assert_eq!(limpia(&v, &corto).unwrap().0, p, "limpiar dos veces deja lo mismo");
        assert_eq!(p["wheels"].as_array().unwrap().len(), 1, "solo la que se usa"); assert_eq!(p["wheels"][0]["segments"][0]["command"], "say hola");
        for mal in ["", "hola", "LT1.", "LT1.%%%", "LT1.AAAA", &c[..c.len() / 2]] { assert!(abre(mal).is_err(), "{mal}"); }
    }
    #[test]
    fn una_bomba_no_se_abre() {
        let mut e = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::best());
        e.write_all(&vec![b' '; 20_000_000]).unwrap(); let c = format!("LT1.{}", URL_SAFE_NO_PAD.encode(e.finish().unwrap()));
        assert!(c.len() < MAX_CODIGO && abre(&c).is_err());
    }
    #[test]
    fn se_quita_lo_peligroso() {
        for (a, por) in [
            (json!({ "type": "webhook", "url": "http://malo.example" }), "webhook"), (json!({ "type": "streamerbot", "action": "x" }), "streamer.bot"), (json!({ "type": "obs", "op": "scene", "scene": "x" }), "obs"),
            (json!({ "type": "keys", "keys": "alt+f4" }), "alt+f4"), (json!({ "type": "keys", "keys": "ctrl+w" }), "ctrl+w"), (json!({ "type": "minecraft", "command": "op Ana" }), "op"),
            (json!({ "type": "minecraft", "command": "execute as @a run execute at @s run stop" }), "stop dentro"), (json!({ "type": "minecraft", "command": "/minecraft:deop Ana" }), "deop con prefijo"),
            (json!({ "type": "minecraft", "command": "tellraw @a {\"text\":\"x\",\"clickEvent\":{\"action\":\"open_url\"}}" }), "enlace en el chat"), (json!({ "type": "minecraft", "command": "setblock ~ ~ ~ command_block" }), "bloque de comandos"),
            (json!({ "type": "media", "url": "https://malo.example/x.png" }), "imagen de fuera"), (json!({ "type": "sound", "file": "https://malo.example/x.mp3" }), "sonido de fuera"), (json!({ "type": "sound", "file": "..\\..\\x.mp3" }), "ruta"),
            (json!({ "type": "chat", "text": "www.malo.example" }), "solo un enlace"), (json!({ "type": "rule", "rule": "noexiste" }), "regla que no está"), (json!({ "type": "inventado" }), "tipo raro"),
        ] { assert!(pasa(vec![regla(json!([a]))]).is_err(), "{por}"); }
        let (p, q) = pasa(vec![regla(json!([{ "type": "keys", "keys": "Shift+W" }, { "type": "webhook", "url": "x" }, { "type": "alert", "title": "Ven a malo.com/x ya", "text": "a\u{202e}b", "image": "https://x/y.png", "script": "<b>", "duration": 9999 }]))]).unwrap();
        assert_eq!(q, 1); let a = &p["rules"][0]["actions"]; assert_eq!(a[0]["keys"], "shift+w");
        assert_eq!(a[1], json!({ "type": "alert", "title": "Ven a  ya", "text": "ab", "duration": 30 }));
    }
    #[test]
    fn dos_reglas_no_se_llaman_sin_fin() {
        let r = |id: &str, a: Value| { let mut r = regla(a); r["id"] = json!(id); r };
        let di = json!({ "type": "points", "amount": 1 });
        let (p, _) = pasa(vec![r("a", json!([di, { "type": "rule", "rule": "b" }])), r("b", json!([di, { "type": "rule", "rule": "a" }])), r("c", json!([di])), r("d", json!([{ "type": "rule", "rule": "c" }]))]).unwrap();
        let n = |i: usize| p["rules"][i]["actions"].as_array().unwrap().len();
        assert_eq!((n(0), n(1)), (1, 1)); assert_eq!(p["rules"][3]["actions"][0]["rule"], p["rules"][2]["id"]);
    }
    #[test]
    fn no_viajan_los_nombres_de_la_gente() {
        let mut r = regla(json!([{ "type": "points", "amount": 5 }])); r["who"] = json!({ "mode": "list", "list": ["ana", "leo"] });
        let (p, _) = pasa(vec![r.clone()]).unwrap(); assert!(!p.to_string().contains("leo")); assert!(p["rules"][0].get("who").is_none());
        r["who"] = json!({ "mode": "level", "minLevel": 5, "list": ["ana"] }); let (p, _) = pasa(vec![r]).unwrap(); assert_eq!(p["rules"][0]["who"], json!({ "minLevel": 5, "mode": "level" }));
    }
    #[test]
    fn disenos() {
        let m = json!({ "fmt": "auto", "scale": 120, "accent": "#ff00aa", "opt": { "n": "5", "url": "x" }, "d": { "card": "color", "cardColor": "#112233", "css": "body{}", "el": [["x", {}]], "tx": [["a", "b"]], "hide": ["deco", "<b>"], "st": { "name": { "c": "#ffffff", "x": "url(http://a)" } } }, "malo": { "a": 1 } });
        let (p, _) = limpia(&json!({ "tipo": "diseno", "name": "Rosa", "ov": "goal.html?id=g-123", "m": m }), &corto).unwrap();
        assert_eq!(p["ov"], "goal.html"); let t = p.to_string(); for no in ["css", "\"el\"", "\"tx\"", "url", "http", "malo", "<b>"] { assert!(!t.contains(no), "{no}: {t}"); }
        assert_eq!((p["m"]["scale"].as_i64(), p["m"]["d"]["cardColor"].as_str(), p["m"]["d"]["st"]["name"]["c"].as_str()), (Some(120), Some("#112233"), Some("#ffffff")));
        for mal in ["../x.html", "top.html?mode=a&b=c", "https://x/top.html", ""] { assert!(limpia(&json!({ "tipo": "diseno", "ov": mal, "m": {} }), &corto).is_err(), "{mal}"); }
    }
    /// Los presets que trae LiveTok tienen que poder compartirse casi enteros.
    #[test]
    fn los_presets_de_livetok_pasan() {
        for p in arr(&store::list_presets()) {
            let id = js(&p["id"]); let r = store::preset_rules(&id).unwrap(); let n = r.len();
            let r: Vec<Value> = r.into_iter().take(MAX_REGLAS).enumerate().map(|(i, x)| spread(&x, json!({ "id": format!("n{i}") }))).collect(); let lleva = r.len();
            let (q, _) = pasa(r).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert!(arr(&q["rules"]).len() * 100 >= lleva * 90, "{id}: {} de {n}", arr(&q["rules"]).len());
            assert!(cierra(&q).unwrap().len() < MAX_CODIGO);
        }
    }
}
