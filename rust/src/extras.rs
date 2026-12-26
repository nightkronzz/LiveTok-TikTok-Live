//! Funciones nuevas para los overlays: victorias/derrotas, encuesta por chat, sprint de likes (Tap frenzy),
//! bonificación ×N, captcha de castigo, ruletas con rareza, batalla PK de TikTok y últimos seguidores.
//! Lo temporal vive en `State.extra`; lo que se guarda (victorias, ruletas, ajustes) en `cfg.features`.
use crate::state::{broadcast, log, State};
use crate::store;
use crate::util::*;
use serde_json::{json, Value};

fn now() -> i64 { now_ms() }
/// Probabilidad de cada rareza en las ruletas de rareza (como un cofre de botín).
pub fn rarity_weight(r: &str) -> f64 { match r { "common" => 60.0, "rare" => 25.0, "epic" => 10.0, "legendary" => 5.0, _ => 0.0 } }

impl State {
    /// Lo que ven los overlays y el panel (sin datos internos como quién votó).
    pub fn extras_view(&self) -> Value {
        let e = &self.extra; let f = &self.cfg["features"];
        let mut poll = e["poll"].clone(); if let Some(m) = poll.as_object_mut() { m.remove("voters"); }
        let mut fr = e["frenzy"].clone();
        if let Some(m) = fr.as_object_mut() {
            let mut top: Vec<Value> = m.get("users").and_then(|u| u.as_object()).map(|o| o.values().cloned().collect()).unwrap_or_default();
            top.sort_by(|a, b| n0(&b["likes"]).partial_cmp(&n0(&a["likes"])).unwrap_or(std::cmp::Ordering::Equal));
            m.remove("users"); m.insert("top".into(), json!(top.into_iter().take(3).collect::<Vec<_>>()));
        }
        json!({
            "wins": f["wins"], "poll": poll, "frenzy": fr, "bonus": e["bonus"], "captcha": e["captcha"],
            "followers": if e["followers"].is_array() { e["followers"].clone() } else { json!([]) },
            "pk": e["pk"], "startedAt": e["startedAt"], "now": now(), "ranks": f["ranks"],
        })
    }
    pub fn push_extras(&self) { broadcast(json!({ "kind": "extras", "extras": self.extras_view() })); }

    pub fn extras_reset(&mut self) {
        let keep_pk = self.extra["pk"].clone();
        self.extra = json!({ "followers": [], "startedAt": now(), "pk": keep_pk });
        self.push_extras();
    }

    /// Multiplicador activo de la bonificación (×2, ×3…). 1 si no hay ninguna.
    pub fn bonus_mult(&self) -> f64 {
        let b = &self.extra["bonus"];
        if truthy(&b["active"]) && (now() as f64) < n0(&b["endsAt"]) { nd(&b["mult"], 1.0).max(1.0) } else { 1.0 }
    }

    /// Se llama con cada evento antes que nada. Devuelve true si el evento ya está atendido (PK).
    pub fn extras_event(&mut self, ev: &Value) -> bool {
        match js(&ev["type"]).as_str() {
            "pk" => { self.pk_update(&ev["pk"]); return true; }
            "follow" => {
                let u = &ev["user"];
                let list = ensure_arr(&mut self.extra, "followers");
                list.retain(|x| x["id"] != u["id"]);
                list.insert(0, json!({ "id": u["id"], "nick": u["nick"], "avatar": u["avatar"], "t": now() }));
                list.truncate(20);
                self.push_extras();
            }
            "chat" => self.poll_vote(ev),
            "like" => self.frenzy_like(ev),
            _ => {}
        }
        false
    }

