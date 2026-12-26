//! Fidelidad: cuánto tiempo pasa cada persona en tus lives, a cuántos viene y quién más dona.
//! TikTok dice quién entra, pero no quién se va. Por eso el tiempo se cuenta de una señal a la siguiente (entrar, escribir, dar likes,
//! regalar…): si entre dos pasa más rato del permitido (features → fidelidad → callado), ese hueco no cuenta.
//! Va en config.json → points → tv: { t, s: { k, c, n }, m: { k, c, n } } = segundos en total, y segundos y lives de la semana y del mes.
//! Lo del live de ahora está en extra → tiempo.
use crate::features::group_es;
use crate::state::State;
use crate::util::*;
use serde_json::{json, Value};

/// Cada visita cuenta como mínimo un minuto.
const MINUTO: f64 = 60.0;
/// Quienes salen al pulsar «Probar»: no van a una lista que ve todo el live.
const PRUEBA: [&str; 9] = ["ana", "luis", "sofi", "carlos", "vale", "mateo", "dani", "luca", "tester"];

/// Segundos que suma una señal, según cuándo fue la anterior. Si vuelve a entrar, es que se había ido.
fn suma(antes: Option<i64>, t: i64, entra: bool, callado: f64) -> f64 {
    let Some(a) = antes else { return MINUTO };
    let paso = (t - a).max(0) as f64 / 1000.0;
    if !entra && paso <= callado { paso } else { paso.min(MINUTO) }
}
/// Suma en la cuenta de la semana y en la del mes; al empezar otra, vuelven a cero.
fn periodos(u: &mut Value, campo: &str, x: f64) {
    for (k, v) in [("s", semana()), ("m", mes())] {
        let p = &mut u["tv"][k];
        if p["k"] != json!(v) { *p = json!({ "k": v, "c": 0, "n": 0 }); }
        p[campo] = jn(n0(&p[campo]) + x);
    }
}
/// «3 h 20 min», «45 min».
pub fn rato(seg: f64) -> String {
    let m = (seg / 60.0).floor().max(0.0) as i64;
    match (m / 60, m % 60) { (0, m) => format!("{m} min"), (h, 0) => format!("{h} h"), (h, m) => format!("{h} h {m} min") }
}

impl State {
    fn en_live(&self, t: i64) -> bool { let e = &self.extra; n0(&e["vivoIni"]) > 0.0 && !truthy(&e["acabado"]) && t as f64 - n0(&e["vivoFin"]) < 45_000.0 }
    /// ¿Es tu propia cuenta?
    fn es_tuya(&self, id: &str) -> bool {
        let s = &self.cfg["settings"]; let llano = |x: &str| x.trim().trim_start_matches('@').to_lowercase().replace('_', "-");
        let (canal, quien) = match id.split_once(':') { Some((p, q)) => (so(&s[p]["channel"], ""), q), None => (so(&s["username"], ""), id) };
        !canal.is_empty() && llano(&canal) == llano(quien)
    }
    /// Alguien viene a un live al que aún no había venido.
    pub fn fiel_visita(&mut self, id: &str) { periodos(&mut self.cfg["points"][id], "n", 1.0); }
    /// Una señal de alguien durante el live.
    pub fn fiel_evento(&mut self, id: &str, ev: &Value, t: i64) {
        if truthy(&ev["prueba"]) || !self.en_live(t) || self.es_tuya(id) { return; }
        let antes = self.rt.vistos.get(id).copied();
        if antes.is_some_and(|a| t - a < 5_000) { return; }
        self.rt.vistos.insert(id.into(), t);
        let callado = clampf(nd(&self.cfg["features"]["fidelidad"]["callado"], 20.0), 1.0, 240.0) * 60.0;
        let x = suma(antes, t, ev["type"] == "join", callado).round();
        let e = ensure_obj(&mut self.extra, "tiempo"); e[id] = jn(n0(&e[id]) + x);
        let u = &mut self.cfg["points"][id];
        u["tv"]["t"] = jn(n0(&u["tv"]["t"]) + x); periodos(u, "c", x);
    }

