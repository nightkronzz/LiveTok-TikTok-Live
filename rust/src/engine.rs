//! Motor de reglas: evento normalizado → reglas del perfil activo → cola de acciones.
//! Regla: { id, name, enabled, cooldown, userCooldown, oncePerUser, minQuantity, perUnit, cost, chance, who,
//!          trigger: { type, gift, giftCoins, minCoins, likes, command }, actions: [...] }
use crate::state::{broadcast, log, Job, State, ST};
use crate::store;
use crate::util::*;
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::time::Duration;

/// Contadores del live a cero.
pub fn cero() -> Value { json!({ "likes": 0, "coins": 0, "follows": 0, "shares": 0, "gifts": 0, "viewers": 0, "joins": 0, "peakViewers": 0, "subs": 0, "chats": 0, "redeems": 0, "raids": 0 }) }

impl State {
    pub fn reset_session(&mut self) {
        self.historial_guarda();
        self.stats = cero();
        self.session_earned = 0.0;
        self.session();
        self.top_gifters = Map::new(); self.top_likers = Map::new();
        self.like_acc.clear(); self.like_rest.clear(); self.once_users.clear(); self.rt.vistos.clear();
        self.extras_reset(); self.rt.disparos.clear(); broadcast(json!({ "kind": "saltos" }));
        crate::vivo::reset();
        self.push_stats();
    }
    fn stat(&self, k: &str) -> f64 { n0(&self.stats[k]) }
    fn stat_add(&mut self, k: &str, x: f64) { self.stats[k] = jn(self.stat(k) + x); }

    /// Los contadores cambian con cada like: al panel y a los overlays se les mandan juntos, unas pocas veces por segundo.
    pub fn push_stats(&mut self) {
        use std::sync::atomic::{AtomicBool, Ordering};
        static PENDIENTE: AtomicBool = AtomicBool::new(false);
        crate::sesion::toca();
        match tokio::runtime::Handle::try_current() {
            Ok(h) => if !PENDIENTE.swap(true, Ordering::SeqCst) { h.spawn(async { tokio::time::sleep(Duration::from_millis(150)).await; PENDIENTE.store(false, Ordering::SeqCst); ST.lock().manda_stats(); }); },
            Err(_) => self.manda_stats(),
        }
        let s = self.stats.clone();
        self.check_stat_goals(&s);
        self.retos_mira();
        self.hitos_mira();
    }
    fn manda_stats(&self) {
        let sort = |o: &Map<String, Value>, k: &str| { let mut v: Vec<Value> = o.values().cloned().collect(); v.sort_by(|a, b| n0(&b[k]).partial_cmp(&n0(&a[k])).unwrap_or(std::cmp::Ordering::Equal)); v.truncate(10); v };
        let stats = spread(&self.stats, json!({ "points": jn(self.session_earned) }));
        let goals = self.goal_view(None);
        broadcast(json!({ "kind": "stats", "stats": stats, "goals": goals, "top": sort(&self.top_gifters, "coins"), "topLikes": sort(&self.top_likers, "likes"), "topPoints": self.top(10) }));
    }

    /// ¿El regalo del evento es el elegido (por nombre es/en, id y precio)? Vacío = cualquiera.
    pub fn gift_matches(&self, want: &Value, coins: &Value, gift: &Value) -> bool {
        if !truthy(want) { return true; }
        let w = js(want).to_lowercase(); let id = js(&gift["id"]);
        let ok = w == js(&gift["name"]).to_lowercase() || w == id || crate::gifts::ids(&w).map_or(false, |s| s.contains(&id));
        ok && (!truthy(coins) || num(&gift["coins"]) == num(coins))
    }
    pub fn is_blocked(&self, user: &Value) -> bool {
        let id = js(&user["id"]).to_lowercase();
        arr(&self.cfg["settings"]["blocked"]).iter().any(|x| js(x).to_lowercase().trim_start_matches('@') == id)
    }

