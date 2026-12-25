//! Respuestas a lo que escribe la gente (!puntos, !dar, !girar…): entiende el comando aunque venga con adornos y enseña
//! la contestación donde la vea el público: el overlay del chat, «Información de comandos», la voz y el chat de cada plataforma.
use crate::state::{broadcast, log, State, ST};
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

// ===================== entender el comando =====================
fn marca(c: char) -> bool { matches!(c, '!' | '！' | '¡' | '❗') }
fn sobra(c: char) -> bool { c.is_whitespace() || crate::habla::invisible(c) }

/// Quita las menciones de delante si lo que sigue es un comando: «@ana !puntos» (al responder a alguien, Twitch lo escribe así).
/// `para` es el nombre mencionado, que en TikTok puede llevar espacios.
fn sin_mencion<'a>(s: &'a str, para: &str) -> &'a str {
    let t = s.trim_matches(sobra); let mut r = t;
    for _ in 0..3 {
        let Some(x) = r.strip_prefix('@') else { break };
        r = match x.strip_prefix(para).filter(|_| !para.is_empty()) { Some(y) => y, None => x.split_once(char::is_whitespace).map_or("", |y| y.1) }.trim_start_matches(sobra);
    }
    if r.starts_with(marca) { r } else { t }
}
/// Mensaje con el comando bien puesto: «！Puntos», «! Puntos» y «¡Puntos» quedan como «!Puntos». Lo que no es un comando no cambia.
pub fn limpio(s: &str, para: &str) -> String {
    let t = sin_mencion(s, para);
    let r = t.trim_start_matches(|c| marca(c) || sobra(c));
    let frase = t.starts_with('¡') && r.contains(['!', '！']); // «¡Hola a todos!»
    if r.len() == t.len() || frase || !r.starts_with(char::is_alphanumeric) { return t.to_string(); }
    format!("!{r}")
}
/// ¿Es un comando para la voz? Más estricto: «¡hola» o «!!! jajaja» se siguen leyendo.
pub fn es_comando(s: &str, para: &str) -> bool {
    let mut c = sin_mencion(s, para).chars();
    matches!(c.next(), Some('!' | '！')) && c.next().map_or(false, char::is_alphanumeric)
}
/// Una palabra tal como se compara: sin mayúsculas, tildes, letras decoradas ni signos al final («!Puntos.» vale por «!puntos»).
pub fn clave(w: &str) -> String {
    let w = crate::habla::llano(w.trim()); let f = w.trim_end_matches(|c: char| !c.is_alphanumeric());
    locale_key(if f.is_empty() { &w } else { f })
}
/// (comando, lo que va detrás). El mensaje ya viene de `limpio`.
pub fn parte(s: &str) -> (String, String) {
    let (a, b) = s.split_once(char::is_whitespace).unwrap_or((s, ""));
    (clave(a), b.trim().to_string())
}
/// ¿Es la palabra elegida en el panel? Da igual si se guardó sin el «!».
pub fn es(cmd: &str, elegido: &Value) -> bool {
    if !truthy(elegido) { return false; }
    let (k, _) = parte(&limpio(&js(elegido), ""));
    !k.is_empty() && (cmd == k || cmd.strip_prefix('!') == Some(k.as_str()))
}
/// ¿Empieza el mensaje por el comando de una regla o de un sonido? Puede tener varias palabras.
pub fn coincide(msg: &str, para: &str, cmd: &str) -> bool {
    let n = |s: &str| locale_key(&crate::habla::llano(s)).split_whitespace().collect::<Vec<_>>().join(" ");
    // «!tnt.» y «!tnt❤» valen; «!tnt2» es otro comando.
    let empieza = |m: String, k: String| !k.is_empty() && m.strip_prefix(k.as_str()).map_or(false, |r| !r.chars().take_while(|c| !c.is_whitespace()).any(|c| c.is_alphanumeric() || c == '_' || c == '-'));
    empieza(n(&limpio(msg, para)), n(&limpio(cmd, ""))) || empieza(n(msg), n(cmd))
}
/// «50», «1.000», «50 puntos».
fn cantidad(t: &str) -> Option<f64> {
    static RE: Lazy<regex::Regex> = Lazy::new(|| regex::Regex::new(r"^(?:\d{1,9}|\d{1,3}(?:[.,]\d{3}){1,2})$").unwrap());
    let t = t.trim_end_matches(['.', ',', ';', '!']);
    if RE.is_match(t) { t.replace(['.', ','], "").parse().ok() } else { None }
}
/// Lo que sigue a !dar: cuánto y a quién, en cualquier orden. El nombre puede llevar espacios.
pub fn envio(resto: &str) -> (f64, String) {
    let l: Vec<&str> = resto.split_whitespace().collect();
    let i = if l.first().map_or(false, |x| cantidad(x).is_some()) { Some(0) } else { l.iter().rposition(|x| cantidad(x).is_some()) };
    let n = i.and_then(|i| cantidad(l[i])).unwrap_or(f64::NAN);
    (n, l.iter().enumerate().filter(|(j, _)| Some(*j) != i).map(|(_, x)| *x).collect::<Vec<_>>().join(" "))
}