    /// Quién pasa más tiempo, viene a más lives o dona más. `de` = live, semana, mes o siempre; `por` = tiempo, lives o coins.
    pub fn fieles(&self, de: &str, por: &str, busca: &str, n: usize) -> Value {
        let (sem, mes, dia) = (json!(semana()), json!(mes()), n0(&self.cfg["dias"]["n"]));
        let si = |p: &Value, k: &Value, c: &str| if p["k"] == *k { n0(&p[c]) } else { 0.0 };
        struct Fila<'a> { id: &'a String, u: &'a Value, tiempo: f64, lives: f64, coins: f64 }
        let mut l: Vec<Fila> = self.cfg["points"].as_object().map(|m| m.iter()
            .filter(|(id, u)| !(PRUEBA.contains(&id.as_str()) && so(&u["avatar"], "").is_empty()) && !self.es_tuya(id) && !self.is_blocked(&json!({ "id": id })))
            .map(|(id, u)| { let (tv, todos) = (&u["tv"], n0(&u["asis"]["n"])); let (tiempo, lives, coins) = match de {
                "live" => (n0(&self.extra["tiempo"][id]), todos, self.top_gifters.get(id).map_or(0.0, |x| n0(&x["coins"]))),
                "semana" => (si(&tv["s"], &sem, "c"), si(&tv["s"], &sem, "n"), si(&u["sem"], &sem, "c")),
                "mes" => (si(&tv["m"], &mes, "c"), si(&tv["m"], &mes, "n"), si(&u["mes"], &mes, "c")),
                _ => (n0(&tv["t"]), todos, n0(&u["coins"])),
            }; Fila { id, u, tiempo, lives, coins } })
            .filter(|f| f.tiempo > 0.0 || f.coins > 0.0 || (de != "live" && f.lives > 0.0)).collect()).unwrap_or_default();
        let resumen = json!({ "personas": l.len(), "vuelven": l.iter().filter(|f| n0(&f.u["asis"]["n"]) > 1.0).count(), "tiempo": jn(l.iter().map(|f| f.tiempo).sum()), "coins": jn(l.iter().map(|f| f.coins).sum()) });
        let v = |f: &Fila| match por { "coins" => f.coins, "lives" => f.lives, _ => f.tiempo };
        l.retain(|f| v(f) > 0.0);
        l.sort_by(|a, b| v(b).total_cmp(&v(a)).then(b.tiempo.total_cmp(&a.tiempo)).then(b.lives.total_cmp(&a.lives)).then(b.coins.total_cmp(&a.coins)));
        let q = busca.trim().trim_start_matches('@').to_lowercase();
        let hay: Vec<(usize, &Fila)> = l.iter().enumerate().filter(|(_, f)| q.is_empty() || f.id.to_lowercase().contains(&q) || js(&f.u["nick"]).to_lowercase().contains(&q)).collect();
        let list: Vec<Value> = hay.iter().take(n).map(|(i, f)| { let a = &f.u["asis"]; json!({ "puesto": i + 1, "id": f.id, "nick": f.u["nick"], "avatar": f.u["avatar"], "platform": f.id.split_once(':').map_or("tiktok", |x| x.0),
            "tiempo": jn(f.tiempo), "lives": jn(f.lives), "coins": jn(f.coins), "racha": if n0(&a["u"]) >= dia - 1.0 { a["r"].clone() } else { json!(0) }, "visto": f.u["lastSeen"] }) }).collect();
        json!({ "list": list, "total": hay.len(), "resumen": resumen })
    }
    /// Lo que contesta !horas.
    pub fn fiel_dice(&self, id: &str) -> Value {
        let u = &self.cfg["points"][id]; let (t, n) = (n0(&u["tv"]["t"]), n0(&u["asis"]["n"]).max(1.0));
        let puesto = 1 + self.cfg["points"].as_object().map_or(0, |m| m.values().filter(|x| n0(&x["tv"]["t"]) > t).count());
        json!({ "tiempo": rato(t), "lives": if n == 1.0 { "1 live".into() } else { format!("{} lives", group_es(n)) }, "rank": puesto })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    const M: i64 = 60_000;
    fn st() -> State { let mut s = crate::state::nuevo(crate::store::defaults()); s.stats = crate::engine::cero(); s.pausa = false; s }
    fn ev(tipo: &str, id: &str) -> Value { json!({ "type": tipo, "user": { "id": id, "nick": id, "avatar": "" }, "comment": "hola", "likes": 1, "gift": { "id": "1", "name": "Rosa", "coins": 5, "count": 1 } }) }
    fn seg(s: &State, id: &str) -> f64 { n0(&s.cfg["points"][id]["tv"]["t"]) }

    #[test]
    fn solo_cuenta_el_rato_con_senales() {
        assert_eq!(suma(None, 0, true, 1200.0), 60.0, "una visita, un minuto");
        assert_eq!(suma(Some(0), 15 * M, false, 1200.0), 900.0, "sigue ahí");
        assert_eq!(suma(Some(0), 30 * M, false, 1200.0), 60.0, "demasiado rato sin saber nada");
        assert_eq!(suma(Some(0), 15 * M, true, 1200.0), 60.0, "volvió a entrar: se había ido");
        assert_eq!(suma(Some(0), 20_000, true, 1200.0), 20.0);
        assert_eq!((rato(30.0), rato(2700.0), rato(7200.0), rato(12_000.0)), ("0 min".into(), "45 min".into(), "2 h".into(), "3 h 20 min".into()));
    }
    #[tokio::test]
    async fn tiempo_por_persona_y_periodo() {
        let mut s = st(); let t = now_ms(); s.cfg["settings"]["username"] = json!("@Mi_Canal");
        for id in ["rosa", "leo", "mi-canal"] { s.touch(&ev("chat", id)["user"]); }
        s.fiel_evento("rosa", &ev("join", "rosa"), t); assert_eq!(seg(&s, "rosa"), 0.0, "sin live no cuenta");
        s.extra["vivoIni"] = json!(t); s.extra["vivoFin"] = json!(t + 40 * M);
        s.fiel_evento("rosa", &ev("join", "rosa"), t); s.fiel_evento("rosa", &ev("like", "rosa"), t + 2_000); s.fiel_evento("rosa", &ev("like", "rosa"), t + 10 * M);
        s.fiel_evento("leo", &ev("chat", "leo"), t); s.fiel_evento("mi-canal", &ev("chat", "mi-canal"), t);
        let mut p = ev("chat", "leo"); p["prueba"] = json!(true); s.fiel_evento("leo", &p, t + 5 * M);
        assert_eq!((seg(&s, "rosa"), seg(&s, "leo"), seg(&s, "mi-canal")), (660.0, 60.0, 0.0));
        for de in ["live", "semana", "mes", "siempre"] { let l = s.fieles(de, "tiempo", "", 30); assert_eq!((l["list"][0]["id"].as_str(), n0(&l["list"][0]["tiempo"]), l["total"].as_u64()), (Some("rosa"), 660.0, Some(2)), "{de}"); }
        s.cfg["points"]["rosa"]["tv"]["s"]["k"] = json!("1999-W01"); assert_eq!(s.fieles("semana", "tiempo", "", 30)["total"], 1, "semana nueva");
        assert_eq!(s.fieles("siempre", "tiempo", "LEO", 30)["list"][0]["puesto"], 2, "al buscar se ve su puesto de verdad");
        assert_eq!(s.fiel_dice("rosa"), json!({ "tiempo": "11 min", "lives": "1 live", "rank": 1 }));
        s.extra["acabado"] = json!(true); s.fiel_evento("leo", &ev("chat", "leo"), t + 12 * M); assert_eq!(seg(&s, "leo"), 60.0, "live terminado");
        s.live_vuelve(); s.fiel_evento("leo", &ev("chat", "leo"), now_ms() + 13 * M); assert_eq!(seg(&s, "leo"), 60.0, "sin noticias del live no cuenta");
        s.reset_session(); assert!(s.rt.vistos.is_empty()); s.extra = json!({}); s.live_vuelve(); s.fiel_evento("leo", &ev("chat", "leo"), now_ms()); assert_eq!(seg(&s, "leo"), 120.0, "tras empezar de cero, al volver al mismo live cuenta");
    }
    #[tokio::test]
    async fn donadores_y_lives() {
        let mut s = st(); s.cfg["dias"] = json!({ "n": 3, "d": "x" });
        for id in ["rosa", "leo", "leo", "ana"] { s.handle(&ev("gift", id)); }
        s.cfg["dias"]["n"] = json!(4); s.handle(&ev("chat", "rosa"));
        let c = s.fieles("siempre", "coins", "", 30); assert_eq!((c["list"][0]["id"].as_str(), n0(&c["list"][0]["coins"]), c["total"].as_u64()), (Some("leo"), 10.0, Some(2)), "las pruebas no salen");
        let l = s.fieles("mes", "lives", "", 1); assert_eq!((l["list"][0]["id"].as_str(), n0(&l["list"][0]["lives"]), l["total"].as_u64()), (Some("rosa"), 2.0, Some(2))); assert_eq!(l["resumen"]["vuelven"], 1); assert_eq!(l["list"][0]["racha"], 2);
        s.cfg["settings"]["blocked"] = json!(["leo"]); assert_eq!(s.fieles("live", "coins", "", 30)["total"], 1, "un bloqueado no sale");
    }
}