    // ---------- entrada de eventos ----------
    pub fn handle(&mut self, ev: &Value) {
        let t = js(&ev["type"]);
        if self.fuera(ev) { return; }
        if self.extras_event(ev) { return; }
        let s = self.cfg["settings"].clone();
        let user = &ev["user"]; let uid = js(&user["id"]);
        if t != "viewers" {
            // Quien ya estaba antes de existir los logros recibe los que le tocan sin avisar.
            let de_antes = self.cfg["points"].get(&uid).map_or(false, |u| u.get("logros").is_none());
            self.touch(user);
            if de_antes { self.logros_mira(&uid, false); }
            self.publico_evento(ev);
        }
        match t.as_str() {
            "gift" => {
                let total = n0(&ev["gift"]["coins"]) * n0(&ev["gift"]["count"]);
                self.stat_add("coins", total); self.stat_add("gifts", n0(&ev["gift"]["count"]));
                let e = self.top_gifters.entry(uid.clone()).or_insert_with(|| spread(&crate::vivo::sin_insignias(user), json!({ "coins": 0 })));
                e["coins"] = jn(n0(&e["coins"]) + total); e["nick"] = user["nick"].clone();
                self.add_points(user, total * num(&s["pointsPerCoin"]), "regalo", total, 0.0, true);
            }
            "like" => {
                let likes = n0(&ev["likes"]);
                self.stats["likes"] = jn((self.stat("likes") + likes).max(n0(&ev["totalLikes"])));
                let e = self.top_likers.entry(uid.clone()).or_insert_with(|| spread(&crate::vivo::sin_insignias(user), json!({ "likes": 0 })));
                e["likes"] = jn(n0(&e["likes"]) + likes);
                let p = self.puntos_por_likes(&uid, likes, n0(&s["pointsPerLikes"]));
                self.add_points(user, p, "likes", 0.0, likes, true);
            }
            "follow" => { self.stat_add("follows", 1.0); self.add_points(user, num(&s["pointsPerFollow"]), "seguir", 0.0, 0.0, true); }
            "subscribe" => { let n = nd(&ev["count"], 1.0).max(1.0); self.stat_add("subs", n); let p = if s["pointsPerSub"].is_null() { 100.0 } else { num(&s["pointsPerSub"]) }; self.add_points(user, p * n, "suscripción", 0.0, 0.0, true); }
            "redeem" => self.stat_add("redeems", 1.0),
            "raid" => self.stat_add("raids", 1.0),
            "share" => { self.stat_add("shares", 1.0); self.add_points(user, num(&s["pointsPerShare"]), "compartir", 0.0, 0.0, true); }
            "join" => self.stat_add("joins", 1.0),
            "viewers" => {
                let v = n0(&ev["viewers"]);
                self.stats["viewers"] = jn(v); self.stats["peakViewers"] = jn(self.stat("peakViewers").max(v));
                crate::eventapi::emit(ev); // también a la API de eventos (como «roomUser»)
                self.push_stats(); return;
            }
            "chat" => self.stat_add("chats", 1.0),
            _ => {}
        }
        self.on_event(ev); self.energia_evento(ev);
        // Los regalos llevan las monedas que ese usuario ha mandado en el directo (para los rangos del overlay «Rank up»).
        if t == "gift" { let mut e2 = ev.clone(); e2["userCoins"] = self.top_gifters.get(&uid).map(|x| x["coins"].clone()).unwrap_or(json!(0)); broadcast(json!({ "kind": "event", "event": e2 })); }
        // Quien entra lleva lo que se sabe de esa persona en tu canal: a cuántos lives ha venido y cuánto ha donado.
        else if t == "join" { let p = &self.cfg["points"][&uid]; let mut e2 = ev.clone(); e2["canal"] = json!({ "lives": p["asis"]["n"], "monedas": p["coins"], "tiempo": p["tv"]["t"] }); broadcast(json!({ "kind": "event", "event": e2 })); }
        else { broadcast(json!({ "kind": "event", "event": ev })); }
        crate::eventapi::emit(ev);
        self.push_stats();
        self.publico_despues(ev);
        self.escena_evento(ev);
        if t == "gift" { self.cadena_regalo(ev); self.clip_regalo(ev); }
        let rules = store::active_rules(&self.cfg).clone();
        // Las reglas «comodín» (fallback) solo se disparan si ninguna regla normal coincide con el evento;
        // si coinciden varias comodín, gana la más concreta (la de mayor «monedas mínimas»).
        let mut hits: Vec<(&Value, usize)> = Vec::new();
        for rule in arr(&rules) {
            if !truthy(&rule["enabled"]) { continue; }
            let times = self.matches(rule, ev);
            if times > 0 { hits.push((rule, times)); }
        }
        let min_coins = |r: &Value| r["trigger"]["minCoins"].as_f64().unwrap_or(0.0);
        // Los comodines se agrupan por tipo: los del subathon (acción Temporizador → sumar) solo ceden ante otras reglas del
        // subathon, y el resto ante el resto. Así una alerta de «regalo grande» no le quita el tiempo al «resto de regalos».
        let timer_rule = |r: &Value| arr(&r["actions"]).iter().any(|a| js(&a["type"]) == "timer" && so(&a["op"], "add") == "add");
        // «Cuando alguien suma monedas» va aparte: no le quita el regalo al comodín.
        let specific = |k: bool| hits.iter().any(|(r, _)| !truthy(&r["fallback"]) && r["trigger"]["type"] != "suma" && timer_rule(r) == k);
        let top = |k: bool| hits.iter().filter(|(r, _)| truthy(&r["fallback"]) && timer_rule(r) == k).map(|(r, _)| min_coins(r)).fold(0.0, f64::max);
        let (spec_t, spec_o, top_t, top_o) = (specific(true), specific(false), top(true), top(false));
        for (rule, times) in hits {
            let k = timer_rule(rule);
            if truthy(&rule["fallback"]) && (if k { spec_t } else { spec_o } || min_coins(rule) < if k { top_t } else { top_o }) { continue; }
            self.fire(rule, ev, times);
        }
    }

