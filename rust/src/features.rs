//! Funciones interactivas que no son "reglas": metas y contadores, últimos X, mejor regalo/racha, likeatón,
//! temporizador de subathon, ruleta de puntos, lluvia de puntos, subasta, batalla de regalos, temporizadores
//! periódicos, sonidos rápidos, TTS del chat, comandos de chat y bot de respuestas.
use crate::state::{broadcast, log, Drop, State, ST};
use crate::store;
use crate::util::*;
use serde_json::{json, Value};
use std::collections::HashSet;

const COLORS: [&str; 8] = ["#a855f7", "#ec4899", "#22d3ee", "#f59e0b", "#10b981", "#ef4444", "#6366f1", "#84cc16"];
fn now() -> i64 { now_ms() }

/// Relojes: 1 s (subathon, subasta, batalla, lluvia) y 10 s (likeatón, temporizadores periódicos, lluvia automática).
pub fn start_ticks() {
    tokio::spawn(async { let mut i = tokio::time::interval(std::time::Duration::from_secs(1)); i.tick().await; loop { i.tick().await; ST.lock().tick1(); } });
    tokio::spawn(async { let mut i = tokio::time::interval(std::time::Duration::from_secs(10)); i.tick().await; loop { i.tick().await; ST.lock().tick10(); } });
    tokio::spawn(async { let v = crate::system::list_voices().await; ST.lock().voices = v; });
}

impl State {
    fn f(&self) -> &Value { &self.cfg["features"] }

    /// Estado que se reinicia en cada live.
    pub fn session(&mut self) {
        self.lastx = json!({});
        self.best = json!({ "gift": null, "streak": null });
        self.metas_del_live();
        if let Some(goals) = self.cfg["goals"].as_array_mut() {
            for g in goals {
                g["base"] = json!(0);
                if !g["origTarget"].is_null() { g["target"] = g["origTarget"].clone(); }
                if let Some(m) = g.as_object_mut() { m.remove("reached"); }
            }
        }
        store::save();
    }
    /// Metas propias y contadores de regalos con «Reiniciar al empezar un live».
    pub fn metas_del_live(&mut self) {
        for (si, lista) in [("counterReset", "counters"), ("resetSessionGoals", "customGoals")] {
            if !truthy(&self.cfg["features"][si]) { continue; }
            if let Some(a) = self.cfg["features"][lista].as_array_mut() { for g in a { g["value"] = json!(0); if let Some(m) = g.as_object_mut() { m.remove("reached"); } } }
        }
        store::save(); self.push_goals();
    }

    // ===================== entrada de eventos (antes de las reglas) =====================
    pub fn on_event(&mut self, ev: &Value) {
        let f = self.f().clone();
        let u = ev["user"].clone();
        let t = js(&ev["type"]);
        match t.as_str() {
            "gift" => {
                let total = n0(&ev["gift"]["coins"]) * n0(&ev["gift"]["count"]);
                self.lastx["gift"] = json!({ "user": u, "gift": ev["gift"] });
                if self.best["gift"].is_null() || total > n0(&self.best["gift"]["total"]) { self.best["gift"] = json!({ "user": u, "gift": ev["gift"], "total": jn(total) }); }
                let cnt = n0(&ev["gift"]["count"]);
                if cnt > 1.0 && (self.best["streak"].is_null() || cnt > n0(&self.best["streak"]["count"])) { self.best["streak"] = json!({ "user": u, "gift": ev["gift"], "count": ev["gift"]["count"] }); }
                self.timer_add_by(total * num(&f["timer"]["perCoin"]), &u, &format!("{}× {}", so(&ev["gift"]["count"], "1"), so(&ev["gift"]["name"], "regalo")));
                if truthy(&self.mtch["active"]) {
                    let id = js(&u["id"]);
                    let bids = ensure_obj(&mut self.mtch, "bids");
                    let b = bids.as_object_mut().unwrap().entry(id).or_insert_with(|| spread(&u, json!({ "coins": 0 })));
                    b["coins"] = jn(n0(&b["coins"]) + total); b["nick"] = u["nick"].clone();
                    self.push_match();
                }
                self.battle_gift(ev, true);
                self.thank(ev);
                let counters = arr(&f["counters"]).to_vec();
                for (i, c) in counters.iter().enumerate() {
                    if self.gift_matches(&c["gift"], &c["giftCoins"], &ev["gift"]) { self.goal_add(GoalRef::Counter(i), cnt, Some(ev.clone())); }
                }
            }
            "like" => { self.lastx["like"] = json!({ "user": u, "likes": ev["likes"] }); self.timer_add_by(n0(&ev["likes"]) * num(&f["timer"]["perLike"]), &u, &format!("{} likes", so(&ev["likes"], "1"))); }
            "follow" => { self.lastx["follow"] = json!({ "user": u }); self.timer_add_by(num(&f["timer"]["perFollow"]), &u, "follow"); }
            "share" => { self.lastx["share"] = json!({ "user": u }); self.timer_add_by(num(&f["timer"]["perShare"]), &u, "share"); }
            "subscribe" => { self.lastx["subscribe"] = json!({ "user": u }); self.timer_add_by(num(&f["timer"]["perSub"]) * nd(&ev["count"], 1.0), &u, "suscripción"); }
            "chat" => {
                self.lastx["chat"] = json!({ "user": u, "comment": ev["comment"] });
                self.timer_add_by(num(&f["timer"]["perChat"]), &u, "mensaje");
                self.chat_points(&u);
                // Los intentos de los juegos del chat no se leen.
                if !self.juego_chat(ev) { self.chat_tts(ev); }
                self.commands(ev);
            }
            _ => {}
        }
        if t != "viewers" && t != "join" { broadcast(json!({ "kind": "lastx", "lastx": self.lastx, "best": self.best })); }
        self.sounds(ev);
    }

