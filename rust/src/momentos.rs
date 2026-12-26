//! Momentos del live: reglas al empezar o terminar, al llegar a una cifra o cuando una persona suma monedas;
//! el mensaje destacado, la barra de energía y la votación del modo de Minecraft.
use crate::state::{broadcast, log, State, ST};
use crate::store;
use crate::util::*;
use serde_json::{json, Value};

pub const METRICAS: &[&str] = &["likes", "coins", "gifts", "follows", "shares", "chats", "subs", "viewers", "minutos"];
/// Si el live da un salto grande de golpe, una regla «cada N» no se repite sin fin.
const REPITE_MAX: f64 = 5.0;

/// Cuántas veces se ha pasado por la cifra: con «cada», 25.000 likes de 10.000 en 10.000 son 2.
fn pasos(v: f64, cada: f64, repite: bool) -> f64 { if cada <= 0.0 || v < cada { 0.0 } else if repite { (v / cada).floor() } else { 1.0 } }

/// Monedas que lleva una persona en el live: ¿cuántas veces pasa por la cifra con este regalo?
pub fn suma(t: &Value, total: f64, ahora: f64) -> usize {
    let (n, r) = (n0(&t["monedas"]), t["repite"] != json!(false));
    (pasos(total, n, r) - pasos(total - ahora, n, r)).clamp(0.0, REPITE_MAX) as usize
}

impl State {
    fn sistema(&self, tipo: &str, extra: Value) -> Value { spread(&json!({ "type": tipo, "user": { "id": "livetok", "nick": "LiveTok", "avatar": "" } }), extra) }
    fn mide(&self, m: &str) -> f64 {
        match m {
            "viewers" => n0(&self.stats["peakViewers"]),
            "minutos" => { let i = n0(&self.extra["vivoIni"]); if i > 0.0 && !truthy(&self.extra["acabado"]) { ((now_ms() as f64 - i) / 60_000.0).max(0.0) } else { 0.0 } }
            m if METRICAS.contains(&m) => n0(&self.stats[m]),
            _ => 0.0,
        }
    }
    /// Reglas «Cuando el live llegue a…». Se mira con cada evento y cada 10 s.
    pub fn hitos_mira(&mut self) {
        let l: Vec<Value> = arr(store::active_rules(&self.cfg)).iter().filter(|r| r["trigger"]["type"] == "hito" && truthy(&r["enabled"])).cloned().collect();
        for r in l {
            let t = &r["trigger"]; let id = js(&r["id"]);
            // La marca lleva la cifra: si se cambia la regla, se vuelve a contar desde donde va el live.
            let k = format!("{}|{}|{}", js(&t["metrica"]), js(&t["valor"]), truthy(&t["repite"]));
            let v = self.mide(&js(&t["metrica"])); let n = pasos(v, n0(&t["valor"]), truthy(&t["repite"]));
            if !self.extra["hitos"].is_object() { self.extra["hitos"] = json!({}); }
            let antes = self.extra["hitos"][&id].clone();
            // Una regla recién creada no salta por lo que ya había pasado.
            if antes["k"] != json!(k) { self.extra["hitos"][&id] = json!({ "k": k, "n": n }); continue; }
            let falta = n - n0(&antes["n"]);
            if falta == 0.0 { continue; }
            self.extra["hitos"][&id]["n"] = json!(n);
            if falta > 0.0 {
                let ev = self.sistema("hito", json!({ "valor": jn(n0(&t["valor"]) * if truthy(&t["repite"]) { n } else { 1.0 }) }));
                self.fire(&r, &ev, falta.min(REPITE_MAX) as usize);
            }
        }
    }
    /// Reglas «Al empezar el live» y «Al terminar».
    pub fn momento_live(&mut self, cual: &str) {
        let l: Vec<Value> = arr(store::active_rules(&self.cfg)).iter().filter(|r| r["trigger"]["type"] == "live" && truthy(&r["enabled"]) && so(&r["trigger"]["momento"], "empieza") == cual).cloned().collect();
        let ev = self.sistema("live", json!({ "momento": cual }));
        for r in l { self.fire(&r, &ev, 1); }
    }