    /// Cuántas veces debe dispararse la regla (0 = no coincide).
    pub fn matches(&mut self, rule: &Value, ev: &Value) -> usize {
        let t = &rule["trigger"];
        let et = js(&ev["type"]);
        let de_suma = et == "gift" && t["type"] == "suma";
        if js(&t["type"]) != et && !de_suma { return 0; }
        // Plataforma: vacío = todas; si no, solo esa (tiktok, kick o twitch).
        let pf = so(&t["platform"], "");
        if !pf.is_empty() && pf != "all" && pf != so(&ev["platform"], "tiktok") { return 0; }
        let max = n0(&self.cfg["settings"]["maxRepeat"]);
        if de_suma { let g = &ev["gift"]; return crate::momentos::suma(t, self.top_gifters.get(&js(&ev["user"]["id"])).map_or(0.0, |x| n0(&x["coins"])), n0(&g["coins"]) * n0(&g["count"])); }
        match et.as_str() {
            "gift" => {
                if !self.gift_matches(&t["gift"], &t["giftCoins"], &ev["gift"]) { return 0; }
                if truthy(&t["minCoins"]) && n0(&ev["gift"]["coins"]) < num(&t["minCoins"]) { return 0; }
                if truthy(&t["maxCoins"]) && n0(&ev["gift"]["coins"]) > num(&t["maxCoins"]) { return 0; }
                if truthy(&rule["minQuantity"]) && n0(&ev["gift"]["count"]) < num(&rule["minQuantity"]) { return 0; }
                if truthy(&rule["perUnit"]) { n0(&ev["gift"]["count"]).min(max).max(0.0) as usize } else { 1 }
            }
            "like" => {
                let every = nd(&t["likes"], 1.0).max(1.0);
                let id = js(&rule["id"]);
                let now = self.like_acc.get(&id).copied().unwrap_or(0.0) + n0(&ev["likes"]);
                self.like_acc.insert(id, now % every);
                (now / every).floor().min(max).max(0.0) as usize
            }
            "redeem" if truthy(&t["reward"]) => {
                let want = js(&t["reward"]).trim().to_lowercase();
                let title = js(&ev["reward"]["title"]).trim().to_lowercase();
                if title == want || js(&ev["reward"]["id"]) == js(&t["reward"]) { 1 } else { 0 }
            }
            "raid" => if n0(&ev["viewers"]) >= n0(&t["minViewers"]) { 1 } else { 0 },
            "chat" if truthy(&t["command"]) => crate::respuestas::coincide(&js(&ev["comment"]), &so(&ev["para"], ""), &js(&t["command"])) as usize,
            _ => 1,
        }
    }