    // ===================== metas =====================
    pub fn goal_view(&self, stats: Option<&Value>) -> Value {
        let stats = stats.unwrap_or(&self.stats);
        let metric = |g: &Value| match js(&g["metric"]).as_str() { "points" => self.session_earned, "followers" => self.followers, m => n0(&stats[m]) };
        let mut out = vec![];
        for g in arr(&self.cfg["goals"]) { out.push(json!({ "id": g["id"], "label": g["label"], "value": jn((metric(g) - n0(&g["base"])).max(0.0)), "target": g["target"], "kind": "stat" })); }
        for g in arr(&self.f()["customGoals"]) { out.push(json!({ "id": g["id"], "label": g["label"], "value": g["value"], "target": g["target"], "kind": "custom" })); }
        for g in arr(&self.f()["counters"]) { out.push(json!({ "id": g["id"], "label": g["label"], "value": g["value"], "target": g["target"], "kind": "counter", "gift": g["gift"] })); }
        Value::Array(out)
    }
    pub fn check_stat_goals(&mut self, stats: &Value) {
        let view = self.goal_view(Some(stats));
        let n = arr(&self.cfg["goals"]).len();
        for i in 0..n {
            let g = &self.cfg["goals"][i];
            let v = arr(&view).iter().find(|x| x["id"] == g["id"]).map(|x| n0(&x["value"])).unwrap_or(0.0);
            if n0(&g["target"]) > 0.0 && v >= n0(&g["target"]) && !truthy(&g["reached"]) { self.reached(GoalRef::Stat(i), v, None); }
        }
    }
    fn goal_mut(&mut self, r: GoalRef) -> &mut Value {
        match r { GoalRef::Stat(i) => &mut self.cfg["goals"][i], GoalRef::Custom(i) => &mut self.cfg["features"]["customGoals"][i], GoalRef::Counter(i) => &mut self.cfg["features"]["counters"][i] }
    }
    fn goal_add(&mut self, r: GoalRef, amount: f64, ev: Option<Value>) {
        let g = self.goal_mut(r);
        let v = (n0(&g["value"]) + amount).max(0.0);
        g["value"] = jn(v);
        let hit = n0(&g["target"]) > 0.0 && v >= n0(&g["target"]) && !truthy(&g["reached"]);
        if hit { self.reached(r, v, ev); }
        store::save(); self.push_goals();
    }
    fn reached(&mut self, r: GoalRef, value: f64, ev: Option<Value>) {
        let g = self.goal_mut(r).clone();
        self.goal_mut(r)["reached"] = json!(true);
        log(format!("🎯 Meta alcanzada: {}", js(&g["label"])));
        broadcast(json!({ "kind": "goalReached", "id": g["id"], "label": g["label"] }));
        if truthy(&g["rule"]) { self.run_rule(&g["rule"], ev); }
        let g = self.goal_mut(r);
        if g["origTarget"].is_null() { g["origTarget"] = g["target"].clone(); }
        match js(&g["onReach"]).as_str() {
            "double" => { g["target"] = jn(n0(&g["target"]) * 2.0); g["reached"] = json!(false); }
            "add" => { let step = nd(&g["step"], n0(&g["target"])).max(1.0); g["target"] = jn(n0(&g["target"]) + step); g["reached"] = json!(false); }
            "reset" => { if let GoalRef::Stat(_) = r { g["base"] = jn(n0(&g["base"]) + value); } else { g["value"] = json!(0); } g["reached"] = json!(false); }
            _ => {}
        }
        // Modo encuesta: cuando una meta personalizada / contador llega, se reinician todas las de su grupo.
        let group = match r { GoalRef::Custom(_) if truthy(&self.cfg["features"]["customGoalPoll"]) => Some("customGoals"), GoalRef::Counter(_) if truthy(&self.cfg["features"]["counterPoll"]) => Some("counters"), _ => None };
        if let Some(k) = group { if let Some(a) = self.cfg["features"][k].as_array_mut() { for x in a { x["value"] = json!(0); x["reached"] = json!(false); } } }
        store::save(); self.push_goals();
    }
    pub fn control_goal(&mut self, id: &str, op: &str, amount: &Value) -> anyhow::Result<()> {
        let pos = arr(&self.f()["customGoals"]).iter().position(|x| js(&x["id"]) == id).map(GoalRef::Custom)
            .or_else(|| arr(&self.f()["counters"]).iter().position(|x| js(&x["id"]) == id).map(GoalRef::Counter));
        let Some(r) = pos else { anyhow::bail!("Meta no encontrada: {id}") };
        let amount = n0(amount);
        match op {
            "set" => { let g = self.goal_mut(r); g["value"] = jn(amount.max(0.0)); g["reached"] = json!(false); }
            "reset" => { let g = self.goal_mut(r); g["value"] = json!(0); g["reached"] = json!(false); }
            "sub" => { let g = self.goal_mut(r); g["value"] = jn((n0(&g["value"]) - amount).max(0.0)); }
            _ => { self.goal_add(r, amount, None); return Ok(()); }
        }
        store::save(); self.push_goals(); Ok(())
    }
    pub fn push_goals(&self) { broadcast(json!({ "kind": "goals", "goals": self.goal_view(None), "followers": jn(self.followers), "followersLabel": self.f()["followersLabel"] })); }
    pub fn set_followers(&mut self, n: f64) { self.followers = n; self.push_goals(); }

    // ===================== temporizador de subathon =====================
    /// Suma tiempo (con multiplicador y bonificación) y avisa a los overlays de quién y por qué: «+5 s · Ana · 1× Rosa».
    pub fn timer_add_by(&mut self, sec: f64, user: &Value, reason: &str) {
        let t = self.f()["timer"].clone();
        let mut sec = if sec.is_nan() { 0.0 } else { sec };
        if sec == 0.0 || (!self.timer_running && self.timer_remaining <= 0.0) { return; }
        // El multiplicador y la bonificación solo agrandan lo que suma: con «×2» no se quita el doble.
        if sec > 0.0 { if truthy(&t["multOn"]) { sec *= nd(&t["multiplier"], 1.0).max(0.0); } sec *= self.bonus_mult(); }
        // Tope opcional (features.timer.max, en segundos; 0 = sin tope).
        let cap = n0(&t["max"]);
        let before = self.timer_remaining;
        self.timer_remaining = (self.timer_remaining + sec).max(0.0);
        if cap > 0.0 && self.timer_remaining > cap { self.timer_remaining = cap.max(before); }
        let added = self.timer_remaining - before;
        if added.abs() >= 0.05 {
            let u = if user.is_object() { json!({ "nick": user["nick"], "avatar": user["avatar"], "platform": user["platform"] }) } else { Value::Null };
            broadcast(json!({ "kind": "timeradd", "seconds": jn((added * 10.0).round() / 10.0), "user": u, "reason": reason }));
        }
        self.timer_llega(before);
        self.push_timer();
    }
    /// Si estaba en marcha y se acaba de quedar en 0, termina: avisa y lanza su regla.
    fn timer_llega(&mut self, antes: f64) {
        if !self.timer_running || antes <= 0.0 || self.timer_remaining > 0.0 { return; }
        self.timer_running = false;
        log("⏰ El temporizador llegó a 0");
        broadcast(json!({ "kind": "alert", "alert": { "title": "⏰ ¡Tiempo!", "text": "El temporizador terminó", "duration": 5, "style": "danger" } }));
        let r = self.f()["timer"]["expireRule"].clone();
        if truthy(&r) { self.run_rule(&r, None); }
    }
    pub fn timer_control(&mut self, op: &str, seconds: f64) -> Value {
        match op {
            "start" => self.timer_running = true,
            "pause" => self.timer_running = false,
            "toggle" => self.timer_running = !self.timer_running,
            "reset" => { self.timer_running = false; self.timer_remaining = n0(&self.f()["timer"]["start"]); }
            "add" => { let antes = self.timer_remaining; self.timer_remaining = (antes + seconds).max(0.0); self.timer_llega(antes); }
            "set" => self.timer_remaining = seconds.max(0.0),
            _ => {}
        }
        self.push_timer();
        json!({ "remaining": jn(self.timer_remaining), "running": self.timer_running })
    }
    /// Lista para el overlay «Valores del subathon»: qué suma o quita tiempo y cuánto («💜 Follow = +10 s», «1 Galaxia = −1 h»…).
    /// Sale de las reglas activas con la acción Temporizador (sumar; en negativo, resta) y de los valores generales del subathon.
    pub fn timer_values(&self) -> Value {
        let mut out: Vec<Value> = vec![];
        let t = self.f()["timer"].clone();
        let pf = |p: &Value| if truthy(p) && js(p) != "all" { p.clone() } else { Value::Null };
        for rule in arr(store::active_rules(&self.cfg)) {
            if !truthy(&rule["enabled"]) { continue; }
            let adds: Vec<&Value> = arr(&rule["actions"]).iter().filter(|a| js(&a["type"]) == "timer" && so(&a["op"], "add") == "add" && n0(&a["seconds"]) != 0.0).collect();
            if adds.is_empty() { continue; }
            let secs: f64 = adds.iter().map(|a| n0(&a["seconds"])).sum();
            if secs == 0.0 { continue; }
            let per = js(&adds[0]["per"]);
            let tr = &rule["trigger"];
            let (emoji, label, image) = match js(&tr["type"]).as_str() {
                "gift" if truthy(&tr["gift"]) => { let g = crate::gifts::find(&tr["gift"]); (String::from("🎁"), format!("1 {}", so(&g["name"], &js(&tr["gift"]))), so(&g["image"], "")) }
                "gift" if truthy(&tr["minCoins"]) => ("🎁".into(), format!("Regalo de {}+ monedas", js(&tr["minCoins"])), String::new()),
                "gift" => ("🎁".into(), if truthy(&rule["fallback"]) { "Otros regalos".into() } else { "Cualquier regalo".into() }, String::new()),
                "follow" => ("💜".into(), "Follow".into(), String::new()),
                "share" => ("🔁".into(), "Share".into(), String::new()),
                "subscribe" => ("⭐".into(), "Suscripción".into(), String::new()),
                "like" => ("❤".into(), format!("{} likes", so(&tr["likes"], "1")), String::new()),
                "chat" => ("💬".into(), so(&tr["command"], "Mensaje"), String::new()),
                "join" => ("👋".into(), "Entrar al live".into(), String::new()),
                "redeem" => ("🎟".into(), so(&tr["reward"], "Puntos del canal"), String::new()),
                "raid" => ("🚀".into(), "Raid".into(), String::new()),
                _ => ("⏳".into(), so(&rule["name"], "Regla"), String::new()),
            };
            let unit = match per.as_str() { "coin" => "por moneda", "viewer" => "por espectador", _ => "" };
            // Texto e imagen propios de la regla (Reglas → editar → «En los overlays»).
            let label = if truthy(&rule["overlayText"]) { js(&rule["overlayText"]) } else { label };
            let image = if truthy(&rule["triggerImage"]) { js(&rule["triggerImage"]) } else if truthy(&rule["triggerIcon"]) { format!("/icons/{}.svg", js(&rule["triggerIcon"])) } else if truthy(&rule["overlayImage"]) { js(&rule["overlayImage"]) } else if truthy(&rule["icon"]) { format!("/icons/{}.svg", js(&rule["icon"])) } else { image };
            let unit = if rule["overlayUnit"].is_string() { js(&rule["overlayUnit"]) } else { unit.to_string() };
            out.push(json!({ "emoji": emoji, "label": label, "image": image, "seconds": jn(secs), "unit": unit, "platform": pf(&tr["platform"]), "rule": rule["id"] }));
        }
        // Valores generales (Herramientas → Subathon)
        for (k, emoji, label) in [("perFollow", "💜", "Follow"), ("perShare", "🔁", "Share"), ("perSub", "⭐", "Suscripción"), ("perCoin", "💰", "1 moneda"), ("perLike", "❤", "1 like"), ("perChat", "💬", "Mensaje")] {
            let v = n0(&t[k]);
            if v != 0.0 { out.push(json!({ "emoji": emoji, "label": label, "image": "", "seconds": jn(v), "unit": "", "platform": null, "general": true })); }
        }
        json!({ "values": out, "multiplier": if truthy(&t["multOn"]) { jn(nd(&t["multiplier"], 1.0)) } else { json!(1) }, "bonus": jn(self.bonus_mult()) })
    }
    pub fn push_timer(&self) {
        crate::sesion::toca();
 broadcast(json!({ "kind": "timer", "remaining": jn(self.timer_remaining.ceil()), "running": self.timer_running })); }

