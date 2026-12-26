//! Base de datos de espectadores: puntos, niveles, insignias (seguidor/suscriptor/moderador) y movimientos.
//! Se guarda en config.json → points y txlog.
use crate::state::{broadcast, State};
use crate::store;
use crate::util::*;
use serde_json::{json, Value};

const MAX_TX: usize = 1000;
/// Con qué nombre se guarda cada dato de TikTok: nivel de donador, nivel del club de fans y nombre del club.
const NIVELES: [(&str, &str); 3] = [("don", "gifterLevel"), ("fan", "fanLevel"), ("club", "fanClub")];

/// TikTok no manda siempre los niveles (al entrar casi nunca viene el del club de fans): se completan con lo último que dijo de esa persona.
/// Los mensajes y los regalos sí lo traen todo; si ahí ya no viene, es que lo perdió o lo escondió, y se olvida.
fn completa(p: &mut Value, ev: &mut Value) {
    if !p.is_object() || !ev["user"].is_object() { return; }
    let todo = matches!(js(&ev["type"]).as_str(), "chat" | "gift") && ev["user"].get("follower").is_some();
    for (guardado, dato) in NIVELES {
        if truthy(&ev["user"][dato]) || !truthy(&p[guardado]) { continue; }
        if todo { if let Some(o) = p.as_object_mut() { o.remove(guardado); } } else { ev["user"][dato] = p[guardado].clone(); }
    }
}

pub struct LevelInfo { pub level: i64, pub current: f64, pub next: f64 }

impl State {
    fn lvl_params(&self) -> (f64, f64) {
        let f = &self.cfg["features"];
        (nd(&f["levelBase"], 100.0).max(1.0), nd(&f["levelMult"], 1.0).max(1.0))
    }
    /// Nivel 1 desde 0 puntos; cada nivel pide levelBase × levelMult^(nivel-1) puntos más que el anterior.
    pub fn level_info(&self, points: f64) -> LevelInfo {
        let (base, mult) = self.lvl_params();
        let (mut level, mut need, mut acc) = (1i64, base, 0.0);
        while points >= acc + need && level < 999 { acc += need; level += 1; need = (base * mult.powi((level - 1) as i32)).round(); }
        LevelInfo { level, current: points - acc, next: need }
    }
    pub fn level_table(&self, n: i64) -> Value {
        let (base, mult) = self.lvl_params();
        let mut out = vec![]; let mut acc = 0.0;
        for l in 1..=n { out.push(json!({ "level": l, "from": jn(acc) })); acc += (base * mult.powi((l - 1) as i32)).round(); }
        Value::Array(out)
    }
    pub fn lvl(&self, u: &Value) -> i64 { self.level_info(n0(&u["points"])).level.max(n0(&u["lockedLevel"]) as i64) }