    pub fn fire(&mut self, rule: &Value, ev: &Value, times: usize) {
        let now = now_ms();
        let who = so(&rule["who"]["mode"], "all");
        if who != "all" && !self.allowed(&ev["user"], &who, &rule["who"]) { return; }
        let id = js(&rule["id"]); let uid = js(&ev["user"]["id"]);
        let cd = n0(&rule["cooldown"]) * 1000.0;
        if cd > 0.0 && ((now - self.cooldowns.get(&id).copied().unwrap_or(0)) as f64) < cd { return; }
        let ukey = format!("{id}|{uid}");
        let ucd = n0(&rule["userCooldown"]) * 1000.0;
        if ucd > 0.0 && ((now - self.user_cooldowns.get(&ukey).copied().unwrap_or(0)) as f64) < ucd { return; }
        if truthy(&rule["oncePerUser"]) {
            let set = self.once_users.entry(id.clone()).or_insert_with(HashSet::new);
            if set.contains(&uid) { return; }
            set.insert(uid.clone());
        }
        // «Probabilidad»: se sortea cada vez; en una racha, cada regalo por separado. Si no toca, no se cobra.
        let times = toca(n0(&rule["chance"]), times, rand_f);
        if times == 0 { self.cooldowns.insert(id, now); self.user_cooldowns.insert(ukey, now); return; }
        let name = js(&rule["name"]);
        if num(&rule["cost"]) > 0.0 && !self.charge(&ev["user"], num(&rule["cost"]), &name) {
            log(format!("✖ {name}: {} no tiene {} {}", js(&ev["user"]["nick"]), js(&rule["cost"]), js(&self.cfg["features"]["currency"])));
            // Que sepa por qué no pasó nada, sin repetírselo a cada intento.
            let k = format!("sinpuntos|{uid}");
            if js(&ev["type"]) == "chat" && now - self.user_cooldowns.get(&k).copied().unwrap_or(0) >= 10_000 {
                self.user_cooldowns.insert(k, now); let tiene = n0(&self.cfg["points"][&uid]["points"]);
                self.bot("ruleNoPoints", json!({ "cost": rule["cost"], "points": crate::features::group_es(tiene), "regla": name }), &ev["user"]);
            }
            return;
        }
        self.cooldowns.insert(id.clone(), now);
        self.user_cooldowns.insert(ukey, now);
        log(format!("▶ {name} ×{times} ({})", js(&ev["user"]["nick"])));
        self.salta(rule, times);
        for i in 0..times { for a in arr(&rule["actions"]) { self.queue.push_back(Job { action: a.clone(), ev: ev.clone(), rule: name.clone(), unit: i }); } }
        self.drain();
    }

    /// Avisa de que saltó una regla y lleva la cuenta de este live.
    fn salta(&mut self, rule: &Value, times: usize) {
        let n = self.rt.disparos.entry(js(&rule["id"])).or_default(); *n += times as u64;
        broadcast(json!({ "kind": "fired", "rule": rule["id"], "name": rule["name"], "times": times, "total": *n }));
    }
    /// Arranca el procesado de la cola si no está en marcha.
    pub fn drain(&mut self) {
        // En pausa las acciones esperan (con un tope).
        if self.pausa { self.queue.truncate(crate::retos::ESPERA_MAX); return; }
        if self.running { return; }
        self.running = true;
        tokio::spawn(drain_loop());
    }
    pub fn clear_queue(&mut self) -> usize { let n = self.queue.len(); self.queue.clear(); n }

    /// Ejecuta las acciones de una regla sin comprobar su disparador (metas, temporizadores, ruleta…).
    pub fn run_rule(&mut self, rule_id: &Value, ev: Option<Value>) {
        let rid = js(rule_id);
        let rule = arr(&self.cfg["profiles"]).iter().flat_map(|p| arr(&p["rules"]).iter()).find(|r| js(&r["id"]) == rid).cloned();
        let Some(rule) = rule else { log(format!("✖ Regla no encontrada: {rid}")); return };
        let ev = ev.unwrap_or_else(|| json!({ "type": "system", "user": { "id": "livetok", "nick": "LiveTok", "avatar": "" } }));
        let name = js(&rule["name"]);
        log(format!("▶ {name} (automática)"));
        self.salta(&rule, 1);
        for a in arr(&rule["actions"]) { self.queue.push_back(Job { action: a.clone(), ev: ev.clone(), rule: name.clone(), unit: 0 }); }
        self.drain();
    }

