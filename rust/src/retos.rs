//! Pausa general, reglas en cadena, retos por metas, clips de OBS y aviso cuando el live se queda sin gente.
use crate::state::{broadcast, log, State, ST};
use crate::util::*;
use serde_json::{json, Value};
use std::time::Duration;

/// Lo que puede esperar en la cola mientras todo está en pausa.
pub const ESPERA_MAX: usize = 500;

impl State {
    // ===================== pausa general =====================
    /// Para (o reanuda) de golpe acciones, sonidos y voz. Los eventos se siguen contando.
    pub fn pausa_op(&mut self, on: Option<bool>) -> bool {
        let on = on.unwrap_or(!self.pausa);
        if on == self.pausa { return on; }
        self.pausa = on;
        if on {
            crate::system::calla_todo();
            crate::agents::calla();
            log("⏸ Todo en pausa: acciones, sonidos y voz");
        } else {
            if js(&self.cfg["features"]["pausa"]["alSeguir"]) == "olvida" { let n = self.clear_queue(); if n > 0 { log(format!("Se olvidaron {n} acciones que esperaban")); } }
            log("▶ Todo sigue en marcha");
            self.drain();
        }
        broadcast(self.pausa_vista());
        on
    }
    pub fn pausa_vista(&self) -> Value { json!({ "kind": "pausa", "on": self.pausa, "espera": self.queue.len() }) }

    // ===================== reglas en cadena =====================
    /// Varios regalos distintos dentro de un tiempo lanzan una regla especial.
    pub fn cadena_regalo(&mut self, ev: &Value) {
        let lista = arr(&self.cfg["features"]["cadenas"]).to_vec();
        let t = now_ms();
        for c in &lista {
            let regalos = arr(&c["gifts"]);
            if c["enabled"] == json!(false) || regalos.len() < 2 { continue; }
            let tocan: Vec<usize> = regalos.iter().enumerate().filter(|(_, g)| truthy(&g["gift"]) && self.gift_matches(&g["gift"], &g["giftCoins"], &ev["gift"])).map(|(i, _)| i).collect();
            if tocan.is_empty() { continue; }
            let id = js(&c["id"]);
            let quien = if truthy(&c["same"]) { js(&ev["user"]["id"]) } else { "*".into() };
            let limite = t - (clampf(nd(&c["seconds"], 60.0), 5.0, 3600.0) * 1000.0) as i64;
            let m = self.rt.cadenas.entry(format!("{id}|{quien}")).or_default();
            m.retain(|_, x| *x > limite);
            for i in tocan { m.insert(i, t); }
            let van = m.len(); let faltan = regalos.len() - van;
            if faltan > 0 { broadcast(json!({ "kind": "cadena", "id": id, "name": c["name"], "van": van, "de": regalos.len(), "user": ev["user"] })); continue; }
            m.clear();
            let nombre = so(&c["name"], "Cadena");
            log(format!("Cadena completa: {nombre} ({})", js(&ev["user"]["nick"])));
            broadcast(json!({ "kind": "cadena", "id": id, "name": nombre, "van": van, "de": regalos.len(), "hecha": true, "user": ev["user"] }));
            if c["aviso"] != json!(false) { broadcast(json!({ "kind": "alert", "alert": { "title": "¡CADENA COMPLETA!", "text": nombre, "image": ev["gift"]["image"], "duration": 5, "style": "gift" } })); }
            if truthy(&c["rule"]) { self.run_rule(&c["rule"], Some(ev.clone())); }
        }
        if self.rt.cadenas.len() > 3000 { self.rt.cadenas.retain(|_, m| m.values().any(|x| t - *x < 600_000)); }
    }