    /// Completa el nivel de donador y el del club de fans de quien viene en el evento.
    pub fn niveles(&mut self, ev: &mut Value) {
        let id = js(&ev["user"]["id"]);
        if let Some(p) = self.cfg["points"].get_mut(&id) { completa(p, ev); }
    }
    /// Registra o actualiza al usuario. Devuelve su id si es válido.
    pub fn touch(&mut self, user: &Value) -> Option<String> {
        let id = js(&user["id"]);
        if !truthy(&user["id"]) || id == "anonimo" { return None; }
        let now = now_ms();
        let db = ensure_obj(&mut self.cfg, "points");
        let u = db.as_object_mut().unwrap().entry(id.clone()).or_insert_with(|| json!({
            "nick": user["nick"], "avatar": so(&user["avatar"], ""), "points": 0, "coins": 0, "likes": 0, "firstSeen": now
        }));
        if truthy(&user["nick"]) { u["nick"] = user["nick"].clone(); }
        if truthy(&user["avatar"]) { u["avatar"] = user["avatar"].clone(); }
        u["lastSeen"] = json!(now);
        for k in ["follower", "subscriber", "moderator"] { if user.get(k).is_some() { u[k] = json!(truthy(&user[k])); } }
        for (guardado, dato) in NIVELES { if truthy(&user[dato]) { u[guardado] = user[dato].clone(); } }
        store::save();
        Some(id)
    }
    pub fn user_get(&self, id: &str) -> Value {
        let Some(u) = self.cfg["points"].get(id) else { return Value::Null };
        let li = self.level_info(n0(&u["points"]));
        spread(&spread(&json!({ "id": id }), u.clone()), json!({ "level": self.lvl(u), "current": jn(li.current), "next": jn(li.next), "rank": self.rank(id) }))
    }
    pub fn rank(&self, id: &str) -> i64 {
        let Some(p) = self.cfg["points"].get(id).map(|u| n0(&u["points"])) else { return 0 };
        1 + self.cfg["points"].as_object().map_or(0, |m| m.values().filter(|u| n0(&u["points"]) > p).count() as i64)
    }
    fn entries(&self) -> Vec<Value> {
        self.cfg["points"].as_object().map(|m| m.iter().map(|(id, u)| spread(&spread(&json!({ "id": id }), u.clone()), json!({ "level": self.lvl(u) }))).collect()).unwrap_or_default()
    }
    /// Se llama con cada evento: solo se copian los que salen, y sin lo que un overlay no usa.
    pub fn top(&self, n: usize) -> Value {
        let mut v: Vec<(&String, &Value, f64)> = self.cfg["points"].as_object().map(|m| m.iter().map(|(id, u)| (id, u, n0(&u["points"]))).collect()).unwrap_or_default();
        v.sort_by(|a, b| b.2.total_cmp(&a.2)); v.truncate(n);
        Value::Array(v.into_iter().map(|(id, u, _)| {
            let mut x = json!({ "id": id, "level": self.lvl(u) });
            for k in ["nick", "avatar", "points", "coins", "likes", "firstSeen", "lastSeen", "follower", "subscriber", "moderator"] { if let Some(y) = u.get(k) { x[k] = y.clone(); } }
            x
        }).collect())
    }
    pub fn user_list(&self, q: &str, sort: &str, limit: usize) -> Value {
        let s = q.to_lowercase(); let s = s.trim_start_matches('@');
        let mut v: Vec<Value> = self.entries().into_iter().filter(|u| s.is_empty() || js(&u["id"]).to_lowercase().contains(s) || js(&u["nick"]).to_lowercase().contains(s)).collect();
        let key = |u: &Value| match sort { "recent" => n0(&u["lastSeen"]), "coins" => n0(&u["coins"]), _ => n0(&u["points"]) };
        v.sort_by(|a, b| key(b).partial_cmp(&key(a)).unwrap_or(std::cmp::Ordering::Equal));
        v.truncate(limit); Value::Array(v)
    }
    pub fn user_count(&self) -> usize { self.cfg["points"].as_object().map_or(0, |m| m.len()) }

