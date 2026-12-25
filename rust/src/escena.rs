//! Overlays con vida propia: jefe final, mascota, carrera de avatares, mapa por descubrir, muro de donadores y créditos.
//! El estado está aquí para que siga igual aunque OBS recargue la fuente o se abra en dos sitios.
use crate::overlays::is_open;
use crate::state::{broadcast, log, State};
use crate::store;
use crate::util::*;
use serde_json::{json, Map, Value};

/// Lo que tarda en salir el siguiente jefe, mapa o carrera.
const DESCANSO: i64 = 10_000;
/// Etapas de la mascota: desde qué nivel y cómo se llama.
const ETAPAS: [(i64, &str); 5] = [(1, "Huevo"), (3, "Bebé"), (7, "Joven"), (13, "Adulto"), (21, "Legendario")];

fn quien(u: &Value) -> Value { json!({ "id": u["id"], "nick": u["nick"], "avatar": u["avatar"] }) }
fn mejores(v: &Value, k: &str, n: usize) -> Vec<Value> {
    let mut l: Vec<Value> = v.as_object().map(|m| m.iter().map(|(id, x)| spread(x, json!({ "id": id }))).collect()).unwrap_or_default();
    l.sort_by(|a, b| n0(&b[k]).total_cmp(&n0(&a[k]))); l.truncate(n); l
}
/// Nivel de la mascota, lo que lleva y lo que falta para el siguiente.
fn nivel(xp: f64) -> (i64, f64, f64) {
    let (mut n, mut pide, mut resta) = (1, 100.0, xp.max(0.0));
    while resta >= pide && n < 99 { resta -= pide; n += 1; pide = (pide * 1.25).round(); }
    (n, resta, pide)
}