    // ---------- plantillas ----------
    pub fn vars(&self, ev: &Value) -> Map<String, Value> {
        let u = &ev["user"]; let g = &ev["gift"];
        let comment = crate::respuestas::limpio(&sd(&ev["comment"], ""), &so(&ev["para"], ""));
        let mut m = Map::new();
        m.insert("user".into(), if u["id"].is_string() { json!(crate::respuestas::sin_prefijo(&js(&u["id"]))) } else { u["id"].clone() }); m.insert("nick".into(), u["nick"].clone()); m.insert("avatar".into(), u["avatar"].clone());
        m.insert("gift".into(), if g.is_object() { g["name"].clone() } else { json!("") });
        m.insert("count".into(), if g.is_object() { g["count"].clone() } else { json!(1) });
        m.insert("coins".into(), if g.is_object() { jn(num(&g["coins"]) * num(&g["count"])) } else { json!(0) });
        m.insert("comment".into(), json!(comment));
        m.insert("args".into(), json!(comment.split(' ').skip(1).collect::<Vec<_>>().join(" ")));
        m.insert("likes".into(), if ev["likes"].is_null() { json!(0) } else { ev["likes"].clone() });
        m.insert("player".into(), json!(so(&self.cfg["settings"]["minecraftPlayer"], "@p")));
        let p = so(&ev["platform"], "tiktok");
        m.insert("platform".into(), json!(match p.as_str() { "kick" => "Kick", "twitch" => "Twitch", _ => "TikTok" }));
        m.insert("reward".into(), json!(so(&ev["reward"]["title"], "")));
        m.insert("rewardCost".into(), jn(n0(&ev["reward"]["cost"])));
        m.insert("viewers".into(), jn(n0(&ev["viewers"])));
        m.insert("valor".into(), jn(n0(&ev["valor"])));
        m.insert("total".into(), self.top_gifters.get(&js(&u["id"])).map_or(json!(0), |x| x["coins"].clone()));
        m.insert("months".into(), jn(nd(&ev["months"], 1.0)));
        if !g.is_object() && js(&ev["type"]) == "subscribe" { m.insert("count".into(), jn(nd(&ev["count"], 1.0))); }
        m
    }
    pub fn fill(&self, tpl: &Value, ev: &Value, safe: bool) -> String { fill_with(&self.vars(ev), &sd(tpl, ""), safe) }
}

/// De tantas veces, cuántas tocan con esa probabilidad en %. Sin poner (0) o 100, todas.
fn toca(p: f64, veces: usize, mut azar: impl FnMut() -> f64) -> usize { if p <= 0.0 || p >= 100.0 { veces } else { (0..veces).filter(|_| azar() * 100.0 < p).count() } }

#[cfg(test)]
#[test]
fn la_probabilidad_sortea_cada_vez() {
    assert_eq!((toca(0.0, 3, || 0.99), toca(100.0, 3, || 0.99), toca(50.0, 3, || 0.49), toca(50.0, 3, || 0.5)), (3, 3, 3, 0));
    let mut n = 0.0; assert_eq!(toca(30.0, 10, || { n += 0.1; n - 0.1 }), 3);
}

/// Sustituye {clave}. En comandos (safe) solo se permiten caracteres seguros (evita inyectar comandos o romper JSON/NBT).
pub fn fill_with(v: &Map<String, Value>, tpl: &str, safe: bool) -> String {
    let re = regex::Regex::new(r"\{(\w+)\}").unwrap();
    re.replace_all(tpl, |c: &regex::Captures| {
        let k = &c[1];
        match v.get(k) {
            None => c[0].to_string(),
            Some(val) => {
                let s = if val.is_null() { "undefined".to_string() } else { js(val) };
                if safe && k != "player" { cut(&s.chars().filter(|ch| ch.is_alphanumeric() || *ch == ' ' || *ch == '_' || *ch == '.' || *ch == '-').collect::<String>(), 40) } else { s }
            }
        }
    }).to_string()
}

async fn drain_loop() {
    loop {
        let job = { let mut st = ST.lock(); if st.pausa { st.running = false; return; } match st.queue.pop_front() { Some(j) => j, None => { st.running = false; return; } } };
        if let Err(e) = run(&job.action, &job.ev, job.unit).await { log(format!("✖ {}: {e}", if job.rule.is_empty() { "acción" } else { &job.rule })); }
    }
}

async fn sleep_ms(ms: f64) { if ms > 0.0 { tokio::time::sleep(Duration::from_millis(ms as u64)).await; } }