    // ===================== relojes =====================
    pub fn tick1(&mut self) {
        if self.timer_running && self.timer_remaining > 0.0 {
            let antes = self.timer_remaining;
            self.timer_remaining = (antes - 1.0).max(0.0);
            self.timer_llega(antes);
            self.push_timer();
        }
        if self.drop.as_ref().map_or(false, |d| now() > d.until) { self.end_drop(); }
        if truthy(&self.mtch["active"]) && truthy(&self.mtch["endsAt"]) && now() as f64 > n0(&self.mtch["endsAt"]) { self.end_match(); }
        if truthy(&self.battle["active"]) && now() as f64 > n0(&self.battle["endsAt"]) { self.end_battle(); }
        // El ganador se queda 10 s; después los equipos vuelven a esperar (o empieza otra con lo que haya llegado mientras).
        if !truthy(&self.battle["active"]) && truthy(&self.battle["winner"]) && now() as f64 > n0(&self.battle["endedAt"]) + 10_000.0 && self.battle_auto() {
            if self.battle["next"].is_array() { self.new_battle(&Value::Null, true) } else { self.reset_battle() }
        }
        self.say_thanks();
        if truthy(&self.mtch["active"]) || truthy(&self.battle["active"]) { self.push_match(); self.push_battle(); }
        self.extras_tick(); self.juego_tick(); self.escena_tick();
        if std::mem::take(&mut self.rt.clanes) { broadcast(self.clanes_vista()); }
    }
    pub fn tick10(&mut self) {
        if std::mem::take(&mut self.rt.tops) { broadcast(self.tops_vista()); if crate::overlays::is_open("muro.html") { broadcast(self.escena_vista("muro")); } }
        self.animo_mira(); self.juego_auto();
        // Likeatón: los likes de la sesión bajan un porcentaje cada 10 s.
        let lk = self.f()["likeathon"].clone();
        if truthy(&lk["decay"]) {
            let p = clampf(nd(&lk["percent"], 10.0), 1.0, 90.0) / 100.0;
            self.top_likers.retain(|_, t| { let v = (n0(&t["likes"]) * (1.0 - p)).floor(); t["likes"] = jn(v); v > 0.0 });
            self.push_stats();
        }
        // Temporizadores periódicos.
        for it in arr(&self.f()["intervals"]).to_vec() {
            if !truthy(&it["enabled"]) || !truthy(&it["rule"]) || !(num(&it["minutes"]) > 0.0) { continue; }
            if it["onlyLive"] != json!(false) && !self.live { continue; }
            let id = js(&it["id"]);
            let last = *self.last_interval.entry(id.clone()).or_insert_with(now);
            if (now() - last) as f64 >= num(&it["minutes"]) * 60000.0 { self.last_interval.insert(id, now()); self.run_rule(&it["rule"], None); }
        }
        // Lluvia de puntos automática.
        let d = self.f()["drop"].clone();
        if truthy(&d["auto"]) && num(&d["interval"]) > 0.0 && self.live && self.drop.is_none() {
            if self.last_auto_drop == 0 { self.last_auto_drop = now(); }
            if (now() - self.last_auto_drop) as f64 >= num(&d["interval"]) * 60000.0 { self.last_auto_drop = now(); self.start_drop(&json!({})); }
        }
    }

    // ===================== puntos por chatear (una vez por minuto activo) =====================
    fn chat_points(&mut self, u: &Value) {
        let per = n0(&self.f()["pointsPerChatMinute"]);
        if per == 0.0 { return; }
        let m = now() / 60000; let id = js(&u["id"]);
        if self.chat_minute.get(&id) == Some(&m) { return; }
        self.chat_minute.insert(id, m);
        self.add_points(u, per, "chat", 0.0, 0.0, true);
    }