    // ===================== retos («a las 5.000 monedas hago…») =====================
    fn reto_valor(&self, metrica: &str) -> f64 {
        match metrica { "viewers" => n0(&self.stats["peakViewers"]), "points" => self.session_earned, m => n0(&self.stats[m]) }
    }
    pub fn retos_vista(&self) -> Value {
        let l: Vec<Value> = arr(&self.cfg["features"]["retos"]).iter().filter(|r| r["on"] != json!(false) && truthy(&r["text"])).map(|r| {
            let e = &self.extra["retos"][js(&r["id"])];
            json!({ "id": r["id"], "text": r["text"], "metric": r["metric"], "target": r["target"], "valor": jn(self.reto_valor(&so(&r["metric"], "coins"))), "listo": truthy(&e["t"]), "hecho": truthy(&e["hecho"]) })
        }).collect();
        json!({ "kind": "retos", "retos": l })
    }
    /// Se llama cada vez que cambian los contadores.
    pub fn retos_mira(&mut self) {
        if arr(&self.cfg["features"]["retos"]).is_empty() { return; }
        let nuevos: Vec<Value> = arr(&self.cfg["features"]["retos"]).iter().filter(|r| {
            r["on"] != json!(false) && truthy(&r["text"]) && n0(&r["target"]) > 0.0 && !truthy(&self.extra["retos"][js(&r["id"])]["t"])
                && self.reto_valor(&so(&r["metric"], "coins")) >= n0(&r["target"])
        }).cloned().collect();
        if nuevos.is_empty() { return; }
        for r in &nuevos { ensure_obj(&mut self.extra, "retos")[js(&r["id"])] = json!({ "t": now_ms() }); }
        for r in nuevos {
            log(format!("Reto desbloqueado: {}", js(&r["text"])));
            broadcast(json!({ "kind": "alert", "alert": { "title": "¡RETO DESBLOQUEADO!", "text": r["text"], "duration": 6, "style": "gold" } }));
            if truthy(&r["rule"]) { self.run_rule(&r["rule"], None); }
        }
        broadcast(self.retos_vista());
    }
    pub fn reto_op(&mut self, id: &str, op: &str) -> anyhow::Result<Value> {
        if !arr(&self.cfg["features"]["retos"]).iter().any(|r| js(&r["id"]) == id) { anyhow::bail!("Ese reto ya no existe"); }
        let r = ensure_obj(&mut self.extra, "retos");
        match op {
            "hecho" => r[id] = json!({ "t": if truthy(&r[id]["t"]) { r[id]["t"].clone() } else { json!(now_ms()) }, "hecho": true }),
            "pendiente" => { if let Some(m) = r.as_object_mut() { m.remove(id); } }
            _ => anyhow::bail!("Orden desconocida"),
        }
        crate::sesion::toca();
        let v = self.retos_vista(); broadcast(v.clone()); Ok(v)
    }

    // ===================== clips =====================
    /// Un regalo grande guarda en OBS los últimos segundos.
    pub fn clip_regalo(&mut self, ev: &Value) {
        let c = &self.cfg["features"]["clip"];
        let monedas = n0(&ev["gift"]["coins"]) * n0(&ev["gift"]["count"]);
        if !truthy(&c["enabled"]) || monedas < nd(&c["minCoins"], 1000.0) { return; }
        self.clip(&format!("{}× {}", js(&ev["gift"]["count"]), js(&ev["gift"]["name"])), &ev["user"]);
    }
    /// Guarda el momento. Si acaba de guardarse otro, no hace nada (los segundos se repetirían).
    pub fn clip(&mut self, motivo: &str, user: &Value) -> bool {
        let c = self.cfg["features"]["clip"].clone();
        let t = now_ms();
        if t - self.rt.clip < (nd(&c["cooldown"], 30.0).max(5.0) * 1000.0) as i64 { return false; }
        self.rt.clip = t;
        let (obs, motivo, user) = (self.cfg["settings"]["obs"].clone(), motivo.to_string(), user.clone());
        tokio::spawn(async move {
            if !truthy(&obs["enabled"]) { log("Clip: activa OBS en Ajustes para poder guardar momentos"); return; }
            match crate::obs::clip(&obs, clampf(n0(&c["espera"]), 0.0, 20.0)).await {
                Ok(Some(ruta)) => ST.lock().clip_listo(&motivo, &user, &ruta, c["aviso"] != json!(false)),
                Ok(None) => { ST.lock().rt.clip = 0; log("Clip: el búfer de repetición de OBS estaba apagado. Ya está encendido: el próximo momento sí se guarda."); }
                Err(e) => { ST.lock().rt.clip = 0; log(format!("✖ Clip: {e}")); }
            }
        });
        true
    }
    fn clip_listo(&mut self, motivo: &str, user: &Value, ruta: &str, aviso: bool) {
        let archivo = ruta.rsplit(['/', '\\']).next().unwrap_or("").to_string();
        let clip = json!({ "t": now_ms(), "motivo": motivo, "nick": user["nick"], "ruta": ruta, "archivo": archivo });
        let l = ensure_arr(&mut self.extra, "clips"); l.push(clip.clone());
        if l.len() > 60 { l.remove(0); }
        crate::sesion::toca();
        log(format!("Momento guardado: {}", if archivo.is_empty() { motivo } else { &archivo }));
        broadcast(json!({ "kind": "clip", "clip": clip, "aviso": aviso }));
    }