    // ===================== mensaje destacado =====================
    /// { user, comment, seconds, platform } lo enseña; { quita: true } lo retira.
    pub fn destaca(&mut self, v: &Value) {
        let texto = cut(js(&if v["comment"].is_null() { json!("") } else { v["comment"].clone() }).trim(), 300);
        if truthy(&v["quita"]) || texto.is_empty() { if let Some(m) = self.extra.as_object_mut() { m.remove("destaca"); } }
        else {
            let s = clampf(nd(&v["seconds"], 12.0), 0.0, 600.0); let u = crate::vivo::sin_insignias(&v["user"]);
            self.extra["destaca"] = json!({ "id": now_ms(), "user": { "id": u["id"], "nick": so(&u["nick"], "Anónimo"), "avatar": so(&u["avatar"], "") }, "comment": texto, "platform": so(&v["platform"], "tiktok"),
                "hasta": if v["seconds"] == json!(0) { json!(0) } else { jn(now_ms() as f64 + s * 1000.0) } });
        }
        self.destaca_manda();
    }
    /// «queda» son los milisegundos que faltan: el overlay puede estar en otro PC con la hora distinta.
    pub fn destacado(&self) -> Value {
        let d = &self.extra["destaca"]; let h = n0(&d["hasta"]); let queda = h - now_ms() as f64;
        if d.is_object() && (h == 0.0 || queda > 0.0) { let mut d = d.clone(); d["queda"] = jn(queda.max(0.0)); d } else { Value::Null }
    }
    fn destaca_manda(&self) { broadcast(json!({ "kind": "destaca", "d": self.destacado() })); }

    // ===================== barra de energía =====================
    pub fn energia_vista(&self) -> Value {
        let c = &self.cfg["features"]["energia"]; let e = &self.extra["energia"];
        json!({ "kind": "energia", "v": jn((n0(&e["v"]) * 10.0).round() / 10.0), "nombre": so(&c["nombre"], "Energía"), "fiesta": jn(n0(&e["fiesta"])), "queda": jn((n0(&e["fiesta"]) - now_ms() as f64).max(0.0)), "veces": jn(n0(&e["veces"])), "segundos": jn(nd(&c["segundos"], 10.0)) })
    }
    /// Cuánto suma cada cosa. Con «se adapta», cuesta más llenarla cuanta más gente hay.
    pub fn energia_evento(&mut self, ev: &Value) {
        let c = &self.cfg["features"]["energia"]; if !truthy(&c["enabled"]) && !crate::overlays::is_open("energia.html") { return; }
        let v = |k: &str| n0(&c[k]);
        let x = match js(&ev["type"]).as_str() {
            "gift" => n0(&ev["gift"]["coins"]) * nd(&ev["gift"]["count"], 1.0) * v("monedas"), "like" => n0(&ev["likes"]) * v("likes") / 100.0,
            "chat" => v("chat"), "follow" => v("follow"), "share" => v("share"), "subscribe" => v("sub"), _ => 0.0 };
        if x <= 0.0 { return; }
        let gente = if truthy(&c["adapta"]) { (n0(&self.stats["viewers"]) / 50.0).max(1.0).sqrt() } else { 1.0 };
        if n0(&self.extra["energia"]["fiesta"]) > now_ms() as f64 { return; }
        let e = ensure_obj(&mut self.extra, "energia"); let n = n0(&e["v"]) + x / gente; e["v"] = json!(n.min(100.0));
        if n >= 100.0 { self.energia_llena(); }
        broadcast(self.energia_vista());
    }
    fn energia_llena(&mut self) {
        let c = self.cfg["features"]["energia"].clone(); let s = clampf(nd(&c["segundos"], 10.0), 3.0, 120.0);
        let e = ensure_obj(&mut self.extra, "energia"); e["fiesta"] = json!(now_ms() as f64 + s * 1000.0); e["veces"] = jn(n0(&e["veces"]) + 1.0);
        log(format!("La barra de {} se llenó", so(&c["nombre"], "energía").to_lowercase()));
        if truthy(&c["rule"]) { self.run_rule(&c["rule"], None); }
    }
    /// Cada segundo: baja sola, y al acabar la fiesta empieza de cero.
    pub fn energia_tick(&mut self) {
        let e = &self.extra["energia"]; let (v, f) = (n0(&e["v"]), n0(&e["fiesta"])); let t = now_ms() as f64;
        if f > t || (v <= 0.0 && f == 0.0) { return; }
        let baja = clampf(n0(&self.cfg["features"]["energia"]["baja"]), 0.0, 50.0);
        let e = ensure_obj(&mut self.extra, "energia");
        if f > 0.0 { e["v"] = json!(0); e["fiesta"] = json!(0); } else if baja == 0.0 { return; } else { e["v"] = json!((v - baja).max(0.0)); }
        broadcast(self.energia_vista());
    }