    // ===================== sonidos rápidos =====================
    fn sounds(&mut self, ev: &Value) {
        let s = self.f()["sounds"].clone();
        if !truthy(&s["enabled"]) { return; }
        for snd in arr(&s["list"]) {
            if !truthy(&snd["enabled"]) || arr(&snd["files"]).is_empty() { continue; }
            let rule = json!({ "id": format!("snd-{}", js(&snd["id"])), "trigger": if snd["trigger"].is_object() { snd["trigger"].clone() } else { json!({}) }, "perUnit": false });
            if self.matches(&rule, ev) > 0 { self.play_sound(snd); }
        }
    }
    pub fn play_sound(&self, snd: &Value) {
        if self.pausa { return; }
        let s = &self.f()["sounds"];
        let files = arr(&snd["files"]);
        broadcast(json!({ "kind": "sound", "file": files[rand_idx(files.len())], "volume": if snd["volume"].is_null() { json!(1) } else { snd["volume"].clone() },
            "queue": !truthy(&s["simultaneous"]), "maxQueue": s["maxQueue"], "screen": if truthy(&snd["screen"]) { snd["screen"].clone() } else { json!(1) } }));
    }
    pub fn hotkeys(&self) -> Vec<(String, String)> {
        let mut out = vec![];
        for snd in arr(&self.f()["sounds"]["list"]) { if truthy(&snd["hotkey"]) && !arr(&snd["files"]).is_empty() { out.push((js(&snd["hotkey"]), format!("snd:{}", js(&snd["id"])))); } }
        let t = &self.f()["timer"];
        if truthy(&t["keyToggle"]) { out.push((js(&t["keyToggle"]), "timer:toggle".into())); }
        if truthy(&t["keyPlus"]) { out.push((js(&t["keyPlus"]), "timer:plus".into())); }
        if truthy(&t["keyMinus"]) { out.push((js(&t["keyMinus"]), "timer:minus".into())); }
        for (f, que) in [("pausa", "pausa:toggle"), ("clip", "clip:ya")] { if truthy(&self.f()[f]["key"]) { out.push((js(&self.f()[f]["key"]), que.into())); } }
        let w = &self.f()["wins"];
        if truthy(&w["keyWin"]) { out.push((js(&w["keyWin"]), "wins:win".into())); }
        if truthy(&w["keyLose"]) { out.push((js(&w["keyLose"]), "wins:lose".into())); }
        // Los del chat flotante solo se reservan si se ha usado alguna vez.
        let c = &self.cfg["settings"]["flotante"];
        if c["usado"] == json!(true) { for (k, que) in [("keyVer", "ver"), ("keyFantasma", "fantasma")] { if truthy(&c[k]) { out.push((js(&c[k]), format!("flot:{que}"))); } } }
        out
    }
    pub fn hotkey(&mut self, id: &str) {
        let (kind, a) = id.split_once(':').unwrap_or((id, ""));
        if kind == "snd" { if let Some(snd) = arr(&self.f()["sounds"]["list"]).iter().find(|x| js(&x["id"]) == a).cloned() { self.play_sound(&snd); } }
        if kind == "wins" { self.wins_op(a, 1.0); }
        if kind == "pausa" { self.pausa_op(None); }
        if kind == "clip" { self.clip("Atajo de teclado", &json!({ "nick": "" })); }
        // Aparte: la ventana necesita leer los ajustes, que ahora están ocupados.
        if kind == "flot" { let a = a.to_string(); tokio::spawn(async move { crate::flotante::atajo(&a); }); }
        if kind == "timer" { let step = num(&self.f()["timer"]["step"]); self.timer_control(if a == "toggle" { "toggle" } else { "add" }, if a == "plus" { step } else { -step }); }
    }