    // ===================== el live se queda sin gente =====================
    /// Cada 10 s: compara lo que hay ahora con lo mejor de los últimos 10 minutos.
    pub fn animo_mira(&mut self) {
        let c = &self.cfg["features"]["animo"];
        if !truthy(&c["enabled"]) || !crate::sesion::en_vivo() { return; }
        let t = now_ms();
        if t - self.rt.animo < (nd(&c["espera"], 10.0).max(3.0) * 60_000.0) as i64 { return; }
        let Some((antes, ahora)) = baja(&crate::vivo::puntos(), t, nd(&c["minimo"], 20.0), nd(&c["baja"], 35.0)) else { return };
        self.rt.animo = t;
        let idea = self.idea();
        log(format!("Bajaron los espectadores: de {antes} a {ahora}. Idea: {}", js(&idea["text"])));
        broadcast(json!({ "kind": "animo", "antes": antes, "ahora": ahora, "idea": idea }));
    }
    /// Una idea que se puede hacer ya con lo que hay configurado, sin repetir la última.
    pub fn idea(&mut self) -> Value {
        let mut l = vec![
            json!({ "id": "sprint", "text": "Lanza un sprint de likes: 30 segundos para llegar a la meta", "btn": "Lanzar sprint" }),
            json!({ "id": "lluvia", "text": "Suelta una lluvia de puntos para que todos escriban", "btn": "Soltar puntos" }),
            json!({ "id": "bonus", "text": "Pon puntos dobles durante 5 minutos", "btn": "Puntos dobles" }),
            json!({ "id": "trivia", "text": "Haz una pregunta con premio en el chat", "btn": "Lanzar pregunta" }),
            json!({ "id": "ahorcado", "text": "Juega un ahorcado con el chat", "btn": "Empezar ahorcado" }),
        ];
        if arr(&self.cfg["features"]["polls"]).iter().any(|p| arr(&p["options"]).len() >= 2) { l.push(json!({ "id": "encuesta", "text": "Pregunta al chat qué hacer ahora con una encuesta", "btn": "Lanzar encuesta" })); }
        l.retain(|x| js(&x["id"]) != self.rt.idea);
        let x = l[rand_idx(l.len())].clone();
        self.rt.idea = js(&x["id"]);
        x
    }
    pub fn idea_haz(&mut self, id: &str) -> anyhow::Result<()> {
        match id {
            "sprint" => { let f = self.cfg["features"]["frenzy"].clone(); let meta = (n0(&self.stats["viewers"]) * 25.0).max(300.0).min(nd(&f["target"], 5000.0)); self.frenzy_start(meta, nd(&f["seconds"], 30.0), &f["rule"]); }
            "lluvia" => { self.start_drop(&json!({})); }
            "bonus" => self.bonus_start(2.0, 300.0),
            "trivia" | "ahorcado" | "numero" => self.juego_empieza(id)?,
            "encuesta" => { let p = arr(&self.cfg["features"]["polls"]).iter().find(|p| arr(&p["options"]).len() >= 2).cloned(); match p { Some(p) => self.poll_start(&p)?, None => anyhow::bail!("Guarda antes una encuesta en Dinámicas") } }
            _ => anyhow::bail!("Idea desconocida"),
        }
        Ok(())
    }
}

/// ¿Ha bajado mucho la gente? Devuelve (lo mejor de los últimos 10 min, lo de ahora).
fn baja(puntos: &[(i64, f64)], t: i64, minimo: f64, porcentaje: f64) -> Option<(i64, i64)> {
    let cerca: Vec<f64> = puntos.iter().filter(|(x, _)| t - x <= 90_000).map(|x| x.1).collect();
    if cerca.len() < 2 { return None; }
    let ahora = cerca.iter().sum::<f64>() / cerca.len() as f64;
    let antes = puntos.iter().filter(|(x, _)| t - x <= 600_000 && t - x > 90_000).map(|x| x.1).fold(0.0, f64::max);
    if antes < minimo || ahora > antes * (1.0 - clampf(porcentaje, 10.0, 90.0) / 100.0) { return None; }
    Some((antes.round() as i64, ahora.round() as i64))
}

/// Mientras todo está en pausa, espera (para las acciones que ya habían empezado).
pub async fn aguarda() { while ST.lock().pausa { tokio::time::sleep(Duration::from_millis(200)).await; } }