/// «kick:ana» → «ana». Los usuarios de Kick y Twitch llevan la plataforma delante solo por dentro.
pub fn sin_prefijo(id: &str) -> &str { id.strip_prefix("kick:").or_else(|| id.strip_prefix("twitch:")).unwrap_or(id) }
/// Plataforma de una persona. Vacío = no es de nadie (juegos, temporizadores…).
fn plataforma(u: &Value) -> &'static str {
    let (p, id) = (js(&u["platform"]), so(&u["id"], ""));
    if p == "kick" || id.starts_with("kick:") { "kick" } else if p == "twitch" || id.starts_with("twitch:") { "twitch" }
    else if id.is_empty() || id == "livetok" { "" } else { "tiktok" }
}

// ===================== lo que LiveTok escribe vuelve como un mensaje más =====================
static ECO: Lazy<Mutex<Vec<(i64, &'static str, String)>>> = Lazy::new(|| Mutex::new(vec![]));
fn eco_clave(s: &str) -> String { cut(&locale_key(s).split_whitespace().collect::<Vec<_>>().join(" "), 90) }
fn eco_apunta(p: &'static str, texto: &str) { let t = now_ms(); let mut l = ECO.lock(); l.retain(|x| t - x.0 < 90_000); l.push((t, p, eco_clave(texto))); }
/// ¿Es una respuesta que acaba de escribir LiveTok? Ya se ha enseñado: ni se repite, ni se lee, ni suma puntos.
pub fn eco(ev: &Value) -> bool {
    if js(&ev["type"]) != "chat" { return false; }
    let (p, k, t) = (js(&ev["platform"]), eco_clave(&js(&ev["comment"])), now_ms());
    let mut l = ECO.lock();
    match l.iter().position(|x| x.1 == p && x.2 == k && t - x.0 < 90_000) { Some(i) => { l.remove(i); true } None => false }
}

// ===================== contestar =====================
/// Nadie los pidió: no salen entre los mensajes del chat y solo se escriben fuera si sobra sitio.
const AVISOS: [&str; 5] = ["logro", "levelUp", "juego", "juegoGana", "welcome"];
/// Demasiado largas para decirlas.
const LARGAS: [&str; 3] = ["help", "list", "shop"];
#[derive(Clone, Copy, PartialEq)]
enum Modo {
    /// Alguien escribió un comando.
    Comando,
    Aviso,
    /// Acción de una regla: se escribe donde haya cuenta, sin mirar los interruptores.
    Regla,
    /// Prueba que no sale de este PC.
    Local,
}
static N: AtomicU64 = AtomicU64::new(1);
/// Ya se avisó de que no hay dónde enseñar las respuestas.
static AVISADO: AtomicBool = AtomicBool::new(false);

/// Fila propia en el chat (overlay, chat flotante y «En directo»), justo debajo del mensaje que la pidió.
fn en_el_chat(texto: &str, user: &Value, key: &str) {
    let mut e = json!({ "type": "resp", "user": user, "comment": texto, "para": so(&user["nick"], ""), "key": key, "mid": format!("resp{}_{}", to36(now_ms()), N.fetch_add(1, Ordering::Relaxed)) });
    let p = plataforma(user); if !p.is_empty() { e["platform"] = json!(p); }
    let sale = move || { crate::vivo::on_event(&e); broadcast(json!({ "kind": "chatx", "e": e })); };
    match tokio::runtime::Handle::try_current() { Ok(h) => { h.spawn(async move { tokio::time::sleep(std::time::Duration::from_millis(180)).await; sale() }); } Err(_) => sale() }
}
async fn manda(p: &str, texto: &str) -> anyhow::Result<()> {
    match p { "kick" => crate::kickbot::escribe(texto).await, "twitch" => crate::twitch::send_chat(texto), _ => crate::tiktok::send_chat(texto).await }
}
fn conectada(p: &str) -> bool { if p == "tiktok" { crate::tiktok::status() == "conectado" } else { crate::platforms::status(p)["status"] == "conectado" } }

impl State {
    /// Contesta con el texto elegido en «Comandos».
    pub fn bot(&mut self, key: &str, vars: Value, user: &Value) {
        let f = &self.cfg["features"]; let cb = &f["chatbot"]; let tpl = js(&cb["templates"][key]);
        if !truthy(&cb["templates"][key]) || arr(&cb["off"]).iter().any(|x| js(x) == key) { return; }
        let c = &f["commands"]; let (id, nick) = (so(&user["id"], ""), so(&user["nick"], ""));
        let mut all = json!({ "currency": f["currency"], "score": c["score"], "send": c["send"], "spin": c["spin"], "list": c["list"], "drop": c["drop"], "shop": c["shop"], "buy": c["buy"], "clanCmd": c["clan"], "nick": nick });
        if let (Some(m), Some(v)) = (all.as_object_mut(), vars.as_object()) { for (k, x) in v { m.insert(k.clone(), x.clone()); } }
        let mut con = |quien: &str| { all["user"] = json!(quien); crate::engine::fill_with(all.as_object().unwrap(), &tpl, false) };
        // En el chat vale el @usuario; en pantalla se le conoce por su apodo.
        let usuario = sin_prefijo(&id).to_string();
        let (chat, pantalla) = (con(&usuario), con(if nick.is_empty() { &usuario } else { &nick }));
        let aviso = AVISOS.contains(&key);
        let dicha = if !aviso && truthy(&cb["voz"]) && !LARGAS.contains(&key) { Some(con(&self.nombre_voz(&nick, &id)).replace(['@', '#'], "")) } else { None };
        self.responde(key, &chat, &pantalla, dicha, user, if aviso { Modo::Aviso } else { Modo::Comando });
    }
    /// Acción «Escribir en el chat» de las reglas: lo escribe donde se pueda, sin mirar los interruptores de las respuestas.
    pub fn escribe_regla(&mut self, texto: &str, ev: &Value) {
        let mut u = ev["user"].clone(); if u.is_object() && u["platform"].is_null() && truthy(&ev["platform"]) { u["platform"] = ev["platform"].clone(); }
        self.responde("regla", texto, texto, None, &u, Modo::Regla);
    }
    fn responde(&mut self, key: &str, chat: &str, pantalla: &str, dicha: Option<String>, user: &Value, modo: Modo) {
        broadcast(json!({ "kind": "info", "key": key, "text": pantalla, "user": user }));
        if modo != Modo::Aviso { en_el_chat(pantalla, user, key); }
        let t = now_ms(); let uid = so(&user["id"], "");
        // En voz alta, sin repetirse con quien no para de escribir el comando.
        let mut voz = false;
        if let Some(x) = dicha.filter(|_| !self.pausa) {
            let k = format!("voz|{uid}");
            if t - self.user_cooldowns.get(&k).copied().unwrap_or(0) >= 20_000 { self.user_cooldowns.insert(k, t); self.di(&x, None, None, true, false, ""); voz = true; }
        }
        let (en, limite) = self.por_donde(plataforma(user), modo, t);
        let id = N.fetch_add(1, Ordering::Relaxed);
        let mut entry = json!({ "id": id, "t": t, "text": pantalla, "sent": !en.is_empty(), "en": en });
        if limite { entry["error"] = json!("límite de mensajes por minuto"); }
        if modo != Modo::Aviso && !voz && en.is_empty() && !self.se_ve(key) {
            entry["nadie"] = json!(true);
            if modo == Modo::Comando && !AVISADO.swap(true, Ordering::Relaxed) { broadcast(json!({ "kind": "respSinVer", "nick": user["nick"] })); }
        }
        self.bot_log.push(entry.clone()); if self.bot_log.len() > 100 { self.bot_log.remove(0); }
        broadcast(json!({ "kind": "botlog", "entry": entry }));
        for p in en {
            let texto = chat.to_string(); eco_apunta(p, &texto);
            tokio::spawn(async move { if let Err(e) = manda(p, &texto).await { log(format!("Respuestas en {}: {e}", nombre(p))); ST.lock().respuesta_falla(id, p, &e.to_string()); } });
        }
    }
    /// En qué chats se escribe esta respuesta y si alguno ya llegó a su tope del minuto.
    fn por_donde(&mut self, de: &str, modo: Modo, t: i64) -> (Vec<&'static str>, bool) {
        if modo == Modo::Local { return (vec![], false); }
        let forzado = modo == Modo::Regla;
        let cb = &self.cfg["features"]["chatbot"]; let (mut en, mut limite) = (vec![], false);
        let max_tt = nd(&cb["maxPerMinute"], 5.0);
        let puede: Vec<&'static str> = ["tiktok", "kick", "twitch"].into_iter().filter(|p| if de.is_empty() { conectada(p) } else { de == *p }).filter(|p| match *p {
            "tiktok" => truthy(&cb["enabled"]) || (forzado && crate::tiktok::can_chat()),
            "kick" => (forzado || truthy(&cb["kick"])) && crate::kickbot::cuenta().is_some(),
            _ => (forzado || truthy(&cb["twitch"])) && crate::twitch::cuenta().is_some(),
        }).collect();
        for p in puede {
            let max = if p == "tiktok" { max_tt } else { 20.0 };
            let l = self.bot_sent.entry(p).or_default(); l.retain(|x| t - x < 60_000);
            if l.len() as f64 >= if modo == Modo::Aviso { (max / 2.0).floor() } else { max } { limite = true; continue; }
            l.push(t); en.push(p);
        }
        (en, limite)
    }
    /// ¿Hay abierto algún overlay en el que salga?
    fn se_ve(&self, key: &str) -> bool {
        use crate::overlays::is_open;
        self.en_overlay_chat() || is_open("info.html?mode=commands") || is_open("info.html") || (key.starts_with("score") && is_open("info.html?mode=user"))
    }
    fn en_overlay_chat(&self) -> bool { crate::overlays::is_open("chat.html") && !js(&crate::overlays::design(&self.cfg, "chat.html")["q"]).split('&').any(|p| p == "resp=0") }
    fn respuesta_falla(&mut self, id: u64, p: &str, e: &str) {
        let Some(x) = self.bot_log.iter_mut().rev().find(|x| x["id"] == json!(id)) else { return };
        let en: Vec<Value> = arr(&x["en"]).iter().filter(|q| js(q) != p).cloned().collect();
        x["sent"] = json!(!en.is_empty()); x["en"] = json!(en); x["error"] = json!(format!("{}: {e}", nombre(p)));
        let entry = x.clone(); broadcast(json!({ "kind": "botlog", "entry": entry }));
    }
    /// Dónde se están viendo las respuestas ahora mismo (panel → Comandos). Lo de Twitch lo añade la ruta: necesita leer los ajustes.
    pub fn respuestas_vista(&self) -> Value {
        json!({ "chat": self.en_overlay_chat(), "chatPuesto": crate::overlays::is_open("chat.html"), "info": crate::overlays::is_open("info.html?mode=commands") || crate::overlays::is_open("info.html"),
            "kick": crate::kickbot::vista(), "tiktok": { "sesion": crate::tiktok::can_chat() } })
    }
    /// Botón «Probar»: una pregunta y su respuesta de ejemplo, sin guardar a nadie. Con `fuera`, también en los chats activados.
    pub fn respuestas_prueba(&mut self, fuera: bool) -> Value {
        let u = json!({ "id": "livetok", "nick": "Ana", "avatar": "" });
        broadcast(json!({ "kind": "event", "event": { "type": "chat", "user": u, "comment": self.cfg["features"]["commands"]["score"], "mid": format!("resp{}", N.fetch_add(1, Ordering::Relaxed)) } }));
        broadcast(json!({ "kind": "userinfo", "user": u, "points": 120, "level": 2, "rank": 3, "currency": self.cfg["features"]["currency"] }));
        broadcast(json!({ "kind": "points", "user": u, "amount": 10, "total": 120, "level": 2, "levelUp": false }));
        let antes = AVISADO.swap(true, Ordering::Relaxed);
        self.user_cooldowns.remove("voz|livetok");
        let texto = format!("tienes 120 {} (nivel 2) y vas en el puesto #3", js(&self.cfg["features"]["currency"]));
        let dicha = if truthy(&self.cfg["features"]["chatbot"]["voz"]) { Some(format!("Ana {texto}").replace('#', "")) } else { None };
        self.responde("score", "Prueba de LiveTok: aquí saldrán las respuestas a los comandos", &format!("@Ana {texto}"), dicha, &u, if fuera { Modo::Comando } else { Modo::Local });
        AVISADO.store(antes, Ordering::Relaxed);
        self.bot_log.last().cloned().unwrap_or_default()
    }
}
/// Al vincular una cuenta se empieza a contestar en su chat.
pub fn enciende(p: &str) { let mut st = ST.lock(); st.cfg["features"]["chatbot"][p] = json!(true); crate::store::save_now(&st); drop(st); avisa(); }
pub fn avisa() { broadcast(json!({ "kind": "respuestas" })); }
fn nombre(p: &str) -> &'static str { match p { "kick" => "Kick", "twitch" => "Twitch", _ => "TikTok" } }