impl State {
    /// Con cada evento, después de sumar puntos.
    pub fn escena_evento(&mut self, ev: &Value) {
        let t = js(&ev["type"]); let u = quien(&ev["user"]); let uid = js(&u["id"]);
        let monedas = n0(&ev["gift"]["coins"]) * n0(&ev["gift"]["count"]); let likes = n0(&ev["likes"]);
        self.mascota_come(&t, monedas, likes, &u, &ev["gift"]);
        if !matches!(t.as_str(), "gift" | "like") { return; }
        if is_open("jefe.html") {
            let por = nd(&self.cfg["features"]["jefe"]["likes"], 50.0).max(1.0);
            if t == "gift" { self.jefe_golpe(&uid, &u, monedas, true, &ev["gift"]); } else { self.jefe_golpe(&uid, &u, likes / por, false, &Value::Null); }
        }
        if is_open("carrera.html") { let c = nd(&self.cfg["features"]["carrera"]["monedas"], 10.0).max(0.0); self.carrera_empuja(&uid, &u, if t == "gift" { monedas * c } else { likes }); }
        if t == "gift" && is_open("mapa.html") { self.mapa_descubre(&u, monedas); }
    }
    /// Cada segundo: manda lo que cambió con los likes y saca lo siguiente.
    pub fn escena_tick(&mut self) {
        let t = now_ms() as f64;
        let toca = |x: &Value| n0(&x["cayo"]) > 0.0 && t - n0(&x["cayo"]) >= DESCANSO as f64;
        if toca(&self.extra["jefe"]) { let n = n0(&self.extra["jefe"]["nivel"]) as i64 + 1; self.jefe_nuevo(n); }
        if toca(&self.extra["carrera"]) { self.extra["carrera"] = Value::Null; self.rt.escena.insert("carrera"); }
        if toca(&self.extra["mapa"]) { let n = n0(&self.extra["mapa"]["n"]) as i64 + 1; self.mapa_nuevo(n); }
        for k in std::mem::take(&mut self.rt.escena) { let v = self.escena_vista(k); if !v.is_null() { broadcast(v); } }
    }
    pub fn escena_vista(&self, que: &str) -> Value {
        let e = &self.extra; let f = &self.cfg["features"];
        match que {
            "jefe" => { let j = &e["jefe"]; json!({ "kind": "jefe", "jefe": { "nombre": f["jefe"]["nombre"], "nivel": nd(&j["nivel"], 1.0), "vida": jn(if j.is_object() { n0(&j["vida"]).ceil() } else { self.jefe_vida(1) }), "max": jn(if j.is_object() { n0(&j["max"]) } else { self.jefe_vida(1) }), "top": mejores(&j["top"], "d", 3), "cayo": j["cayo"], "ultimo": j["ultimo"] } }) }
            "mascota" => {
                let (n, lleva, pide) = nivel(n0(&self.cfg["mascota"]["xp"]));
                let etapa = ETAPAS.iter().rposition(|x| n >= x.0).unwrap_or(0);
                json!({ "kind": "mascota", "mascota": { "nombre": f["mascota"]["nombre"], "especie": f["mascota"]["especie"], "nivel": n, "lleva": jn(lleva.floor()), "pide": jn(pide), "etapa": etapa, "etapaNombre": ETAPAS[etapa].1 } })
            }
            "carrera" => { let c = &e["carrera"]; json!({ "kind": "carrera", "carrera": { "meta": jn(nd(&f["carrera"]["meta"], 500.0)), "c": mejores(&c["c"], "n", 6), "ganador": c["ganador"], "cayo": c["cayo"], "cuantos": c["c"].as_object().map_or(0, |m| m.len()) } }) }
            "mapa" => { let m = &e["mapa"]; json!({ "kind": "mapa", "mapa": { "semilla": nd(&m["semilla"], 7.0), "n": nd(&m["n"], 1.0), "c": jn(n0(&m["c"])), "pide": jn(nd(&f["mapa"]["monedas"], 3000.0)), "ultimo": m["ultimo"], "cayo": m["cayo"] } }) }
            "muro" => {
                let vivo: Value = Value::Object(self.top_gifters.clone());
                let mut todos: Vec<(&String, &Value)> = self.cfg["points"].as_object().map(|m| m.iter().filter(|(_, u)| n0(&u["coins"]) > 0.0).collect()).unwrap_or_default();
                todos.sort_by(|a, b| n0(&b.1["coins"]).total_cmp(&n0(&a.1["coins"]))); todos.truncate(80);
                json!({ "kind": "muro", "live": mejores(&vivo, "coins", 80).iter().map(|u| json!({ "id": u["id"], "nick": u["nick"], "avatar": u["avatar"], "coins": u["coins"] })).collect::<Vec<_>>(),
                    "siempre": todos.into_iter().map(|(id, u)| json!({ "id": id, "nick": u["nick"], "avatar": u["avatar"], "coins": u["coins"] })).collect::<Vec<_>>() })
            }
            "creditos" => self.creditos(),
            _ => Value::Null,
        }
    }
    pub fn escena_op(&mut self, que: &str, v: &Value) -> anyhow::Result<Value> {
        match (que, js(&v["op"]).as_str()) {
            ("jefe", "reinicia") => self.jefe_nuevo(1),
            ("carrera", "reinicia") => { self.extra["carrera"] = Value::Null; self.rt.escena.insert("carrera"); }
            ("mapa", "reinicia") => self.mapa_nuevo(1),
            ("mascota", "reinicia") => { self.cfg["mascota"] = json!({ "xp": 0 }); store::save(); self.rt.escena.insert("mascota"); }
            ("creditos", "lanza") => { let c = self.creditos(); broadcast(spread(&c, json!({ "lanza": true }))); return Ok(c); }
            _ => anyhow::bail!("Orden desconocida"),
        }
        crate::sesion::toca();
        Ok(self.escena_vista(que))
    }