/// El búfer de repetición tiene que estar en marcha antes del momento: se enciende al estar en directo.
pub fn start() {
    tokio::spawn(async {
        loop {
            tokio::time::sleep(Duration::from_secs(45)).await;
            let (on, obs) = { let st = ST.lock(); (truthy(&st.cfg["features"]["clip"]["enabled"]), st.cfg["settings"]["obs"].clone()) };
            if on && truthy(&obs["enabled"]) && crate::sesion::en_vivo() { let _ = crate::obs::bufer(&obs).await; }
        }
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn st() -> State { crate::state::nuevo(crate::store::defaults()) }
    fn regalo(uid: &str, id: &str, nombre: &str, monedas: i64, n: i64) -> Value { json!({ "type": "gift", "user": { "id": uid, "nick": uid, "avatar": "" }, "gift": { "id": id, "name": nombre, "coins": monedas, "count": n } }) }

    #[tokio::test]
    async fn la_cadena_pide_los_tres_regalos() {
        let mut s = st();
        s.cfg["profiles"] = json!([{ "id": "p", "rules": [{ "id": "r1", "name": "Premio", "enabled": true, "trigger": { "type": "none" }, "actions": [{ "type": "wait", "ms": 1 }, { "type": "wait", "ms": 1 }] }] }]);
        s.cfg["features"]["cadenas"] = json!([{ "id": "c", "name": "Trío", "gifts": [{ "gift": "A" }, { "gift": "B" }, { "gift": "C" }], "seconds": 60, "same": true, "rule": "r1" }]);
        s.pausa = true; // para poder mirar la cola
        for x in ["A", "A", "B"] { s.cadena_regalo(&regalo("ana", x, x, 1, 1)); }
        s.cadena_regalo(&regalo("luis", "C", "C", 1, 1));
        assert_eq!(s.queue.len(), 0, "el tercero lo mandó otra persona");
        s.cadena_regalo(&regalo("ana", "C", "C", 1, 1));
        assert_eq!(s.queue.len(), 2);
        s.cadena_regalo(&regalo("ana", "C", "C", 1, 1));
        assert_eq!(s.queue.len(), 2, "vuelve a empezar de cero");
        s.cfg["features"]["cadenas"][0]["same"] = json!(false);
        for (u, x) in [("ana", "A"), ("luis", "B"), ("sol", "C")] { s.cadena_regalo(&regalo(u, x, x, 1, 1)); }
        assert_eq!(s.queue.len(), 4, "entre todos");
    }

    #[tokio::test]
    async fn los_retos_se_desbloquean_una_vez() {
        let mut s = st();
        s.stats = crate::engine::cero();
        s.cfg["features"]["retos"] = json!([{ "id": "a", "metric": "coins", "target": 100, "text": "Bailo" }, { "id": "b", "metric": "likes", "target": 50, "text": "Canto" }]);
        s.stats["coins"] = json!(99); s.retos_mira();
        assert!(!truthy(&s.extra["retos"]["a"]["t"]));
        s.stats["coins"] = json!(150); s.retos_mira();
        let t = s.extra["retos"]["a"]["t"].clone(); assert!(truthy(&t));
        s.retos_mira(); assert_eq!(s.extra["retos"]["a"]["t"], t);
        assert!(!truthy(&s.extra["retos"]["b"]["t"]));
        s.reto_op("a", "hecho").unwrap(); assert_eq!(s.retos_vista()["retos"][0]["hecho"], true);
        assert!(s.reto_op("zz", "hecho").is_err());
    }

    #[test]
    fn avisa_solo_si_baja_de_verdad() {
        let t = 10_000_000; let p = |min: i64, v: f64| (t - min * 60_000, v);
        assert_eq!(baja(&[p(8, 100.0), p(5, 90.0), p(1, 50.0), p(0, 50.0)], t, 20.0, 35.0), Some((100, 50)));
        assert_eq!(baja(&[p(8, 100.0), p(5, 90.0), p(1, 80.0), p(0, 82.0)], t, 20.0, 35.0), None);
        assert_eq!(baja(&[p(8, 10.0), p(1, 2.0), p(0, 2.0)], t, 20.0, 35.0), None, "con poca gente no avisa");
        assert_eq!(baja(&[p(30, 500.0), p(1, 50.0), p(0, 50.0)], t, 20.0, 35.0), None, "lo de hace media hora no cuenta");
        assert_eq!(baja(&[], t, 20.0, 35.0), None);
    }

    #[tokio::test]
    async fn en_pausa_las_acciones_esperan() {
        let mut s = st();
        let r = json!({ "id": "r", "name": "x", "enabled": true, "trigger": { "type": "gift" }, "actions": [{ "type": "wait", "ms": 1 }] });
        s.pausa = true;
        s.fire(&r, &regalo("ana", "1", "A", 1, 1), 3);
        assert_eq!(s.queue.len(), 3); assert!(!s.running);
        s.fire(&r, &regalo("ana", "1", "A", 1, 1), 900);
        assert_eq!(s.queue.len(), ESPERA_MAX);
        s.cfg["features"]["pausa"]["alSeguir"] = json!("olvida");
        s.pausa_op(Some(false)); assert_eq!(s.queue.len(), 0);
    }
}