    pub fn extras_tick(&mut self) {
        let t = now() as f64;
        let mut changed = false;
        if truthy(&self.extra["poll"]["active"]) && t >= n0(&self.extra["poll"]["endsAt"]) { self.poll_close(); }
        if truthy(&self.extra["frenzy"]["active"]) {
            if t >= n0(&self.extra["frenzy"]["endsAt"]) { self.frenzy_end(false); } else { changed = true; }
        }
        if truthy(&self.extra["bonus"]["active"]) && t >= n0(&self.extra["bonus"]["endsAt"]) {
            self.extra["bonus"]["active"] = json!(false); log("✖ Bonificación terminada"); changed = true;
        }
        // Muestras de likes por segundo para el arranque automático del sprint.
        let fcfg = self.cfg["features"]["frenzy"].clone();
        if truthy(&fcfg["auto"]) && !truthy(&self.extra["frenzy"]["active"]) {
            let recent = n0(&self.extra["likeWindow"]);
            if recent >= nd(&fcfg["spike"], 300.0) && now() - (n0(&self.extra["frenzyLast"]) as i64) > 120_000 {
                self.frenzy_start(nd(&fcfg["target"], 5000.0), nd(&fcfg["seconds"], 30.0), &fcfg["rule"]);
            }
        }
        // Ventana deslizante de 5 s.
        self.extra["likeWindow"] = jn(n0(&self.extra["likeWindow"]) * 0.8);
        if changed { self.push_extras(); }
    }

    // ===================== victorias / derrotas =====================
    pub fn wins_op(&mut self, op: &str, amount: f64) -> Value {
        let amount = if amount == 0.0 { 1.0 } else { amount };
        {
            let w = ensure_obj(&mut self.cfg["features"], "wins");
            let (win, lose) = (n0(&w["win"]), n0(&w["lose"]));
            match op {
                "win" => w["win"] = jn((win + amount).max(0.0)),
                "unwin" => w["win"] = jn((win - amount).max(0.0)),
                "lose" => w["lose"] = jn((lose + amount).max(0.0)),
                "unlose" => w["lose"] = jn((lose - amount).max(0.0)),
                "setwin" => w["win"] = jn(amount.max(0.0)),
                "setlose" => w["lose"] = jn(amount.max(0.0)),
                "target" => w["target"] = jn(amount.max(1.0)),
                "reset" => {
                    if win > 0.0 || lose > 0.0 {
                        let h = ensure_arr(w, "history"); h.insert(0, json!({ "t": now(), "win": win, "lose": lose })); h.truncate(30);
                    }
                    w["win"] = json!(0); w["lose"] = json!(0);
                }
                _ => {}
            }
        }
        let w = self.cfg["features"]["wins"].clone();
        if op == "win" {
            let target = nd(&w["target"], 5.0);
            if n0(&w["win"]) >= target && n0(&w["win"]) - amount < target {
                log(format!("🏆 ¡Meta de victorias alcanzada! ({}/{})", n0(&w["win"]), target));
                broadcast(json!({ "kind": "alert", "alert": { "title": "🏆 ¡VICTORIA!", "text": format!("{} / {} victorias", n0(&w["win"]), target), "duration": 6, "style": "gold" } }));
                if truthy(&w["rule"]) { self.run_rule(&w["rule"], None); }
                if truthy(&w["autoReset"]) { return self.wins_op("reset", 0.0); }
            }
        }
        store::save(); self.push_extras();
        w
    }