/// Envía un comando a Minecraft: Java por RCON o a través del juego del streamer, y Bedrock por /connect.
pub async fn minecraft(cmd: &str) -> anyhow::Result<String> {
    use crate::mcenlace::{manda, ruta, Ruta};
    let r = ruta(&ST.lock().cfg);
    match r { Ruta::Bedrock => crate::bedrock::run(cmd).await, Ruta::Juego => manda(cmd).await, Ruta::Rcon(c) => crate::rcon::run_command(&c, cmd).await }
}
pub async fn run_minecraft(command: &Value, ev: &Value) -> anyhow::Result<()> {
    let cmds: Vec<String> = sd(command, "").split('\n').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
    for c in cmds {
        crate::retos::aguarda().await;
        let filled = ST.lock().fill(&json!(c), ev, true);
        let out = minecraft(&filled).await?;
        if !out.is_empty() { let re = regex::Regex::new(r"§.").unwrap(); log(format!("⛏ {}", cut(&re.replace_all(&out, ""), 200))); }
    }
    Ok(())
}
pub async fn run_setup(commands: Vec<String>) -> anyhow::Result<()> {
    let ev = json!({ "type": "setup", "user": { "id": "livetok", "nick": "LiveTok", "avatar": "" } });
    for c in commands { run_minecraft(&json!(c), &ev).await?; }
    Ok(())
}