    // ===================== jefe final =====================
    fn jefe_vida(&self, n: i64) -> f64 {
        let c = &self.cfg["features"]["jefe"];
        (nd(&c["vida"], 1000.0).max(10.0) * (1.0 + clampf(n0(&c["sube"]), 0.0, 300.0) / 100.0).powi((n - 1).clamp(0, 60) as i32)).round().min(1e9)
    }
    fn jefe_nuevo(&mut self, n: i64) { let v = self.jefe_vida(n); self.extra["jefe"] = json!({ "nivel": n, "vida": jn(v), "max": jn(v), "top": {}, "cayo": null }); self.rt.escena.insert("jefe"); }
    fn jefe_golpe(&mut self, uid: &str, u: &Value, d: f64, ya: bool, gift: &Value) {
        if d <= 0.0 { return; }
        if !self.extra["jefe"].is_object() { self.jefe_nuevo(1); }
        let j = &mut self.extra["jefe"];
        if n0(&j["cayo"]) > 0.0 { return; }
        j["vida"] = jn((n0(&j["vida"]) - d).max(0.0));
        let top = ensure_obj(j, "top"); let antes = n0(&top[uid]["d"]); top[uid] = json!({ "nick": u["nick"], "avatar": u["avatar"], "d": jn(((antes + d) * 100.0).round() / 100.0) });
        if n0(&j["vida"]) > 0.0 {
            if ya { let v = self.escena_vista("jefe"); broadcast(spread(&v, json!({ "golpe": { "user": u, "d": jn(d), "image": gift["image"] } }))); } else { self.rt.escena.insert("jefe"); }
            return;
        }
        j["cayo"] = json!(now_ms()); j["ultimo"] = u.clone();
        let (n, nombre, c) = (n0(&j["nivel"]), js(&self.cfg["features"]["jefe"]["nombre"]), self.cfg["features"]["jefe"].clone());
        log(format!("{nombre} (nivel {n}) derrotado por {}", js(&u["nick"])));
        let v = self.escena_vista("jefe"); broadcast(spread(&v, json!({ "golpe": { "user": u, "d": jn(d), "image": gift["image"] } })));
        if n0(&c["puntos"]) > 0.0 { for x in mejores(&self.extra["jefe"]["top"], "d", 3) { self.add_points(&x, n0(&c["puntos"]), "jefe derrotado", 0.0, 0.0, false); } }
        if truthy(&c["rule"]) { self.run_rule(&c["rule"], Some(json!({ "type": "system", "user": u }))); }
    }

    // ===================== mascota =====================
    fn mascota_come(&mut self, t: &str, monedas: f64, likes: f64, u: &Value, gift: &Value) {
        let xp = match t { "gift" => monedas, "like" => likes / 20.0, "follow" => 10.0, "share" => 5.0, "subscribe" => 50.0, _ => return };
        if xp <= 0.0 { return; }
        let antes = n0(&self.cfg["mascota"]["xp"]);
        ensure_obj(&mut self.cfg, "mascota")["xp"] = jn(((antes + xp) * 100.0).round() / 100.0);
        store::save();
        if !is_open("mascota.html") { return; }
        if t == "like" { self.rt.escena.insert("mascota"); return; }
        let sube = nivel(antes + xp).0 > nivel(antes).0;
        let v = self.escena_vista("mascota"); broadcast(spread(&v, json!({ "come": { "tipo": t, "user": u, "image": gift["image"], "xp": jn(xp), "sube": sube } })));
    }

    // ===================== carrera de avatares =====================
    fn carrera_empuja(&mut self, uid: &str, u: &Value, n: f64) {
        if n <= 0.0 { return; }
        let c = self.cfg["features"]["carrera"].clone(); let meta = nd(&c["meta"], 500.0).max(10.0);
        let k = ensure_obj(&mut self.extra, "carrera");
        if n0(&k["cayo"]) > 0.0 { return; }
        let l = ensure_obj(k, "c"); if l.get(uid).is_none() && l.as_object().map_or(0, |m| m.len()) >= 400 { return; }
        let v = n0(&l[uid]["n"]) + n; l[uid] = json!({ "nick": u["nick"], "avatar": u["avatar"], "n": jn(v.min(meta)) });
        self.rt.escena.insert("carrera");
        if v < meta { return; }
        k["ganador"] = u.clone(); k["cayo"] = json!(now_ms());
        log(format!("Carrera: gana {}", js(&u["nick"])));
        if n0(&c["premio"]) > 0.0 { self.add_points(u, n0(&c["premio"]), "ganó la carrera", 0.0, 0.0, false); }
        if truthy(&c["rule"]) { self.run_rule(&c["rule"], Some(json!({ "type": "system", "user": u }))); }
    }