#[cfg(test)]
mod pruebas {
    use super::*;
    fn st() -> State { let mut s = crate::state::nuevo(crate::store::defaults()); s.stats = crate::engine::cero(); s }
    fn chat(id: &str, nick: &str, p: &str, texto: &str) -> Value { json!({ "type": "chat", "platform": p, "user": { "id": id, "nick": nick, "avatar": "", "platform": p }, "comment": texto }) }
    fn dicho(s: &State) -> String { s.bot_log.last().map(|x| js(&x["text"])).unwrap_or_default() }

    #[test]
    fn entiende_el_comando() {
        for x in ["!puntos", " !Puntos ", "！puntos", "¡puntos", "! puntos", "!!puntos", "!puntos.", "!PUNTOS!!", "!puntos❤️", "@ana !puntos", "@ana @luis !puntos", "\u{200b}!puntos\u{2060}", "!𝓹𝓾𝓷𝓽𝓸𝓼", "!púntos", "❗puntos"] {
            assert_eq!(parte(&limpio(x, "")).0, "!puntos", "{x:?}");
        }
        assert_eq!(parte(&limpio("@Ana María 💜 !puntos", "Ana María 💜")).0, "!puntos");
        assert_eq!(parte(&limpio("!Dar 50 @Ana María", "Ana María")), ("!dar".into(), "50 @Ana María".into()));
        for x in ["¡Hola a todos!", "hola !puntos", "puntos", "@ana usa !puntos", "!!!", "?!", ""] { assert_ne!(parte(&limpio(x, "")).0, "!puntos", "{x:?}"); }
        assert_eq!(limpio("¡Hola a todos!", ""), "¡Hola a todos!");
        assert!(es("!puntos", &json!("puntos")) && es("!puntos", &json!("!Puntos")) && es("!cancion", &json!("!canción")) && !es("puntos", &json!("!puntos")) && !es("!x", &json!("")));
        assert!(es_comando("!puntos", "") && es_comando("@ana !dar 5 @leo", "") && !es_comando("¡hola", "") && !es_comando("!!! jajaja", "") && !es_comando("hola!", ""));
    }
    #[test]
    fn comandos_de_reglas() {
        for (m, k) in [("!tnt", "!tnt"), ("!TNT ahora", "!tnt"), ("! tnt", "!tnt"), ("!tnt.", "!tnt"), ("!tnt❤", "!TNT"), ("@ana !tnt", "!tnt"), ("lanza tnt ya", "lanza tnt"), ("Hola", "hola"), ("hola!", "hola"), ("¡Hola a todos!", "¡hola")] { assert!(coincide(m, "", k), "{m} / {k}"); }
        for (m, k) in [("!tnt2", "!tnt"), ("!tnt-2", "!tnt"), ("tnt", "!tnt"), ("!tnt", "tnt"), ("¡Hola a todos!", "!hola"), ("holanda", "hola"), ("algo", ""), ("", "!tnt")] { assert!(!coincide(m, "", k), "{m} / {k}"); }
    }
    #[test]
    fn cuanto_y_a_quien() {
        assert_eq!(envio("50 @ana"), (50.0, "@ana".into())); assert_eq!(envio("@Ana María 1.000"), (1000.0, "@Ana María".into()));
        assert_eq!(envio("50 @Ana 2"), (50.0, "@Ana 2".into())); assert_eq!(envio("@user123 20"), (20.0, "@user123".into()));
        for x in ["@ana", "", "-5 @ana", "mucho @ana", "1.5 @ana"] { assert!(envio(x).0.is_nan(), "{x}"); }
    }
    #[tokio::test]
    async fn contesta_en_las_tres_plataformas() {
        for (id, p) in [("ana", "tiktok"), ("kick:ana", "kick"), ("twitch:ana", "twitch")] {
            let mut s = st(); s.cfg["points"][id] = json!({ "nick": "Ana 💜", "avatar": "", "points": 1234, "logros": {} });
            let mut rx = crate::state::BUS.subscribe();
            s.on_event(&chat(id, "Ana 💜", p, "! puntos")); tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            assert!(dicho(&s).starts_with("@Ana 💜 tienes 1235 puntos"), "{}", dicho(&s)); assert!(!dicho(&s).contains(':'));
            // Los avisos son de todos: se busca el de esta persona.
            let mut fila = Value::Null; while let Ok(m) = rx.try_recv() { let v: Value = serde_json::from_str(&m).unwrap(); if v["kind"] == "chatx" && v["e"]["user"]["id"] == id { fila = v; } }
            assert_eq!((js(&fila["e"]["type"]), js(&fila["e"]["platform"]), js(&fila["e"]["para"])), ("resp".into(), p.into(), "Ana 💜".into()));
            // Sin cuenta vinculada no se escribe en ningún chat, y se apunta que no lo vio nadie.
            let x = s.bot_log.last().unwrap(); assert_eq!((x["sent"].clone(), x["nadie"].clone()), (json!(false), json!(true)));
        }
    }
    #[tokio::test]
    async fn apagado_no_contesta() {
        let mut s = st(); s.cfg["features"]["commands"]["scoreOn"] = json!(false);
        for x in ["!puntos", "!score", "!points"] { s.on_event(&chat("ana", "Ana", "tiktok", x)); }
        assert!(s.bot_log.is_empty());
        s.cfg["features"]["commands"]["scoreOn"] = json!(true); s.cfg["features"]["commands"]["score"] = json!("puntaje");
        for x in ["!puntaje", "puntaje", "!points"] { s.on_event(&chat("ana", "Ana", "tiktok", x)); } assert_eq!(s.bot_log.len(), 3);
    }
    #[tokio::test]
    async fn regalar_puntos() {
        let mut s = st();
        for (id, n, t) in [("ana", "Ana", 1), ("mari_23", "María José ✨", 5), ("mari_99", "Maria Jose", 2), ("kick:leo", "Leo", 9), ("kick:sol", "Sol", 9), ("twitch:leo", "Leo", 9)] { s.cfg["points"][id] = json!({ "nick": n, "avatar": "", "points": 100, "lastSeen": t, "logros": {} }); }
        let pts = |s: &State, id: &str| n0(&s.cfg["points"][id]["points"]);
        let dar = |s: &mut State, id: &str, n: &str, p: &str, t: &str| { s.commands(&chat(id, n, p, t)); dicho(s) };
        assert_eq!(dar(&mut s, "ana", "Ana", "tiktok", "!dar 10 @mari_23"), "@Ana le diste 10 puntos a @María José ✨"); assert_eq!(pts(&s, "mari_23"), 110.0);
        // Al mencionar, TikTok pone el apodo: vale igual, y si hay dos se elige al que ha estado hace menos.
        dar(&mut s, "ana", "Ana", "tiktok", "!dar 10 @María José ✨ por ayudar"); assert_eq!((pts(&s, "mari_23"), pts(&s, "mari_99")), (120.0, 100.0));
        assert_eq!(dar(&mut s, "kick:sol", "Sol", "kick", "!dar @Leo 25"), "@Sol le diste 25 puntos a @Leo"); assert_eq!((pts(&s, "kick:leo"), pts(&s, "twitch:leo"), pts(&s, "kick:sol")), (125.0, 100.0, 75.0));
        assert!(dar(&mut s, "ana", "Ana", "tiktok", "!dar 10 @nadie").contains("no encuentro")); assert!(dar(&mut s, "ana", "Ana", "tiktok", "!dar 10 @ana").contains("a ti mismo"));
        assert!(dar(&mut s, "ana", "Ana", "tiktok", "!dar 5000 @mari_23").contains("no tienes suficientes")); assert!(dar(&mut s, "ana", "Ana", "tiktok", "!dar @mari_23").contains("!dar 50 @nombre"));
        assert_eq!(pts(&s, "ana"), 80.0);
    }
    #[test]
    fn limites_por_plataforma() {
        let mut s = st(); s.cfg["features"]["chatbot"]["enabled"] = json!(true);
        for i in 0..5 { assert_eq!(s.por_donde("tiktok", Modo::Comando, 1000 + i).0, ["tiktok"]); }
        assert_eq!(s.por_donde("tiktok", Modo::Comando, 2000), (vec![], true)); assert_eq!(s.por_donde("tiktok", Modo::Comando, 62_000), (vec!["tiktok"], false));
        // Los logros dejan sitio a quien pregunta, y sin cuenta de Kick no se escribe en TikTok por error.
        assert_eq!(s.por_donde("tiktok", Modo::Aviso, 62_001).0, ["tiktok"]); assert!(s.por_donde("tiktok", Modo::Aviso, 62_002).1); assert_eq!(s.por_donde("tiktok", Modo::Comando, 62_003).0, ["tiktok"]); assert!(s.por_donde("tiktok", Modo::Local, 62_004).0.is_empty());
        s.cfg["features"]["chatbot"]["kick"] = json!(true); assert_eq!(s.por_donde("kick", Modo::Comando, 62_004), (vec![], false));
    }
    #[test]
    fn no_se_repite_lo_que_escribe() {
        eco_apunta("kick", "@Ana  tienes 50 puntos (nivel 1)");
        assert!(!eco(&chat("x", "x", "twitch", "@ana tienes 50 puntos (nivel 1)"))); assert!(eco(&chat("kick:canal", "Canal", "kick", "@ana tienes 50 puntos (nivel 1)")));
        assert!(!eco(&chat("kick:otro", "Otro", "kick", "@ana tienes 50 puntos (nivel 1)")), "solo una vez");
    }
    #[tokio::test]
    async fn regla_que_cuesta_puntos() {
        let mut s = st(); s.running = true; s.cfg["points"]["ana"] = json!({ "nick": "Ana", "avatar": "", "points": 3, "logros": {} });
        let r = json!({ "id": "r", "name": "TNT", "enabled": true, "cost": 50, "trigger": { "type": "chat", "command": "!tnt" }, "actions": [{ "type": "wait" }] });
        s.fire(&r, &chat("ana", "Ana", "tiktok", "!tnt"), 1); assert_eq!(dicho(&s), "@Ana necesitas 50 puntos para eso y tienes 3"); assert!(s.queue.is_empty());
        s.fire(&r, &chat("ana", "Ana", "tiktok", "!tnt"), 1); assert_eq!(s.bot_log.len(), 1, "no lo repite sin parar");
        s.cfg["points"]["ana"]["points"] = json!(60); s.fire(&r, &chat("ana", "Ana", "tiktok", "!tnt"), 1); assert_eq!((s.queue.len(), n0(&s.cfg["points"]["ana"]["points"])), (1, 10.0));
    }
    #[tokio::test]
    async fn los_likes_sueltos_suman() {
        let mut s = st(); let u = json!({ "id": "ana", "nick": "Ana", "avatar": "" });
        let dados: f64 = (0..10).map(|_| s.puntos_por_likes("ana", 3.0, 1.0)).sum(); assert_eq!(dados, 3.0);
        assert_eq!(s.puntos_por_likes("leo", 25.0, 2.0), 5.0); assert_eq!(s.puntos_por_likes("leo", 25.0, 0.0), 0.0); s.add_points(&u, 0.0, "likes", 0.0, 3.0, true); assert_eq!(n0(&s.cfg["points"]["ana"]["likes"]), 3.0);
    }
    #[tokio::test]
    async fn subir_de_nivel_se_avisa() {
        let mut s = st(); let u = json!({ "id": "ana", "nick": "Ana", "avatar": "" });
        s.add_points(&u, 50.0, "prueba", 0.0, 0.0, false); assert!(s.bot_log.is_empty()); s.add_points(&u, 60.0, "prueba", 0.0, 0.0, false); assert!(dicho(&s).ends_with("@Ana subió al nivel 2"), "{}", dicho(&s));
    }
}