    // ===================== votar el modo de Minecraft =====================
    /// El chat elige entre varios modos con el número: { seconds, cuantos, modos: ["caja", …] }.
    pub fn modo_vota(&mut self, v: &Value) -> anyhow::Result<()> {
        if self.cfg["settings"]["mcMode"] == "bedrock" { anyhow::bail!("Los modos de juego son para Minecraft Java"); }
        let todos: Value = serde_json::from_str(&crate::assets::text("public/modos.json").unwrap_or_default()).unwrap_or(Value::Null);
        let pide: Vec<String> = if let Some(s) = v["modos"].as_str() { s.split([',', '\n']).map(|x| x.trim().to_string()).collect() } else { arr(&v["modos"]).iter().map(js).collect() };
        let mut l: Vec<&Value> = arr(&todos["modos"]).iter().filter(|m| pide.iter().all(|x| x.is_empty()) || pide.contains(&js(&m["id"]))).collect();
        if l.len() < 2 { anyhow::bail!("Elige al menos dos modos para votar"); }
        let n = clampf(nd(&v["cuantos"], 4.0), 2.0, 6.0) as usize;
        while l.len() > n { l.remove(rand_idx(l.len())); }
        self.poll_start(&json!({ "question": "¿A qué jugamos?", "seconds": nd(&v["seconds"], 45.0), "options": l.iter().map(|m| json!({ "text": m["n"], "color": m["c"][0], "modo": m["id"] })).collect::<Vec<_>>() }))
    }
}