    // ===================== texto a voz del chat =====================
    /// ¿Puede este usuario? who: all|followers|subscribers|moderators|level|top|list
    pub fn allowed(&self, u: &Value, who: &str, o: &Value) -> bool {
        let db = self.cfg["points"].get(js(&u["id"])).cloned().unwrap_or(json!({}));
        let pick = |k: &str| if u.get(k).map_or(false, |v| !v.is_null()) { truthy(&u[k]) } else { truthy(&db[k]) };
        match who {
            "followers" => pick("follower"), "subscribers" => pick("subscriber"), "moderators" => pick("moderator"),
            "level" => ({ let zero = json!({ "points": 0 }); self.lvl(if db.get("points").is_some() { &db } else { &zero }) }) as f64 >= if o["minLevel"].is_null() { 0.0 } else { num(&o["minLevel"]) },
            "top" => {
                let n = if o["topGifters"].is_null() { 3 } else { n0(&o["topGifters"]) as usize };
                let mut v: Vec<&Value> = self.top_gifters.values().collect();
                v.sort_by(|a, b| n0(&b["coins"]).partial_cmp(&n0(&a["coins"])).unwrap_or(std::cmp::Ordering::Equal));
                v.iter().take(n).any(|t| t["id"] == u["id"])
            }
            "list" => { let id = js(&u["id"]).to_lowercase(); arr(&o["list"]).iter().any(|x| js(x).to_lowercase().trim_start_matches('@') == id) }
            _ => true,
        }
    }
    /// ¿Se lee a este usuario según lo elegido para su plataforma? None = falta preguntar si sigue al canal (Kick y Twitch).
    pub fn tts_who(&self, u: &Value, t: &Value) -> Option<bool> {
        let p = so(&u["platform"], "tiktok"); let c = &t["platforms"][&p];
        if !c.is_object() { return Some(true); }
        if c["on"] == json!(false) { return Some(false); }
        if truthy(&u["owner"]) { return Some(true); }
        let mut ask = false;
        for w in arr(&c["who"]) {
            let ok = match js(w).as_str() {
                "all" => true,
                "followers" => if u["follower"].is_boolean() { truthy(&u["follower"]) } else if p == "tiktok" || self.allowed(u, "followers", t) { self.allowed(u, "followers", t) } else {
                    match crate::platforms::follower_known(&js(&u["id"])) { Some(f) => f, None => { ask = true; false } }
                },
                "fans" => n0(&u["fanLevel"]) >= nd(&c["fanLevel"], 1.0).max(1.0),
                "subscribers" => self.allowed(u, "subscribers", t) && (p != "twitch" || nd(&u["subTier"], 1.0) >= nd(&c["subTier"], 1.0)),
                "moderators" => self.allowed(u, "moderators", t),
                "gifters" => truthy(&u["gifter"]) || self.top_gifters.contains_key(&js(&u["id"])),
                k @ ("friend" | "vip" | "og" | "founder") => truthy(&u[k]),
                _ => false,
            };
            if ok { return Some(true); }
        }
        if ask { None } else { Some(false) }
    }
    fn chat_tts(&mut self, ev: &Value) {
        let t = self.f()["tts"].clone();
        if !truthy(&t["enabled"]) { return; }
        let dicho = js(&ev["comment"]); let mut text = dicho.trim().to_string();
        let u = ev["user"].clone(); let uid = js(&u["id"]).to_lowercase();
        if self.pausa { return self.tts_note(&u, &dicho, "todo está en pausa"); }
        let sp = arr(&t["special"]).iter().find(|x| truthy(&x["user"]) && js(&x["user"]).to_lowercase().trim_start_matches('@') == uid).cloned();
        if let Some(sp) = &sp { if sp["allowed"] == json!(false) { return self.tts_note(&u, &dicho, "lo silenciaste en «Personas concretas»"); } }
        match js(&t["mode"]).as_str() {
            "dot" => { if !text.starts_with('.') { return; } text = text[1..].to_string(); }
            "slash" => { if !text.starts_with('/') { return; } text = text[1..].to_string(); }
            "command" => { let c = js(&t["command"]).to_lowercase(); if !text.to_lowercase().starts_with(&format!("{c} ")) { return; } text = text.chars().skip(c.chars().count() + 1).collect(); }
            _ => if truthy(&t["filterCommands"]) && text.starts_with('!') && text.chars().nth(1).map_or(false, char::is_alphanumeric) { return self.tts_note(&u, &dicho, "es un comando"); },
        }
        if truthy(&t["filterMentions"]) {
            static A: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| regex::Regex::new(r"@\S+").unwrap());
            let sin = A.replace_all(&text, "").to_string();
            // Si solo menciona a alguien, se dice a quién en vez de callarse.
            text = if sin.trim().is_empty() { text.replace('@', "") } else { sin };
        }
        if truthy(&t["filterSpam"]) { text = squash_repeats(&text); text = squash_words(&text); }
        let text = match crate::habla::frase(&text, t["emojis"] != json!(false)) { Ok(x) => cut(&x, nd(&t["maxLength"], 150.0).max(10.0) as usize), Err(why) => return self.tts_note(&u, &dicho, why) };
        if sp.is_none() {
            // «who» es un filtro extra (nivel, top o lista); quién habla se elige por plataforma.
            if !self.allowed(&u, &js(&t["who"]), &t) { return self.tts_note(&u, &dicho, "no cumple la condición de «Límites y filtros»"); }
            match self.tts_who(&u, &t) {
                Some(true) => {}
                Some(false) => return self.tts_note(&u, &dicho, "no está en «A quién se lee»"),
                None => {
                    let mut ev = ev.clone();
                    tokio::spawn(async move { let f = crate::platforms::follower_ask(&ev["user"]).await; ev["user"]["follower"] = json!(f); ST.lock().chat_tts(&ev); });
                    return;
                }
            }
        }
        let cd = n0(&t["userCooldown"]) * 1000.0; let id = js(&u["id"]);
        if cd > 0.0 && ((now() - self.tts_cd.get(&id).copied().unwrap_or(0)) as f64) < cd { return self.tts_note(&u, &dicho, "escribió antes de su espera"); }
        if crate::system::tts_queue_length() as f64 >= nd(&t["cola"], 40.0) { return self.tts_note(&u, &dicho, "había demasiados mensajes esperando"); }
        if num(&t["cost"]) > 0.0 && !self.charge(&u, num(&t["cost"]), "texto a voz") { return self.tts_note(&u, &dicho, "no le alcanzan los puntos"); }
        self.tts_cd.insert(id.clone(), now());
        let line = so(&t["template"], "{nick} dice: {comment}").replace("{nick}", &self.nombre_voz(&sd(&u["nick"], ""), &id)).replace("{user}", &id).replace("{comment}", &text);
        let voice = match &sp { Some(s) if truthy(&s["voice"]) => Some(js(&s["voice"])), _ => if truthy(&t["randomVoice"]) && !self.voices.is_empty() { Some(self.voices[rand_idx(self.voices.len())].clone()) } else { Some(js(&t["voice"])) } };
        let rate = sp.as_ref().and_then(|s| if s["rate"].is_null() { None } else { Some(num(&s["rate"])) });
        self.di(&line, voice, rate, false, true, &uid);
        self.tts_note(&u, &text, "");
    }
    /// Apunta lo que se leyó o, si no se leyó, por qué: se ve en «Lo último que se leyó».
    fn tts_note(&mut self, u: &Value, text: &str, why: &str) {
        let mut entry = json!({ "t": now(), "user": u["nick"], "text": cut(text, 200) });
        if !why.is_empty() { entry["no"] = json!(why); }
        self.tts_log.push(entry.clone()); if self.tts_log.len() > 100 { self.tts_log.remove(0); }
        broadcast(json!({ "kind": "ttslog", "entry": entry }));
    }
    // ===================== la voz agradece los regalos =====================
    /// Apunta el regalo. Si la misma persona manda más del mismo antes de que le toque, se agradecen juntos.
    fn thank(&mut self, ev: &Value) {
        let t = &self.f()["tts"]; let (g, u) = (&ev["gift"], &ev["user"]); let c = &t["thanks"];
        let coins = n0(&g["coins"]) * n0(&g["count"]); let uid = js(&u["id"]);
        if !truthy(&c["on"]) || coins < n0(&c["minCoins"]) || t["platforms"][so(&u["platform"], "tiktok")]["on"] == json!(false) { return; }
        if arr(&t["special"]).iter().any(|x| x["allowed"] == json!(false) && js(&x["user"]).to_lowercase().trim_start_matches('@') == uid.to_lowercase()) { return; }
        let id = js(&g["id"]);
        if let Some(x) = self.thanks.iter_mut().find(|x| x["uid"] == json!(uid) && x["id"] == json!(id)) {
            x["count"] = jn(n0(&x["count"]) + n0(&g["count"])); x["coins"] = jn(n0(&x["coins"]) + coins); return;
        }
        let name = crate::gifts::by_id(&id).map_or_else(|| js(&g["name"]), |x| js(&x["name"]));
        // Los bits y los Kicks traen la cantidad en las monedas.
        let count = if truthy(&g["currency"]) { coins } else { n0(&g["count"]) };
        self.thanks.push(json!({ "uid": uid, "nick": u["nick"], "id": id, "gift": name, "count": jn(count), "coins": jn(coins) }));
        // Con muchos regalos a la vez se quedan los más grandes.
        if self.thanks.len() > 20 { if let Some(i) = (0..self.thanks.len()).min_by(|a, b| n0(&self.thanks[*a]["coins"]).total_cmp(&n0(&self.thanks[*b]["coins"]))) { self.thanks.remove(i); } }
    }
    fn say_thanks(&mut self) {
        if self.thanks.is_empty() || self.pausa || crate::system::tts_first_waiting() { return; }
        let g = self.thanks.remove(0); let c = self.f()["tts"]["thanks"].clone();
        if !truthy(&c["on"]) { self.thanks.clear(); return; }
        let text = js(&c["text"]); let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() { return; }
        let text = thanks_text(lines[rand_idx(lines.len())], &g, &self.nombre_voz(&js(&g["nick"]), &js(&g["uid"])));
        // Las gracias pasan delante de los comentarios: si no, con el chat lleno llegaban tarde o nunca.
        self.di(&text, None, None, true, false, "");
        self.tts_note(&g, &text, "");
    }
    /// Cómo dice la voz el nombre de alguien: como se haya corregido, o la versión que se puede leer de su apodo.
    pub fn nombre_voz(&self, nick: &str, id: &str) -> String {
        arr(&self.f()["tts"]["pronuncia"]).iter().find(|p| truthy(&p["como"]) && (crate::publico::same_id(&p["de"], id) || (truthy(&p["de"]) && js(&p["de"]).eq_ignore_ascii_case(nick))))
            .map(|p| js(&p["como"])).unwrap_or_else(|| crate::habla::nombre(nick, id))
    }
    pub fn say(&self, text: &str, voice: Option<String>, rate: Option<f64>) { self.di(text, voice, rate, false, false, "") }
    fn di(&self, text: &str, voice: Option<String>, rate: Option<f64>, antes: bool, fluida: bool, de: &str) {
        if self.pausa { return; }
        let t = &self.f()["tts"];
        crate::agents::speak_out(&crate::habla::pronuncia(text, arr(&t["pronuncia"])), crate::system::Voice {
            voice: voice.unwrap_or_else(|| sd(&t["voice"], "")), rate: rate.unwrap_or_else(|| num(&t["rate"])),
            volume: if t["volume"].is_null() { 100.0 } else { num(&t["volume"]) }, pitch: so(&t["pitch"], "medium"), antes, fluida, de: de.trim_start_matches('@').to_string(),
        }, &so(&self.cfg["settings"]["agent"]["tts"], "local"));
    }

    // ===================== comandos de chat y bot =====================
    pub fn bot(&mut self, key: &str, vars: Value, user: &Value) {
        let cb = self.f()["chatbot"].clone();
        let tpl = cb["templates"][key].clone();
        if !truthy(&tpl) || arr(&cb["off"]).iter().any(|x| js(x) == key) { return; }
        let c = &self.f()["commands"];
        let mut all = json!({ "currency": self.f()["currency"], "score": c["score"], "send": c["send"], "spin": c["spin"], "list": c["list"], "drop": c["drop"], "shop": c["shop"], "buy": c["buy"], "clanCmd": c["clan"],
            "user": so(&user["id"], ""), "nick": so(&user["nick"], "") });
        if let (Some(m), Some(v)) = (all.as_object_mut(), vars.as_object()) { for (k, x) in v { m.insert(k.clone(), x.clone()); } }
        let text = crate::engine::fill_with(all.as_object().unwrap(), &js(&tpl), false);
        // Siempre en el overlay de información; al chat solo si el bot está activo y hay sesión.
        broadcast(json!({ "kind": "info", "key": key, "text": text, "user": user }));
        let mut entry = json!({ "t": now(), "text": text, "sent": false });
        if truthy(&cb["enabled"]) {
            let n = now(); self.bot_sent.retain(|x| n - x < 60000);
            if (self.bot_sent.len() as f64) < nd(&cb["maxPerMinute"], 5.0) {
                self.bot_sent.push(n); entry["sent"] = json!(true);
                let t2 = text.clone(); let twitch = js(&user["platform"]) == "twitch";
                tokio::spawn(async move {
                    let r = if twitch { crate::twitch::send_chat(&t2) } else { crate::tiktok::send_chat(&t2).await };
                    if let Err(e) = r { log(format!("💬 Bot: {e}")); }
                });
            } else { entry["error"] = json!("límite por minuto"); }
        }
        self.bot_log.push(entry.clone()); if self.bot_log.len() > 100 { self.bot_log.remove(0); }
        broadcast(json!({ "kind": "botlog", "entry": entry }));
    }
    fn custom_commands(&self, u: &Value) -> (Vec<String>, Vec<String>, Vec<String>) {
        let (mut g, mut s, mut p) = (vec![], vec![], vec![]);
        let uid = js(&u["id"]).to_lowercase();
        for r in arr(store::active_rules(&self.cfg)) {
            if !truthy(&r["enabled"]) || js(&r["trigger"]["type"]) != "chat" || !truthy(&r["trigger"]["command"]) { continue; }
            let cmd = js(&r["trigger"]["command"]);
            match so(&r["who"]["mode"], "all").as_str() {
                "all" => g.push(cmd), "subscribers" => s.push(cmd),
                "list" => if arr(&r["who"]["list"]).iter().any(|x| js(x).to_lowercase().trim_start_matches('@') == uid) { p.push(cmd) },
                _ => {}
            }
        }
        (g, s, p)
    }
    fn commands(&mut self, ev: &Value) {
        let c = self.f()["commands"].clone();
        let comment = js(&ev["comment"]);
        let mut parts = comment.split_whitespace();
        let cmd = parts.next().unwrap_or("").to_string(); let args: Vec<String> = parts.map(String::from).collect();
        let k = cmd.to_lowercase(); let u = ev["user"].clone();
        let is = |name: &str, on: &str| truthy(&c[on]) && truthy(&c[name]) && k == js(&c[name]).to_lowercase();
        if is("help", "helpOn") { return self.bot("help", json!({}), &u); }
        if is("list", "listOn") {
            let (g, s, p) = self.custom_commands(&u);
            let all: Vec<String> = g.into_iter().chain(s.into_iter().map(|x| x + " (sub)")).chain(p.into_iter().map(|x| x + " (tuyo)")).collect();
            return self.bot("list", json!({ "commands": if all.is_empty() { "ninguno".into() } else { all.join(" · ") } }), &u);
        }
        if is("score", "scoreOn") || k == "!score" {
            let x = self.user_get(&js(&u["id"]));
            let (points, level, rank) = if x.is_null() { (0.0, 1, 0) } else { (n0(&x["points"]), n0(&x["level"]) as i64, n0(&x["rank"]) as i64) };
            broadcast(json!({ "kind": "userinfo", "user": u, "points": jn(points), "level": level, "rank": rank, "currency": self.f()["currency"] }));
            return self.bot(if rank > 0 && rank <= 100 { "scoreTop" } else { "score" }, json!({ "points": group_es(points), "level": level, "rank": rank }), &u);
        }
        if is("send", "sendOn") {
            let amount = args.iter().find(|a| !a.is_empty() && a.chars().all(|c| c.is_ascii_digit())).map(|a| a.parse::<f64>().unwrap_or(0.0)).unwrap_or(f64::NAN);
            let target = args.iter().find(|a| !(a.chars().all(|c| c.is_ascii_digit()) && !a.is_empty())).cloned().unwrap_or_default();
            let r = self.transfer(&u, &target, amount);
            if truthy(&r["ok"]) { return self.bot("sendOk", json!({ "amount": r["amount"], "target": r["to"] }), &u); }
            let cur = js(&self.f()["currency"]);
            let why = match js(&r["why"]).as_str() { "cantidad" => "cantidad no válida".to_string(), "destino" => "ese usuario no existe".into(), "mismo" => "no puedes enviarte a ti mismo".into(), _ => format!("no tienes suficientes {cur}") };
            return self.bot("sendFail", json!({ "reason": why }), &u);
        }
        if is("spin", "spinOn") { return self.spin(&u, args.first().cloned().unwrap_or_default()); }
        if is("drop", "dropOn") { return self.take_drop(&u); }
        let resto = comment.trim_start().get(cmd.len()..).unwrap_or("").trim().to_string();
        if is("clan", "clanOn") { return self.clan_chat(&u, &resto); }
        if is("shop", "shopOn") { return self.tienda_chat(&u); }
        if is("buy", "buyOn") { return self.tienda_compra(ev, &resto); }
        if is("streak", "streakOn") {
            let a = &self.cfg["points"][js(&u["id"])]["asis"];
            let v = json!({ "days": jn(n0(&a["r"]).max(1.0)), "visits": jn(n0(&a["n"]).max(1.0)), "best": jn(n0(&a["m"]).max(1.0)) });
            self.bot("streak", v, &u);
        }
    }

    // ===================== ruleta de puntos (!girar) =====================
    fn spin(&mut self, u: &Value, bet_arg: String) {
        let w = self.f()["wheelGame"].clone();
        if !truthy(&w["enabled"]) { return; }
        let cd = n0(&w["cooldown"]) * 60000.0; let id = js(&u["id"]);
        let last = self.spin_cd.get(&id).copied().unwrap_or(0);
        if cd > 0.0 && ((now() - last) as f64) < cd { return self.bot("spinWait", json!({ "minutes": jn(((cd - (now() - last) as f64) / 60000.0).ceil()) }), u); }
        let mut cost = n0(&w["cost"]).max(0.0);
        if truthy(&w["bet"]) && !bet_arg.is_empty() && bet_arg.chars().all(|c| c.is_ascii_digit()) { cost = bet_arg.parse::<f64>().unwrap_or(0.0).min(nd(&w["maxBet"], 1000.0)); }
        if !self.charge(u, cost, "giro de ruleta") { return self.bot("spinNoPoints", json!({ "cost": jn(cost) }), u); }
        self.spin_cd.insert(id, now());
        let (segments, index, win, rule): (Vec<Value>, usize, f64, Value);
        let fields = arr(&w["fields"]).to_vec();
        if truthy(&w["custom"]) && !fields.is_empty() {
            segments = fields.iter().enumerate().map(|(i, x)| json!({ "label": if truthy(&x["label"]) { js(&x["label"]) } else { format!("{}{}", if num(&x["points"]) > 0.0 { "+" } else { "" }, js(&x["points"])) }, "color": so(&x["color"], COLORS[i % COLORS.len()]) })).collect();
            index = rand_idx(fields.len()); win = n0(&fields[index]["points"]); rule = fields[index]["rule"].clone();
        } else {
            // Ruleta automática: multiplicadores sobre la apuesta (o premios fijos si no hay apuesta).
            let max = nd(&w["maxWin"], 100.0).max(1.0); let bet = truthy(&w["bet"]);
            let mults: Vec<Option<f64>> = if bet { vec![Some(0.0), Some(0.0), Some(0.5), Some(1.0), Some(1.5), Some(2.0), Some(3.0), None] } else { vec![Some(0.0), Some(0.1), Some(0.25), Some(0.5), Some(0.75), Some(1.0), Some(0.0), None] };
            index = rand_idx(mults.len());
            match mults[index] { None => { win = n0(&w["jackpot"]); rule = w["jackpotRule"].clone(); }, Some(m) => { win = crate::users::js_round(if bet { cost * m } else { max * m }); rule = Value::Null; } }
            segments = mults.iter().enumerate().map(|(i, x)| json!({ "label": match x { None => "💎 PREMIO".to_string(), Some(m) => if bet { format!("×{}", fmt_num(*m)) } else { fmt_num(crate::users::js_round(max * m)) } }, "color": COLORS[i % COLORS.len()] })).collect();
        }
        broadcast(json!({ "kind": "wheel", "wheel": { "name": format!("🎰 Ruleta de {}", js(&self.f()["currency"])), "segments": segments }, "index": index, "seconds": 5, "user": u["nick"], "screen": 1 }));
        let u = u.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(5300)).await;
            let mut st = ST.lock();
            if win != 0.0 { st.add_points(&u, win, "ruleta", 0.0, 0.0, false); }
            st.bot("spinWin", json!({ "amount": jn(win) }), &u);
            if truthy(&rule) { st.run_rule(&rule, Some(json!({ "type": "chat", "user": u, "comment": "" }))); }
        });
    }

    // ===================== lluvia de puntos (!coger) =====================
    pub fn start_drop(&mut self, opts: &Value) -> Value {
        let d = spread(&self.f()["drop"], opts.clone());
        self.drop = Some(Drop { left: nd(&d["count"], 10.0).max(1.0) as i64, value: nd(&d["value"], 10.0).max(1.0), until: now() + (nd(&d["timeout"], 60.0) * 1000.0) as i64, one_per_user: d["onePerUser"] != json!(false), takers: HashSet::new() });
        let dr = self.drop.as_ref().unwrap();
        log(format!("🪂 Lluvia de {}: {} × {}", js(&self.f()["currency"]), dr.left, fmt_num(dr.value)));
        self.push_drop();
        self.drop_state()
    }
    fn take_drop(&mut self, u: &Value) {
        let id = js(&u["id"]);
        let Some(d) = self.drop.as_mut() else { return };
        if d.left <= 0 || (d.one_per_user && d.takers.contains(&id)) { return; }
        d.takers.insert(id); d.left -= 1;
        let (value, left) = (d.value, d.left);
        self.add_points(u, value, "lluvia", 0.0, 0.0, false);
        broadcast(json!({ "kind": "dropTake", "user": u, "value": jn(value), "left": left }));
        self.bot("dropGot", json!({ "amount": jn(value) }), u);
        if left <= 0 { self.end_drop(); } else { self.push_drop(); }
    }
    pub fn end_drop(&mut self) { self.drop = None; self.push_drop(); }
    pub fn drop_state(&self) -> Value {
        match &self.drop { Some(d) => json!({ "active": true, "left": d.left, "value": jn(d.value), "until": d.until, "command": self.f()["commands"]["drop"] }), None => json!({ "active": false }) }
    }
    fn push_drop(&self) { broadcast(spread(&json!({ "kind": "drop" }), self.drop_state())); }

    // ===================== subasta (los regalos son pujas) =====================
    pub fn start_match(&mut self, title: &Value, seconds: f64) {
        let title = if truthy(title) { title.clone() } else { self.f()["match"]["title"].clone() };
        self.mtch = json!({ "active": true, "title": title, "endsAt": if seconds > 0.0 { now() + (seconds * 1000.0) as i64 } else { 0 }, "bids": {}, "winner": null });
        log(format!("🔨 Subasta iniciada: {}", js(&self.mtch["title"])));
        self.push_match();
    }
    pub fn end_match(&mut self) {
        if !truthy(&self.mtch["active"]) { return; }
        self.mtch["active"] = json!(false);
        let top = self.match_top();
        let winner = top.first().cloned().unwrap_or(Value::Null);
        self.mtch["winner"] = winner.clone();
        if !winner.is_null() { broadcast(json!({ "kind": "alert", "alert": { "title": format!("🏆 {}", js(&winner["nick"])), "text": format!("gana la subasta con {} monedas", js(&winner["coins"])), "image": winner["avatar"], "duration": 6, "style": "gift" } })); }
        log(format!("🔨 Subasta terminada{}", if winner.is_null() { String::new() } else { format!(": gana {}", js(&winner["nick"])) }));
        self.push_match();
    }
    pub fn reset_match(&mut self) { self.mtch = json!({ "active": false, "title": self.f()["match"]["title"], "endsAt": 0, "bids": {}, "winner": null }); self.push_match(); }
    fn match_top(&self) -> Vec<Value> {
        let mut v: Vec<Value> = self.mtch["bids"].as_object().map(|m| m.values().cloned().collect()).unwrap_or_default();
        v.sort_by(|a, b| n0(&b["coins"]).partial_cmp(&n0(&a["coins"])).unwrap_or(std::cmp::Ordering::Equal)); v.truncate(10); v
    }
    pub fn push_match(&self) {
        crate::sesion::toca();
        let ends = n0(&self.mtch["endsAt"]);
        broadcast(json!({ "kind": "match", "active": self.mtch["active"], "title": self.mtch["title"], "remaining": if ends > 0.0 { jn(((ends - now() as f64) / 1000.0).ceil().max(0.0)) } else { Value::Null }, "top": self.match_top(), "winner": self.mtch["winner"] }));
    }

    // ===================== batalla de regalos por equipos =====================
    pub fn start_battle(&mut self, seconds: &Value) { self.battle["next"] = Value::Null; self.new_battle(seconds, false); }
    /// ¿Empieza sola con el primer regalo de un equipo? Solo con un overlay de batalla abierto.
    fn battle_auto(&self) -> bool {
        truthy(&self.f()["battle"]["auto"]) && (crate::overlays::is_open("battle.html")
            || (crate::overlays::is_open("pk.html") && js(&crate::overlays::design(&self.cfg, "pk.html")["q"]).split('&').any(|p| p == "mode=teams")))
    }
    fn new_battle(&mut self, seconds: &Value, auto: bool) {
        let b = self.f()["battle"].clone();
        let secs = if truthy(seconds) && num(seconds) != 0.0 { num(seconds) } else { nd(&b["duration"], 180.0) };
        self.battle = json!({ "active": true, "endsAt": now() + (secs * 1000.0) as i64, "scores": if self.battle["next"].is_array() { self.battle["next"].clone() } else { json!(arr(&b["teams"]).iter().map(|_| 0).collect::<Vec<_>>()) }, "winner": null, "auto": auto });
        log("⚔ Batalla de regalos iniciada");
        self.push_battle();
    }
    /// `done` = false: racha en marcha. Las rachas suman mientras se mandan y al terminar solo falta la diferencia.
    pub fn battle_gift(&mut self, ev: &Value, done: bool) {
        let hit: Vec<usize> = arr(&self.f()["battle"]["teams"]).iter().enumerate().filter(|(_, t)| truthy(&t["gift"]) && self.gift_matches(&t["gift"], &t["giftCoins"], &ev["gift"])).map(|(i, _)| i).collect();
        let active = truthy(&self.battle["active"]);
        if hit.is_empty() || !(active || self.battle_auto()) { return; }
        let key = format!("{}|{}", js(&ev["user"]["id"]), js(&ev["gift"]["id"])); let count = n0(&ev["gift"]["count"]);
        let before = self.battle_combo.get(&key).copied().filter(|n| *n <= count).unwrap_or(0.0);
        if done { self.battle_combo.remove(&key); } else { if self.battle_combo.len() > 2000 { self.battle_combo.clear(); } self.battle_combo.insert(key, count); }
        let add = n0(&ev["gift"]["coins"]) * (count - before);
        // Mientras se ve el ganador, los puntos se guardan para la siguiente.
        let wait = !active && truthy(&self.battle["winner"]);
        if !active && !wait { self.new_battle(&Value::Null, true); }
        let scores = ensure_arr(&mut self.battle, if wait { "next" } else { "scores" });
        for i in hit { while scores.len() <= i { scores.push(json!(0)); } scores[i] = jn(n0(&scores[i]) + add); }
        self.push_battle();
    }
    pub fn end_battle(&mut self) {
        if !truthy(&self.battle["active"]) { return; }
        self.battle["active"] = json!(false); self.battle["endedAt"] = json!(now());
        let teams = arr(&self.f()["battle"]["teams"]).to_vec();
        let scores: Vec<f64> = arr(&self.battle["scores"]).iter().map(n0).collect();
        let max = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let wi = scores.iter().position(|s| *s == max).unwrap_or(0);
        let tie = scores.iter().filter(|s| **s == max).count() > 1;
        let wname = teams.get(wi).map(|t| t["name"].clone()).unwrap_or(Value::Null);
        self.battle["winner"] = if tie { json!("empate") } else { wname.clone() };
        // Si empezó sola, el ganador ya sale en su overlay.
        if !truthy(&self.battle["auto"]) { broadcast(json!({ "kind": "alert", "alert": { "title": if tie { "🤝 ¡Empate!".to_string() } else { format!("⚔ {}", sd(&wname, "undefined")) }, "text": if tie { "la batalla terminó empatada".to_string() } else { format!("gana la batalla con {} monedas", fmt_num(max)) }, "duration": 6, "style": "gift" } })); }
        if !tie { if let Some(r) = teams.get(wi).map(|t| t["rule"].clone()).filter(truthy) { self.run_rule(&r, None); } }
        self.push_battle();
    }
    pub fn reset_battle(&mut self) { self.battle = json!({ "active": false, "endsAt": 0, "scores": [], "winner": null }); self.push_battle(); }
    pub fn push_battle(&self) { crate::sesion::toca(); broadcast(self.battle_view()); }
    pub fn battle_view(&self) -> Value {
        let b = &self.f()["battle"];
        let teams: Vec<Value> = arr(&self.f()["battle"]["teams"]).iter().enumerate().map(|(i, t)| json!({ "name": t["name"], "color": t["color"], "gift": t["gift"], "image": crate::gifts::image(&t["gift"], &t["giftCoins"]), "score": jn(n0(&self.battle["scores"][i])) })).collect();
        let active = truthy(&self.battle["active"]);
        json!({ "kind": "battle", "auto": truthy(&b["auto"]), "seconds": jn(nd(&b["duration"], 180.0)), "active": active, "remaining": if active { jn(((n0(&self.battle["endsAt"]) - now() as f64) / 1000.0).ceil().max(0.0)) } else { Value::Null }, "teams": teams, "winner": self.battle["winner"] })
    }

    /// Estado completo para el panel.
    pub fn features_state(&self) -> Value {
        let mut m = self.mtch.clone();
        m["top"] = json!(self.match_top());
        if let Some(o) = m.as_object_mut() { o.remove("bids"); }
        let tail = |v: &Vec<Value>| v[v.len().saturating_sub(50)..].to_vec();
        json!({
            "timer": { "remaining": jn(self.timer_remaining.ceil()), "running": self.timer_running },
            "drop": self.drop_state(), "match": m, "battle": self.battle_view(),
            "lastx": self.lastx, "best": self.best, "goals": self.goal_view(None), "followers": jn(self.followers),
            "botLog": tail(&self.bot_log), "ttsLog": tail(&self.tts_log), "challenge": if self.cfg["challenge"].is_null() { Value::Null } else { self.cfg["challenge"].clone() },
            "lastHalving": if truthy(&self.cfg["lastHalving"]) { self.cfg["lastHalving"].clone() } else { Value::Null }
        })
    }
}