    /// Suma (o resta) puntos. Devuelve los puntos realmente aplicados.
    pub fn add_points(&mut self, user: &Value, amount: f64, reason: &str, coins: f64, likes: f64, multiplier: bool) -> f64 {
        let Some(id) = self.touch(user) else { return 0.0 };
        let sub_mult = nd(&self.cfg["features"]["subMultiplier"], 1.0).max(1.0);
        let mut pts = if amount.is_nan() { 0.0 } else { amount };
        if multiplier && pts > 0.0 && truthy(&self.cfg["points"][&id]["subscriber"]) { pts *= sub_mult; }
        if multiplier && pts > 0.0 { pts *= self.bonus_mult(); } // bonificación ×N activa
        let pts = js_round(pts);
        {
            let u = &mut self.cfg["points"][&id];
            u["coins"] = jn(n0(&u["coins"]) + coins);
            u["likes"] = jn(n0(&u["likes"]) + likes);
        }
        if pts == 0.0 { store::save(); return 0.0; }
        let before = self.lvl(&self.cfg["points"][&id]);
        let total = (n0(&self.cfg["points"][&id]["points"]) + pts).max(0.0);
        self.cfg["points"][&id]["points"] = jn(total);
        if pts > 0.0 { self.session_earned += pts; }
        let (nick, avatar) = (self.cfg["points"][&id]["nick"].clone(), self.cfg["points"][&id]["avatar"].clone());
        self.tx_log(&id, &nick, pts, reason);
        let lvl = self.lvl(&self.cfg["points"][&id]);
        broadcast(json!({ "kind": "points", "user": { "id": id, "nick": nick, "avatar": avatar }, "amount": jn(pts), "total": jn(total), "reason": reason, "level": lvl, "levelUp": lvl > before }));
        store::save();
        // En un live con mucha gente sube alguien a cada rato: uno cada 8 s como mucho.
        let t = now_ms();
        if lvl > before && t - self.user_cooldowns.get("nivel|").copied().unwrap_or(0) >= 8000 {
            self.user_cooldowns.insert("nivel|".into(), t);
            self.bot("levelUp", json!({ "level": lvl, "points": crate::features::group_es(total) }), &json!({ "id": id, "nick": nick, "avatar": avatar }));
        }
        pts
    }
    /// Los likes llegan en grupitos: lo que no llega a un punto se guarda para el siguiente.
    pub fn puntos_por_likes(&mut self, id: &str, likes: f64, por_diez: f64) -> f64 {
        let r = self.like_rest.entry(id.to_string()).or_default();
        let t = *r + likes.max(0.0) * por_diez.max(0.0) / 10.0; let p = (t + 1e-9).floor(); *r = t - p; p
    }
    /// Cobra puntos si alcanzan.
    pub fn charge(&mut self, user: &Value, amount: f64, reason: &str) -> bool {
        let amount = js_round(if amount.is_nan() { 0.0 } else { amount });
        if amount <= 0.0 { return true; }
        let id = js(&user["id"]);
        match self.cfg["points"].get(&id) { Some(u) if n0(&u["points"]) >= amount => {}, _ => return false }
        self.add_points(user, -amount, reason, 0.0, 0.0, false);
        true
    }
    pub fn user_set(&mut self, id: &str, points: &Value) -> anyhow::Result<Value> {
        let Some(u) = self.cfg["points"].get(id) else { anyhow::bail!("Usuario no encontrado") };
        let diff = js_round(n0(points)) - n0(&u["points"]);
        let nick = u["nick"].clone();
        self.cfg["points"][id]["points"] = jn(n0(&u["points"]) + diff);
        self.tx_log(id, &nick, diff, "ajuste manual"); store::save();
        Ok(self.user_get(id))
    }
    /// A quién se refiere «@ana»: por su @usuario o por su apodo (es lo que pone TikTok al mencionar), dentro de su plataforma.
    /// Si detrás del nombre hay más palabras («@ana por ayudar»), sobran.
    fn busca_persona(&self, quien: &str, yo: &str) -> Option<String> {
        let m = self.cfg["points"].as_object()?;
        let pre = yo.split_once(':').map_or(String::new(), |x| format!("{}:", x.0));
        let suya = |k: &str| if pre.is_empty() { !k.contains(':') } else { k.starts_with(&pre) };
        let llave = |s: &str| locale_key(&crate::habla::llano(s)).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
        let palabras: Vec<&str> = quien.trim().trim_start_matches('@').split_whitespace().collect();
        for n in (1..=palabras.len()).rev() {
            let w = palabras[..n].join(" "); let id = w.to_lowercase();
            if let Some(k) = m.keys().find(|k| suya(k) && k[pre.len()..].to_lowercase() == id).or_else(|| m.keys().find(|k| k.to_lowercase() == id)) { return Some(k.clone()); }
            let nk = llave(&w);
            let mut l: Vec<(&String, &Value)> = m.iter().filter(|(k, u)| suya(k) && if nk.is_empty() { js(&u["nick"]).trim() == w } else { llave(&js(&u["nick"])) == nk }).collect();
            l.sort_by(|a, b| (a.0 == yo).cmp(&(b.0 == yo)).then(n0(&b.1["lastSeen"]).total_cmp(&n0(&a.1["lastSeen"]))));
            if let Some((k, _)) = l.first() { return Some((*k).clone()); }
        }
        None
    }
    pub fn transfer(&mut self, from: &Value, a: &str, amount: f64) -> Value {
        let amount = js_round(if amount.is_nan() { 0.0 } else { amount });
        let to = self.busca_persona(a, &js(&from["id"]));
        if amount <= 0.0 { return json!({ "ok": false, "why": "cantidad" }); }
        let Some(to) = to else { return json!({ "ok": false, "why": "destino" }) };
        if to == js(&from["id"]) { return json!({ "ok": false, "why": "mismo" }); }
        if !self.charge(from, amount, &format!("enviado a @{}", crate::respuestas::sin_prefijo(&to))) { return json!({ "ok": false, "why": "saldo" }); }
        let t = self.cfg["points"][&to].clone();
        self.add_points(&json!({ "id": to, "nick": t["nick"], "avatar": t["avatar"] }), amount, &format!("regalo de @{}", crate::respuestas::sin_prefijo(&js(&from["id"]))), 0.0, 0.0, false);
        json!({ "ok": true, "to": to, "nick": t["nick"], "amount": jn(amount) })
    }
    pub fn user_remove(&mut self, id: &str) { if let Some(m) = self.cfg["points"].as_object_mut() { m.remove(id); } store::save(); }

    fn tx_log(&mut self, id: &str, nick: &Value, amount: f64, reason: &str) {
        let tx = ensure_arr(&mut self.cfg, "txlog");
        tx.push(json!({ "t": now_ms(), "id": id, "nick": nick, "amount": jn(amount), "reason": reason }));
        if tx.len() > MAX_TX { let n = tx.len() - MAX_TX; tx.drain(0..n); }
    }
    pub fn transactions(&self, n: usize, id: &str) -> Value {
        let v: Vec<Value> = arr(&self.cfg["txlog"]).iter().filter(|t| id.is_empty() || js(&t["id"]) == id).cloned().collect();
        let start = v.len().saturating_sub(n);
        Value::Array(v[start..].iter().rev().cloned().collect())
    }