    // ===================== encuesta por chat =====================
    pub fn poll_start(&mut self, v: &Value) -> anyhow::Result<()> {
        // Las opciones pueden venir como lista [{text,…}] o como texto (una por línea, desde el editor de reglas).
        let list: Vec<Value> = if let Some(s) = v["options"].as_str() { s.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).map(|l| json!({ "text": l })).collect() } else { arr(&v["options"]).to_vec() };
        let opts: Vec<Value> = list.iter().filter(|o| truthy(&o["text"])).take(6).enumerate()
            .map(|(i, o)| json!({ "n": i + 1, "text": cut(&js(&o["text"]), 40), "color": o["color"], "icon": o["icon"], "rule": o["rule"], "modo": o["modo"], "votes": 0 })).collect();
        if opts.len() < 2 { anyhow::bail!("La encuesta necesita al menos 2 opciones"); }
        let secs = clampf(nd(&v["seconds"], 60.0), 10.0, 3600.0);
        self.extra["poll"] = json!({ "active": true, "question": cut(&so(&v["question"], "¿Qué hacemos?"), 80), "options": opts,
            "voters": {}, "total": 0, "seconds": jn(secs), "endsAt": jn(now() as f64 + secs * 1000.0), "winner": null });
        log(format!("🗳 Encuesta: {}", js(&self.extra["poll"]["question"])));
        self.push_extras();
        Ok(())
    }
    fn poll_vote(&mut self, ev: &Value) {
        if !truthy(&self.extra["poll"]["active"]) { return; }
        let txt = sd(&ev["comment"], "").trim().to_lowercase();
        let opts = arr(&self.extra["poll"]["options"]).to_vec();
        let pick = txt.trim_start_matches('!').parse::<usize>().ok().filter(|n| *n >= 1 && *n <= opts.len())
            .or_else(|| opts.iter().position(|o| js(&o["text"]).to_lowercase() == txt).map(|i| i + 1));
        let Some(n) = pick else { return };
        let uid = js(&ev["user"]["id"]);
        if self.extra["poll"]["voters"].get(&uid).is_some() { return; }
        self.extra["poll"]["voters"][&uid] = json!(n);
        let o = &mut self.extra["poll"]["options"][n - 1]; o["votes"] = jn(n0(&o["votes"]) + 1.0);
        self.extra["poll"]["total"] = jn(n0(&self.extra["poll"]["total"]) + 1.0);
        self.push_extras();
    }
    pub fn poll_close(&mut self) {
        if !truthy(&self.extra["poll"]["active"]) { return; }
        self.extra["poll"]["active"] = json!(false);
        let opts = arr(&self.extra["poll"]["options"]).to_vec();
        let best = opts.iter().max_by(|a, b| n0(&a["votes"]).partial_cmp(&n0(&b["votes"])).unwrap_or(std::cmp::Ordering::Equal)).cloned();
        if let Some(w) = best.filter(|w| n0(&w["votes"]) > 0.0) {
            log(format!("🗳 Ganó «{}» con {} votos", js(&w["text"]), n0(&w["votes"])));
            self.extra["poll"]["winner"] = w.clone();
            if truthy(&w["rule"]) { self.run_rule(&w["rule"], None); }
            if truthy(&w["modo"]) {
                let (id, n) = (js(&w["modo"]), js(&w["text"]));
                tokio::spawn(async move { match crate::server::modo_haz(&id, "start").await { Ok(_) => log(format!("El chat eligió jugar a {n}")), Err(e) => log(format!("✖ No se pudo empezar {n}: {e}")) } });
            }
        }
        self.extra["poll"]["closedAt"] = jn(now() as f64);
        self.push_extras();
    }

    // ===================== sprint de likes (Tap frenzy) =====================
    pub fn frenzy_start(&mut self, target: f64, seconds: f64, rule: &Value) {
        let secs = clampf(seconds, 5.0, 600.0);
        self.extra["frenzyLast"] = jn(now() as f64);
        self.extra["frenzy"] = json!({ "active": true, "target": jn(target.max(10.0)), "likes": 0, "seconds": jn(secs), "startedAt": jn(now() as f64),
            "endsAt": jn(now() as f64 + secs * 1000.0), "rule": rule, "users": {}, "done": false, "rate": 0 });
        log(format!("⚡ Sprint de likes: {} likes en {} s", target, secs));
        self.push_extras();
    }
    fn frenzy_like(&mut self, ev: &Value) {
        let likes = n0(&ev["likes"]);
        self.extra["likeWindow"] = jn(n0(&self.extra["likeWindow"]) + likes);
        if !truthy(&self.extra["frenzy"]["active"]) { return; }
        let f = &mut self.extra["frenzy"];
        f["likes"] = jn(n0(&f["likes"]) + likes);
        let el = ((now() as f64 - n0(&f["startedAt"])) / 1000.0).max(1.0);
        f["rate"] = jn((n0(&f["likes"]) / el).round());
        let u = &ev["user"]; let uid = js(&u["id"]);
        let users = ensure_obj(f, "users");
        let e = users.as_object_mut().unwrap().entry(uid).or_insert_with(|| json!({ "nick": u["nick"], "avatar": u["avatar"], "likes": 0 }));
        e["likes"] = jn(n0(&e["likes"]) + likes);
        if n0(&self.extra["frenzy"]["likes"]) >= n0(&self.extra["frenzy"]["target"]) { self.frenzy_end(true); } else { self.push_extras(); }
    }
    pub fn frenzy_end(&mut self, reached: bool) {
        if !truthy(&self.extra["frenzy"]["active"]) { return; }
        self.extra["frenzy"]["active"] = json!(false);
        self.extra["frenzy"]["done"] = json!(reached);
        self.extra["frenzy"]["endedAt"] = jn(now() as f64);
        if reached {
            log("⚡ ¡Sprint de likes conseguido!");
            let r = self.extra["frenzy"]["rule"].clone();
            if truthy(&r) { self.run_rule(&r, None); }
        } else { log("⚡ Sprint de likes: no se llegó a la meta"); }
        self.push_extras();
    }

    // ===================== bonificación ×N =====================
    pub fn bonus_start(&mut self, mult: f64, seconds: f64) {
        let secs = clampf(seconds, 5.0, 3600.0);
        self.extra["bonus"] = json!({ "active": true, "mult": jn(clampf(mult, 1.5, 10.0)), "seconds": jn(secs), "endsAt": jn(now() as f64 + secs * 1000.0) });
        log(format!("✖{} Bonificación durante {} s (puntos y temporizador)", mult, secs));
        self.push_extras();
    }
    pub fn bonus_stop(&mut self) { self.extra["bonus"]["active"] = json!(false); self.push_extras(); }

    // ===================== captcha de castigo =====================
    pub fn captcha_start(&mut self, ctype: &str, user: &Value) -> String {
        const TYPES: [&str; 8] = ["checkbox", "runaway", "images", "endless", "slider", "rotate", "text", "math"];
        let t = if TYPES.contains(&ctype) { ctype.to_string() } else { TYPES[rand_idx(TYPES.len())].to_string() };
        let id = rand_hex(6);
        self.extra["captcha"] = json!({ "active": true, "id": id, "type": t, "user": user, "t": now() });
        log(format!("🤖 Captcha ({t}) de {}", js(&user["nick"])));
        self.push_extras();
        id
    }
    pub fn captcha_solve(&mut self, id: &str) -> bool {
        if js(&self.extra["captcha"]["id"]) != id || !truthy(&self.extra["captcha"]["active"]) { return false; }
        self.extra["captcha"]["active"] = json!(false);
        log("✔ Captcha resuelto");
        self.push_extras();
        true
    }

    // ===================== ruletas con rareza =====================
    /// Elige un premio según su rareza (común 60, rara 25, épica 10, legendaria 5).
    pub fn spinner_pick(&self, id: &Value) -> Option<(Value, usize)> {
        let list = arr(&self.cfg["features"]["spinners"]);
        let sp = list.iter().find(|s| s["id"] == *id).or(list.first())?.clone();
        let items = arr(&sp["items"]).to_vec();
        let total: f64 = items.iter().map(|i| rarity_weight(&so(&i["rarity"], "common"))).sum();
        if total <= 0.0 { return None; }
        let mut r = rand_f() * total;
        for (i, it) in items.iter().enumerate() { r -= rarity_weight(&so(&it["rarity"], "common")); if r <= 0.0 { return Some((sp, i)); } }
        Some((sp, items.len() - 1))
    }

    // ===================== batalla PK de TikTok =====================
    fn pk_update(&mut self, p: &Value) {
        let me = so(&self.cfg["settings"]["username"], "").trim_start_matches('@').to_lowercase();
        let pk = ensure_obj(&mut self.extra, "pk");
        if p["battleId"] != pk["battleId"] && truthy(&p["battleId"]) { *pk = json!({ "battleId": p["battleId"], "anchors": {}, "scores": {}, "active": true }); }
        if p["action"] == json!(5) || p["action"] == json!(6) { pk["active"] = json!(false); pk["finishedAt"] = jn(now() as f64); }
        if p["action"] == json!(4) { pk["active"] = json!(true); }
        if truthy(&p["endMs"]) { pk["endsAt"] = p["endMs"].clone(); }
        else if truthy(&p["startMs"]) && truthy(&p["duration"]) { pk["endsAt"] = jn(n0(&p["startMs"]) + n0(&p["duration"]) * 1000.0); }
        for a in arr(&p["anchors"]) {
            let mut a = a.clone();
            a["me"] = json!(!me.is_empty() && js(&a["handle"]).to_lowercase() == me);
            let id = js(&a["id"]);
            pk["anchors"][id] = a;
        }
        for s in arr(&p["scores"]) { pk["scores"][js(&s["id"])] = json!({ "score": s["score"], "top": s["top"] }); }
        if !truthy(&pk["active"]) && pk.get("finishedAt").is_none() { pk["active"] = json!(true); }
        self.push_extras();
    }
}