/// Rellena la frase de agradecimiento: {nick}, {gift}, {count}, {coins} y {regalo} («Rosa», «5 Rosas»).
fn thanks_text(line: &str, g: &Value, nick: &str) -> String {
    let (gift, n) = (js(&g["gift"]), n0(&g["count"]));
    let plural = n > 1.0 && !gift.contains(' ') && gift.ends_with(['a', 'e', 'i', 'o', 'u']);
    let what = if n > 1.0 { format!("{} {gift}{}", js(&g["count"]), if plural { "s" } else { "" }) } else { gift.clone() };
    line.replace("{regalo}", &what).replace("{gift}", &gift).replace("{count}", &js(&g["count"])).replace("{coins}", &js(&g["coins"])).replace("{nick}", nick)
}

#[derive(Clone, Copy)]
enum GoalRef { Stat(usize), Custom(usize), Counter(usize) }

/// (.)\1{3,} → $1$1$1 (por caracteres).
fn squash_repeats(s: &str) -> String {
    let mut out = String::new(); let mut last: Option<char> = None; let mut n = 0;
    for c in s.chars() { if Some(c) == last { n += 1; } else { last = Some(c); n = 1; } if n <= 3 { out.push(c); } }
    out
}
/// (\b\S+\b)(\s+\1\b){2,} → $1 (la misma palabra repetida 3+ veces seguidas).
fn squash_words(s: &str) -> String {
    let words: Vec<&str> = s.split(' ').collect();
    let mut out: Vec<&str> = vec![]; let mut i = 0;
    while i < words.len() {
        let w = words[i]; let mut j = i + 1;
        while j < words.len() && !w.is_empty() && words[j].eq_ignore_ascii_case(w) { j += 1; }
        if j - i >= 3 { out.push(w); i = j; } else { out.push(w); i += 1; }
    }
    out.join(" ")
}
/// toLocaleString('es'): miles con punto (a partir de 10.000, como hace es-ES).
fn group_es(x: f64) -> String {
    let neg = x < 0.0; let i = x.abs().trunc() as u64;
    let s = i.to_string();
    let g = if s.len() <= 4 { s } else { let mut out = String::new(); for (k, ch) in s.chars().enumerate() { if k > 0 && (s.len() - k) % 3 == 0 { out.push('.'); } out.push(ch); } out };
    format!("{}{}", if neg { "-" } else { "" }, g)
}