    /// Reduce los puntos de todos un porcentaje. Los niveles se conservan.
    pub fn halve(&mut self, percent: &Value) {
        let p = clampf(nd(percent, 50.0), 1.0, 99.0) / 100.0;
        let ids: Vec<String> = self.cfg["points"].as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
        for id in ids {
            let pts = n0(&self.cfg["points"][&id]["points"]);
            let lv = self.level_info(pts).level.max(n0(&self.cfg["points"][&id]["lockedLevel"]) as i64);
            self.cfg["points"][&id]["lockedLevel"] = json!(lv);
            self.cfg["points"][&id]["points"] = jn((pts * (1.0 - p)).floor());
        }
        self.cfg["lastHalving"] = json!(now_ms());
        store::save_now(self);
    }
    pub fn reset_points(&mut self, mode: &str, days: f64) {
        match mode {
            "all" => { self.cfg["points"] = json!({}); self.rt.vistos.clear(); }
            "zero" => if let Some(m) = self.cfg["points"].as_object_mut() { for u in m.values_mut() { u["points"] = json!(0); } },
            "inactive" => { let lim = now_ms() as f64 - days * 864e5; if let Some(m) = self.cfg["points"].as_object_mut() { m.retain(|_, u| n0(&u["lastSeen"]) >= lim); } }
            _ => {}
        }
        store::save_now(self);
    }
    pub fn start_challenge(&mut self, name: &Value) -> anyhow::Result<Value> {
        if truthy(&self.cfg["challenge"]["active"]) { anyhow::bail!("Ya hay un desafío en marcha"); }
        let mut backup = serde_json::Map::new();
        if let Some(m) = self.cfg["points"].as_object_mut() { for (id, u) in m.iter_mut() { backup.insert(id.clone(), u["points"].clone()); u["points"] = json!(0); } }
        self.cfg["challenge"] = json!({ "active": true, "name": cut(&so(name, "Desafío"), 60), "started": now_ms(), "backup": backup });
        store::save_now(self);
        Ok(self.cfg["challenge"].clone())
    }
    pub fn end_challenge(&mut self, keep: bool) -> anyhow::Result<Value> {
        let c = self.cfg["challenge"].clone();
        if !truthy(&c["active"]) { anyhow::bail!("No hay ningún desafío activo"); }
        let results = self.top(10);
        if let Some(m) = self.cfg["points"].as_object_mut() {
            for (id, u) in m.iter_mut() { let b = n0(&c["backup"][id]); u["points"] = jn(b + if keep { n0(&u["points"]) } else { 0.0 }); }
        }
        self.cfg["challenge"] = json!({ "active": false, "name": c["name"], "ended": now_ms(), "results": results });
        store::save_now(self);
        Ok(results)
    }
}

/// Math.round de JS (redondea .5 hacia +∞).
pub fn js_round(x: f64) -> f64 { (x + 0.5).floor() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn niveles_que_faltan() {
        let mut p = json!({ "nick": "Ana", "don": 27, "fan": 14, "club": "Las estrellas" });
        let mut e = json!({ "type": "join", "user": { "id": "ana", "follower": true } }); completa(&mut p, &mut e);
        assert_eq!(e["user"], json!({ "id": "ana", "follower": true, "gifterLevel": 27, "fanLevel": 14, "fanClub": "Las estrellas" }));
        // Lo que dice TikTok manda sobre lo guardado.
        let mut e = json!({ "type": "join", "user": { "id": "ana", "gifterLevel": 28 } }); completa(&mut p, &mut e); assert_eq!(e["user"]["gifterLevel"], 28); assert_eq!(e["user"]["fanLevel"], 14);
        // Un mensaje lo trae todo: si el club ya no viene, se olvida.
        let mut e = json!({ "type": "chat", "user": { "id": "ana", "follower": true, "gifterLevel": 28 } }); completa(&mut p, &mut e);
        assert!(e["user"].get("fanLevel").is_none()); assert!(p.get("fan").is_none() && p.get("club").is_none()); assert_eq!(p["don"], 27);
        let mut e = json!({ "type": "like", "user": { "id": "ana" } }); completa(&mut p, &mut e); assert!(e["user"].get("fanLevel").is_none()); assert_eq!(e["user"]["gifterLevel"], 27);
        let mut e = json!({ "type": "viewers" }); completa(&mut p, &mut e); assert_eq!(e, json!({ "type": "viewers" }));
    }
}