/// Una regla al azar de las elegidas.
pub fn azar(a: &Value, ev: &Value) -> anyhow::Result<()> {
    let l: Vec<&Value> = arr(&a["reglas"]).iter().filter(|x| truthy(x)).collect();
    if l.is_empty() { anyhow::bail!("Elige qué reglas pueden salir"); }
    ST.lock().run_rule(l[rand_idx(l.len())], Some(ev.clone())); Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn con(reglas: Value) -> State { let mut s = crate::state::nuevo(store::defaults()); s.cfg["profiles"] = json!([{ "id": "p", "name": "P", "rules": reglas }]); s.cfg["activeProfile"] = json!("p"); s.pausa = true; s.stats = crate::engine::cero(); s }
    fn regla(id: &str, t: Value) -> Value { json!({ "id": id, "name": id, "enabled": true, "trigger": t, "actions": [{ "type": "wait", "ms": 1 }] }) }
    #[test]
    fn la_cifra_salta_una_vez_o_cada_tantas() {
        let mut s = con(json!([regla("uno", json!({ "type": "hito", "metrica": "likes", "valor": 1000 })), regla("cada", json!({ "type": "hito", "metrica": "likes", "valor": 1000, "repite": true }))]));
        s.hitos_mira(); assert_eq!(s.queue.len(), 0);
        s.stats["likes"] = json!(999); s.hitos_mira(); assert_eq!(s.queue.len(), 0);
        s.stats["likes"] = json!(2500); s.hitos_mira(); assert_eq!(s.queue.len(), 3, "una vez la fija y dos la que se repite");
        s.hitos_mira(); assert_eq!(s.queue.len(), 3);
        s.stats["likes"] = json!(3000); s.hitos_mira(); assert_eq!(s.queue.len(), 4); assert_eq!(js(&s.queue[3].ev["valor"]), "3000");
        // Una regla nueva con el live ya empezado espera a la siguiente.
        ensure_arr(&mut s.cfg["profiles"][0], "rules").push(regla("tarde", json!({ "type": "hito", "metrica": "likes", "valor": 500, "repite": true })));
        s.hitos_mira(); assert_eq!(s.queue.len(), 4); s.stats["likes"] = json!(3500); s.hitos_mira(); assert_eq!(s.queue.len(), 5);
        // Live nuevo: los contadores vuelven a cero y todo vuelve a contar.
        s.stats["likes"] = json!(0); s.hitos_mira(); s.stats["likes"] = json!(1000); s.hitos_mira(); assert!(s.queue.len() >= 7);
    }
    #[test]
    fn lo_que_suma_una_persona() {
        let t = json!({ "monedas": 100 });
        assert_eq!((suma(&t, 99.0, 99.0), suma(&t, 100.0, 1.0), suma(&t, 150.0, 50.0), suma(&t, 350.0, 200.0), suma(&t, 9_000.0, 9_000.0)), (0, 1, 0, 2, 5));
        assert_eq!((suma(&json!({ "monedas": 100, "repite": false }), 350.0, 300.0), suma(&json!({ "monedas": 100, "repite": false }), 350.0, 100.0), suma(&json!({}), 5.0, 5.0)), (1, 0, 0));
    }
    #[test]
    fn la_energia_se_llena_descansa_y_baja() {
        let mut s = con(json!([])); s.cfg["features"]["energia"]["enabled"] = json!(true); s.cfg["features"]["energia"]["adapta"] = json!(false); s.cfg["features"]["energia"]["monedas"] = json!(1); s.cfg["features"]["energia"]["baja"] = json!(2);
        let g = |c: i64| json!({ "type": "gift", "user": { "id": "a" }, "gift": { "coins": c, "count": 1 } });
        s.energia_evento(&g(40)); s.energia_tick(); assert_eq!(n0(&s.extra["energia"]["v"]), 38.0);
        s.energia_evento(&g(500)); assert_eq!((n0(&s.extra["energia"]["v"]), n0(&s.extra["energia"]["veces"])), (100.0, 1.0));
        s.energia_evento(&g(500)); s.energia_tick(); assert_eq!(n0(&s.extra["energia"]["veces"]), 1.0, "mientras dura la fiesta no vuelve a contar");
        s.extra["energia"]["fiesta"] = json!(1); s.energia_tick(); assert_eq!(n0(&s.extra["energia"]["v"]), 0.0);
    }
    #[test]
    fn una_tecla_lanza_su_regla() {
        let mut s = con(json!([regla("t", json!({ "type": "tecla", "tecla": "ctrl+f9" })), regla("sin", json!({ "type": "tecla", "tecla": "" })), regla("no", json!({ "type": "gift" }))]));
        let l: Vec<_> = s.hotkeys().into_iter().filter(|x| x.1.starts_with("regla:")).collect(); assert_eq!(l, [("ctrl+f9".to_string(), "regla:t".to_string())]);
        s.hotkey("regla:t"); assert_eq!((s.queue.len(), js(&s.queue[0].ev["type"]).as_str()), (1, "system"));
        s.cfg["profiles"][0]["rules"][0]["enabled"] = json!(false); assert!(!s.hotkeys().iter().any(|x| x.1.starts_with("regla:")), "apagada, la tecla queda libre");
    }
    #[test]
    fn el_mensaje_destacado_caduca() {
        let mut s = con(json!([]));
        s.destaca(&json!({ "user": { "id": "a", "nick": "Ana" }, "comment": "  hola  " })); assert_eq!(s.destacado()["comment"], "hola");
        s.extra["destaca"]["hasta"] = json!(5); assert!(s.destacado().is_null());
        s.destaca(&json!({ "user": { "nick": "Ana" }, "comment": "fijo", "seconds": 0 })); assert_eq!(s.destacado()["hasta"], 0); s.destaca(&json!({ "quita": true })); assert!(s.destacado().is_null());
    }
    #[test]
    fn votar_entre_modos() {
        let mut s = con(json!([]));
        s.modo_vota(&json!({ "cuantos": 3, "seconds": 30 })).unwrap(); let o = arr(&s.extra["poll"]["options"]).to_vec();
        assert_eq!(o.len(), 3); assert!(o.iter().all(|x| x["modo"].is_string()));
        assert!(s.modo_vota(&json!({ "modos": ["caja"] })).is_err()); s.modo_vota(&json!({ "modos": "caja, tntbox" })).unwrap(); assert_eq!(arr(&s.extra["poll"]["options"]).len(), 2);
    }
}