    // ===================== mapa por descubrir =====================
    fn mapa_nuevo(&mut self, n: i64) { self.extra["mapa"] = json!({ "semilla": 1 + rand_idx(999_999), "n": n, "c": 0, "cayo": null, "ultimo": null }); self.rt.escena.insert("mapa"); }
    fn mapa_descubre(&mut self, u: &Value, monedas: f64) {
        if monedas <= 0.0 { return; }
        if !self.extra["mapa"].is_object() { self.mapa_nuevo(1); }
        let c = self.cfg["features"]["mapa"].clone(); let pide = nd(&c["monedas"], 3000.0).max(10.0);
        let m = &mut self.extra["mapa"];
        if n0(&m["cayo"]) > 0.0 { return; }
        m["c"] = jn((n0(&m["c"]) + monedas).min(pide)); m["ultimo"] = u.clone();
        let lleno = n0(&m["c"]) >= pide; if lleno { m["cayo"] = json!(now_ms()); }
        broadcast(self.escena_vista("mapa"));
        if lleno { log("Mapa descubierto entero"); if truthy(&c["rule"]) { self.run_rule(&c["rule"], Some(json!({ "type": "system", "user": u }))); } }
    }

    // ===================== créditos finales =====================
    fn creditos(&self) -> Value {
        let mut s: Vec<Value> = vec![];
        let mut pon = |titulo: &str, l: Vec<Value>| if !l.is_empty() { s.push(json!({ "t": titulo, "l": l })); };
        let de = |m: &Map<String, Value>, k: &str, unidad: &str, n: usize| mejores(&Value::Object(m.clone()), k, n).into_iter().map(|u| { let v = n0(&u[k]); json!({ "nick": u["nick"], "avatar": u["avatar"], "v": format!("{} {}", fmt_num(v), if v == 1.0 { &unidad[..unidad.len() - 1] } else { unidad }) }) }).collect::<Vec<_>>();
        pon("Donaron en este live", de(&self.top_gifters, "coins", "monedas", 30));
        pon("Más likes", de(&self.top_likers, "likes", "likes", 15));
        pon("Nuevos seguidores", arr(&self.extra["followers"]).iter().map(|u| json!({ "nick": u["nick"], "avatar": u["avatar"] })).collect());
        pon("Ganaron en los juegos", mejores(&self.extra["ganadores"], "n", 10).into_iter().map(|u| json!({ "nick": u["nick"], "avatar": u["avatar"], "v": format!("{}×", fmt_num(n0(&u["n"]))) })).collect());
        let clanes = self.clanes_vista();
        if truthy(&clanes["on"]) { pon("Clanes", arr(&clanes["clanes"]).iter().filter(|c| n0(&c["pts"]) > 0.0).take(5).map(|c| json!({ "nick": c["name"], "v": format!("{} {}", js(&c["pts"]), if n0(&c["pts"]) == 1.0 { "punto" } else { "puntos" }) })).collect()); }
        let hoy = now_ms() as f64 - n0(&self.extra["startedAt"]);
        json!({ "kind": "creditos", "canal": self.cfg["settings"]["username"], "dura": jn((hoy / 60_000.0).floor().max(0.0)), "stats": self.stats, "social": self.cfg["features"]["social"], "secciones": s })
    }
}