// ---------- acciones ----------
pub async fn run(a: &Value, ev: &Value, unit: usize) -> anyhow::Result<()> {
    let screen = clampf(nd(&a["screen"], 1.0), 1.0, 8.0) as usize;
    let (max_queue, obs_cfg) = { let st = ST.lock(); (st.cfg["features"]["screens"].get(screen - 1).cloned().filter(|v| !v.is_null()).unwrap_or(json!(10)), st.cfg["settings"]["obs"].clone()) };
    let b = |m: Value| broadcast(spread(&m, json!({ "screen": screen, "maxQueue": max_queue })));
    let user = &ev["user"]; let gift = &ev["gift"];
    let gimg = |fallback: &Value| if truthy(&gift["image"]) { gift["image"].clone() } else { fallback.clone() };
    match js(&a["type"]).as_str() {
        "alert" => {
            // Una sola alerta por regalo aunque la regla se repita por unidad (5 rosas = 1 alerta «×5»).
            if unit > 0 { return Ok(()); }
            let (title, text) = { let st = ST.lock(); (st.fill(&json!(so(&a["title"], "{nick}")), ev, false), st.fill(&a["text"], ev, false)) };
            let image = if a["image"] == "gift" { gimg(&user["avatar"]) } else if truthy(&a["image"]) { a["image"].clone() } else { user["avatar"].clone() };
            b(json!({ "kind": "alert", "alert": { "title": title, "text": text, "image": image, "sound": so(&a["sound"], ""), "duration": nd(&a["duration"], 5.0), "style": so(&a["style"], "default") } }));
            if truthy(&a["wait"]) { sleep_ms(nd(&a["duration"], 5.0) * 1000.0).await; }
        }
        "sound" => b(json!({ "kind": "sound", "file": a["file"], "volume": if a["volume"].is_null() { json!(1) } else { a["volume"].clone() }, "queue": false })),
        "effect" => b(json!({ "kind": "effect", "effect": so(&a["effect"], "confetti"), "amount": nd(&a["amount"], 1.0), "image": gimg(&user["avatar"]), "avatar": user["avatar"], "nick": user["nick"] })),
        "media" => {
            b(json!({ "kind": "media", "url": so(&a["url"], "jumpscare"), "duration": nd(&a["duration"], 3.0), "fullscreen": truthy(&a["fullscreen"]), "volume": if a["volume"].is_null() { json!(1) } else { a["volume"].clone() }, "sound": so(&a["sound"], "") }));
            if truthy(&a["wait"]) { sleep_ms(nd(&a["duration"], 3.0) * 1000.0).await; }
        }
        "tts" => {
            if unit > 0 { return Ok(()); }
            let st = ST.lock();
            let mut v = st.vars(ev); v.insert("nick".into(), json!(st.nombre_voz(&sd(&user["nick"], ""), &sd(&user["id"], ""))));
            let text = fill_with(&v, &so(&a["text"], "{nick} dice {args}"), false);
            st.say(&text, if truthy(&a["voice"]) { Some(js(&a["voice"])) } else { None }, None);
        }
        "minecraft" => {
            let reps = clampf(nd(&a["repeat"], 1.0), 1.0, 64.0) as usize;
            for _ in 0..reps { run_minecraft(&a["command"], ev).await?; if truthy(&a["delayMs"]) { sleep_ms(num(&a["delayMs"])).await; } }
        }
        "keys" => {
            crate::agents::keys(&js(&a["keys"]), &a["holdMs"]).await?;
            if truthy(&a["delayMs"]) { sleep_ms(num(&a["delayMs"])).await; }
        }
        "wheel" => {
            let wheel = { let st = ST.lock(); let ws = arr(&st.cfg["wheels"]); ws.iter().find(|w| w["id"] == a["wheel"]).or(ws.first()).cloned().unwrap_or(Value::Null) };
            let segs = arr(&wheel["segments"]).to_vec();
            if segs.is_empty() { anyhow::bail!("No hay ruleta configurada"); }
            let idx = rand_idx(segs.len()); let seg = &segs[idx];
            let spin = nd(&a["spinSeconds"], 5.0);
            b(json!({ "kind": "wheel", "wheel": wheel, "index": idx, "seconds": jn(spin), "user": user["nick"] }));
            sleep_ms(spin * 1000.0 + 300.0).await;
            log(format!("🎡 Ruleta: {} ({})", js(&seg["label"]), js(&user["nick"])));
            if truthy(&seg["command"]) { if let Err(e) = run_minecraft(&seg["command"], ev).await { log(format!("✖ Ruleta: {e}")); } }
            if truthy(&seg["keys"]) { if let Err(e) = crate::agents::keys(&js(&seg["keys"]), &json!(80)).await { log(format!("✖ Ruleta: {e}")); } }
            sleep_ms(1500.0).await;
        }
        "obs" => {
            if !truthy(&obs_cfg["enabled"]) { anyhow::bail!("OBS WebSocket no está activado en Ajustes"); }
            if js(&a["op"]) == "scene" { crate::obs::set_scene(&obs_cfg, &a["scene"]).await?; }
            else { crate::obs::set_source_visible(&obs_cfg, &a["scene"], &a["source"], &a["visible"]).await?; }
        }
        "roblox" => crate::roblox::send(a, &sd(&user["nick"], ""))?,
        "webhook" => { http().post(js(&a["url"])).json(&json!({ "event": ev, "tag": so(&a["tag"], "") })).send().await?; }
        "points" => { ST.lock().add_points(user, n0(&a["amount"]), "", 0.0, 0.0, true); }
        "wait" => sleep_ms(nd(&a["ms"], 500.0).min(120000.0)).await,
        "goal" => {
            let amount = if (so(&a["op"], "add") == "add") && truthy(&a["useCount"]) { jn(if truthy(&gift["count"]) { num(&gift["count"]) } else { 1.0 } * nd(&a["amount"], 1.0)) } else { a["amount"].clone() };
            ST.lock().control_goal(&so(&a["goal"], "c1"), &so(&a["op"], "add"), &amount)?;
        }
        "timer" => {
            let op = so(&a["op"], "add"); let secs = n0(&a["seconds"]);
            if op == "add" && secs != 0.0 {
                // «Por moneda» multiplica por las monedas del regalo (×cantidad); «por espectador», por los de la raid.
                let mult = match js(&a["per"]).as_str() { "coin" => (n0(&gift["coins"]) * nd(&gift["count"], 1.0)).max(0.0), "viewer" => n0(&ev["viewers"]).max(0.0), "count" => nd(&ev["count"], 1.0), _ => 1.0 };
                let reason = match js(&ev["type"]).as_str() {
                    "gift" => format!("{}× {}", so(&gift["count"], "1"), so(&gift["name"], "regalo")), "follow" => "nuevo seguidor".into(), "share" => "compartió el live".into(),
                    "subscribe" => "suscripción".into(), "like" => format!("{} likes", so(&ev["likes"], "1")), "redeem" => so(&ev["reward"]["title"], "recompensa"),
                    "raid" => format!("raid de {}", so(&ev["viewers"], "0")), "chat" => so(&ev["comment"], ""), _ => String::new() };
                ST.lock().timer_add_by(secs * mult, user, &cut(&reason, 40));
            } else { ST.lock().timer_control(&op, secs); }
        }
        "drop" => { ST.lock().start_drop(&json!({ "count": a["count"], "value": a["value"], "timeout": a["timeout"] })); }
        "chat" => {
            let mut st = ST.lock(); let text = st.fill(&a["text"], ev, false);
            st.escribe_regla(&text, ev);
        }
        "streamerbot" => crate::streamerbot::do_action(&a["action"], json!({ "user": user["id"], "nick": user["nick"], "gift": gift["name"], "count": gift["count"], "comment": ev["comment"] })).await?,
        "rule" => { if truthy(&a["rule"]) { ST.lock().run_rule(&a["rule"], Some(ev.clone())); } }
        "battle" => {
            let mut st = ST.lock();
            match js(&a["op"]).as_str() { "start" => st.start_battle(&a["seconds"]), "stop" => st.end_battle(), _ => st.reset_battle() }
        }
        // ----- nuevas (extras.rs) -----
        "wins" => { ST.lock().wins_op(&so(&a["op"], "win"), nd(&a["amount"], 1.0)); }
        "poll" => {
            let mut st = ST.lock();
            if js(&a["op"]) == "close" { st.poll_close(); } else { st.poll_start(&json!({ "question": a["question"], "options": a["options"], "seconds": a["seconds"] }))?; }
        }
        "frenzy" => { let mut st = ST.lock(); if js(&a["op"]) == "stop" { st.frenzy_end(false); } else { st.frenzy_start(nd(&a["target"], 5000.0), nd(&a["seconds"], 30.0), &a["rule"]); } }
        "bonus" => { let mut st = ST.lock(); if js(&a["op"]) == "stop" { st.bonus_stop(); } else { st.bonus_start(nd(&a["mult"], 2.0), nd(&a["seconds"], 60.0)); } }
        "clip" => { if unit == 0 { ST.lock().clip(&so(&a["name"], "Regla"), user); } }
        "juego" => { if unit == 0 { ST.lock().juego_empieza(&so(&a["juego"], "azar"))?; } }
        "pausa" => { ST.lock().pausa_op(Some(true)); }
        // ----- luces.rs y momentos.rs -----
        "luces" => { if unit == 0 { crate::luces::accion(a, ev)?; } }
        // Con «!pantalla hola» se enseña «hola».
        "destaca" => { if unit == 0 { let c = js(&ev["comment"]); let c = if c.starts_with('!') { c.split_once(' ').map_or("", |x| x.1) } else { c.as_str() }; ST.lock().destaca(&json!({ "user": user, "comment": c, "seconds": a["seconds"], "platform": ev["platform"] })); } }
        "azar" => crate::momentos::azar(a, ev)?,
        "mcvoto" => { if unit == 0 { ST.lock().modo_vota(a)?; } }
        "mcmodo" => { if unit == 0 { crate::server::modo_haz(&js(&a["modo"]), &so(&a["op"], "start")).await?; } }
        "perfil" => { if unit == 0 { ST.lock().perfil_activa(&js(&a["perfil"]))?; } }
        "captcha" => {
            if unit > 0 { return Ok(()); }
            ST.lock().captcha_start(&so(&a["captcha"], "random"), user);
            if a["window"] != json!(false) { tokio::spawn(async { crate::captcha_window(true); }); }
        }
        "spinner" => {
            let picked = ST.lock().spinner_pick(&a["spinner"]);
            let Some((sp, idx)) = picked else { anyhow::bail!("No hay ruleta de rareza configurada") };
            let secs = nd(&sp["seconds"], 6.0);
            broadcast(json!({ "kind": "spinner", "spinner": sp, "index": idx, "seconds": jn(secs), "user": user, "screen": screen }));
            sleep_ms(secs * 1000.0 + 400.0).await;
            let item = sp["items"][idx].clone();
            log(format!("🎰 {}: {} ({}) — {}", so(&sp["name"], "Ruleta"), js(&item["label"]), so(&item["rarity"], "common"), js(&user["nick"])));
            if truthy(&item["rule"]) { ST.lock().run_rule(&item["rule"], Some(ev.clone())); }
            sleep_ms(1200.0).await;
        }
        other => anyhow::bail!("Acción desconocida: {}", if a["type"].is_null() { "undefined" } else { other }),
    }
    Ok(())
}