#[cfg(test)]
mod pruebas_gracias {
    use super::*;
    #[test]
    fn frase_de_agradecimiento() {
        let mut s = crate::state::nuevo(crate::store::defaults());
        let t = |s: &State, l: &str, nick: &str, gift: &str, n: i32| { let g = json!({ "uid": "ana.tiktok", "nick": nick, "gift": gift, "count": n, "coins": n }); thanks_text(l, &g, &s.nombre_voz(nick, "ana.tiktok")) };
        assert_eq!(t(&s, "¡Gracias {nick} por {regalo}!", "Ana 💜", "Rosa", 5), "¡Gracias Ana por 5 Rosas!");
        assert_eq!(t(&s, "¡Gracias {nick} por {regalo}!", "Ana", "Rosa", 1), "¡Gracias Ana por Rosa!");
        assert_eq!(t(&s, "{nick}: {regalo}, {coins}", "✨💜", "GG", 3), "ana tiktok: 3 GG, 3");
        s.cfg["features"]["tts"]["pronuncia"] = json!([{ "de": "", "como": "nadie" }, { "de": "@Ana.TikTok", "como": "Anita" }]);
        assert_eq!(t(&s, "Hola {nick}", "Xx_4n4_xX", "GG", 1), "Hola Anita"); assert_eq!(s.nombre_voz("Leo", "leo"), "Leo");
    }
}