/// Lo que necesita cada página nada más conectarse.
pub fn primero(st: &State, overlay: &str) -> Vec<Value> {
    let f = overlay.split('?').next().unwrap_or("").trim_end_matches(".html");
    let mut l = vec![st.pausa_vista()];
    match f {
        "" => l.extend([st.retos_vista(), st.juego_vista(), st.clanes_vista(), st.tops_vista()]),
        "retos" => l.push(st.retos_vista()), "juego" => l.push(st.juego_vista()), "clanes" => l.push(st.clanes_vista()), "tienda" => l.push(st.tienda_vista()), "top" => l.push(st.tops_vista()), "duelo" => l.push(st.duelo_vista()),
        "jefe" | "mascota" | "carrera" | "mapa" | "muro" => l.push(st.escena_vista(f)),
        _ => {}
    }
    l
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn st() -> State { let mut s = crate::state::nuevo(crate::store::defaults()); s.stats = crate::engine::cero(); s }
    fn u(id: &str) -> Value { json!({ "id": id, "nick": id, "avatar": "" }) }

    #[tokio::test]
    async fn jefe_cae_y_vuelve_mas_fuerte() {
        let mut s = st(); s.cfg["features"]["jefe"] = json!({ "nombre": "Ogro", "vida": 100, "sube": 50, "likes": 50, "puntos": 25, "rule": "" });
        s.jefe_golpe("ana", &u("ana"), 60.0, true, &Value::Null); s.jefe_golpe("leo", &u("leo"), 10.0, false, &Value::Null);
        assert_eq!(n0(&s.escena_vista("jefe")["jefe"]["vida"]), 30.0); assert_eq!(s.escena_vista("jefe")["jefe"]["top"][0]["id"], "ana");
        s.jefe_golpe("leo", &u("leo"), 500.0, true, &Value::Null); s.jefe_golpe("sol", &u("sol"), 500.0, true, &Value::Null);
        assert_eq!(s.extra["jefe"]["ultimo"]["id"], "leo"); assert_eq!(n0(&s.cfg["points"]["ana"]["points"]), 25.0); assert!(s.cfg["points"].get("sol").is_none(), "ya había caído");
        s.extra["jefe"]["cayo"] = json!(1); s.escena_tick();
        assert_eq!((n0(&s.extra["jefe"]["nivel"]), n0(&s.extra["jefe"]["vida"])), (2.0, 150.0));
    }
    #[tokio::test]
    async fn carrera_y_mapa() {
        let mut s = st(); s.cfg["features"]["carrera"]["meta"] = json!(100); s.cfg["features"]["carrera"]["premio"] = json!(7); s.cfg["features"]["mapa"]["monedas"] = json!(50);
        for (id, n) in [("ana", 40.0), ("leo", 99.0), ("ana", 70.0), ("leo", 5.0)] { s.carrera_empuja(id, &u(id), n); }
        let v = s.escena_vista("carrera"); assert_eq!(v["carrera"]["ganador"]["id"], "ana"); assert_eq!(n0(&s.cfg["points"]["ana"]["points"]), 7.0);
        s.extra["carrera"]["cayo"] = json!(1); s.escena_tick(); assert!(s.escena_vista("carrera")["carrera"]["c"].as_array().unwrap().is_empty());
        s.mapa_descubre(&u("ana"), 20.0); let sem = s.extra["mapa"]["semilla"].clone(); s.mapa_descubre(&u("ana"), 90.0);
        assert!(truthy(&s.extra["mapa"]["cayo"])); assert_eq!(n0(&s.extra["mapa"]["c"]), 50.0); s.extra["mapa"]["cayo"] = json!(1); s.escena_tick();
        assert_eq!(n0(&s.extra["mapa"]["n"]), 2.0); assert_ne!(s.extra["mapa"]["semilla"], sem);
    }
    #[tokio::test]
    async fn mascota_crece() {
        let mut s = st(); assert_eq!(s.escena_vista("mascota")["mascota"]["etapaNombre"], "Huevo");
        s.mascota_come("gift", 230.0, 0.0, &u("ana"), &Value::Null); let v = s.escena_vista("mascota"); assert_eq!((n0(&v["mascota"]["nivel"]), v["mascota"]["etapaNombre"].as_str()), (3.0, Some("Bebé")));
        assert_eq!(nivel(0.0), (1, 0.0, 100.0)); assert_eq!(nivel(100.0), (2, 0.0, 125.0)); assert_eq!(nivel(1e15).0, 99);
        assert!(s.escena_op("jefe", &json!({ "op": "zz" })).is_err());
        s.top_gifters.insert("ana".into(), json!({ "id": "ana", "nick": "Ana", "avatar": "", "coins": 9 }));
        let c = s.escena_vista("creditos"); assert_eq!(c["secciones"][0]["l"][0]["v"], "9 monedas"); assert_eq!(s.escena_vista("muro")["live"][0]["id"], "ana");
    }
}
