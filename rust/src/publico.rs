//! Lo que LiveTok recuerda de cada espectador: visitas y rachas, logros, clanes, compras en la tienda de puntos,
//! tops de la semana y del mes, y la bienvenida a quienes más han donado.
//! Va en config.json → points (cada persona), clanes y dias (qué días ha habido live).
use crate::state::{broadcast, log, Job, State};
use crate::store;
use crate::util::*;
use serde_json::{json, Value};

/// Colores de los clanes, por orden de creación.
const COLORES: [&str; 10] = ["#a855f7", "#22d3ee", "#f59e0b", "#10b981", "#ef4444", "#ec4899", "#6366f1", "#84cc16", "#f97316", "#14b8a6"];
/// Efectos que se pueden vender: los mismos que entiende el overlay de alertas.
pub const EFECTOS: [&str; 6] = ["confetti", "fireworks", "hearts", "rain", "shake", "flash"];

pub fn logros_de_serie() -> Value {
    let l = |id: &str, name: &str, icon: &str, metric: &str, n: i64| json!({ "id": id, "on": true, "name": name, "icon": icon, "metric": metric, "n": n });
    json!([
        l("seguir", "Nuevo seguidor", "heart", "follow", 1), l("regalo1", "Primer regalo", "gift", "gifts", 1), l("regalo50", "50 regalos", "chest", "gifts", 50),
        l("monedas1000", "1.000 monedas", "coin", "coins", 1000), l("monedas10000", "10.000 monedas", "gem", "coins", 10000), l("grande", "Regalo enorme", "crown", "single", 500),
        l("likes1000", "Mil likes", "thumb-up", "likes", 1000), l("likes10000", "Diez mil likes", "fire", "likes", 10000), l("mensajes100", "Cien mensajes", "chat", "chats", 100),
        l("seguidos3", "3 lives seguidos", "bolt", "streak", 3), l("seguidos10", "10 lives seguidos", "rocket", "streak", 10), l("lives25", "25 lives", "trophy", "visits", 25),
        l("nivel10", "Nivel 10", "star", "level", 10), l("gana1", "Gana un juego del chat", "gamepad", "wins", 1)
    ])
}
pub fn tienda_de_serie() -> Value {
    let a = |id: &str, name: &str, icon: &str, cost: i64, cd: i64, tipo: &str, arg: &str| json!({ "id": id, "on": true, "name": name, "icon": icon, "cost": cost, "cooldown": cd, "tipo": tipo, "arg": arg });
    json!([
        a("confeti", "Confeti", "party", 50, 10, "efecto", "confetti"), a("corazones", "Corazones", "heart", 50, 10, "efecto", "hearts"), a("fuegos", "Fuegos artificiales", "fireworks", 100, 15, "efecto", "fireworks"),
        a("voz", "Que la voz lea tu mensaje", "mega", 80, 10, "voz", ""), a("temblor", "Temblor", "warning", 150, 30, "efecto", "shake"), a("susto", "Susto", "skull", 400, 120, "susto", "")
    ])
}

impl State {
    // ===================== qué día es =====================
    /// Empieza un live: si es otro día que el anterior, cuenta como uno nuevo para las rachas de asistencia.
    pub fn dia_de_live(&mut self) {
        let hoy = hoy();
        let d = ensure_obj(&mut self.cfg, "dias");
        if d["d"] != json!(hoy) { d["n"] = jn(n0(&d["n"]) + 1.0); d["d"] = json!(hoy); store::save(); }
    }

    // ===================== cada evento =====================
    /// Se llama después de `touch` y antes de sumar puntos.
    pub fn publico_evento(&mut self, ev: &Value) {
        let id = js(&ev["user"]["id"]);
        if self.cfg["points"].get(&id).is_none() { return; }
        let tipo = js(&ev["type"]);
        let (semana, mes) = (semana(), mes());
        let total = n0(&ev["gift"]["coins"]) * n0(&ev["gift"]["count"]);
        {
            let u = &mut self.cfg["points"][&id];
            match tipo.as_str() {
                "gift" => {
                    u["reg"] = jn(n0(&u["reg"]) + n0(&ev["gift"]["count"]));
                    if total > n0(&u["mejor"]["c"]) { u["mejor"] = json!({ "n": ev["gift"]["name"], "x": ev["gift"]["count"], "c": jn(total), "t": now_ms() }); }
                    for (k, v) in [("sem", &semana), ("mes", &mes)] { u[k] = json!({ "k": v, "c": jn(total + if u[k]["k"] == json!(v) { n0(&u[k]["c"]) } else { 0.0 }) }); }
                }
                "chat" => u["msgs"] = jn(n0(&u["msgs"]) + 1.0),
                "follow" => u["sig"] = json!(1),
                _ => {}
            }
        }
        if tipo == "gift" && total > 0.0 { self.rt.tops = true; self.momento(ev, total); }
        self.asistencia(&id, &ev["user"]);
        self.fiel_evento(&id, ev, now_ms());
        self.bienvenida(&id, ev);
        self.clan_suma(&id, &tipo, total, n0(&ev["likes"]));
    }
    /// Se llama cuando el evento ya ha sumado todo.
    pub fn publico_despues(&mut self, ev: &Value) { let id = js(&ev["user"]["id"]); self.logros_mira(&id, true); }

    /// El minuto en que más se donó y quién dio más en él.
    fn momento(&mut self, ev: &Value, total: f64) {
        let min = now_ms() / 60_000;
        let m = ensure_obj(&mut self.extra, "minuto");
        if m["m"] != json!(min) { *m = json!({ "m": min, "c": 0, "max": 0 }); }
        m["c"] = jn(n0(&m["c"]) + total);
        if total > n0(&m["max"]) { m["max"] = jn(total); m["nick"] = ev["user"]["nick"].clone(); m["avatar"] = ev["user"]["avatar"].clone(); m["gift"] = ev["gift"]["name"].clone(); m["count"] = ev["gift"]["count"].clone(); }
        let m = m.clone();
        if n0(&m["c"]) > n0(&self.extra["momento"]["c"]) { self.extra["momento"] = json!({ "t": now_ms(), "c": m["c"], "nick": m["nick"], "avatar": m["avatar"], "gift": m["gift"], "count": m["count"] }); }
    }

    // ===================== visitas y rachas =====================
    fn asistencia(&mut self, id: &str, user: &Value) {
        let dia = n0(&self.cfg["dias"]["n"]);
        if dia <= 0.0 { return; }
        let a = self.cfg["points"][id]["asis"].clone();
        if n0(&a["u"]) == dia { return; }
        let racha = if n0(&a["u"]) == dia - 1.0 && dia > 1.0 { n0(&a["r"]) + 1.0 } else { 1.0 };
        self.cfg["points"][id]["asis"] = json!({ "n": jn(n0(&a["n"]) + 1.0), "r": jn(racha), "m": jn(racha.max(n0(&a["m"]))), "u": jn(dia) });
        self.fiel_visita(id);
        let c = self.cfg["features"]["racha"].clone();
        if racha < 2.0 || !truthy(&c["enabled"]) { return; }
        let puntos = n0(&c["puntos"]) * racha.min(nd(&c["max"], 7.0));
        let dados = if puntos > 0.0 { self.add_points(user, puntos, "racha de asistencia", 0.0, 0.0, false) } else { 0.0 };
        broadcast(json!({ "kind": "racha", "user": user, "dias": jn(racha), "puntos": jn(dados) }));
    }

    // ===================== bienvenida a los mejores donadores =====================
    fn bienvenida(&mut self, id: &str, ev: &Value) {
        let c = self.cfg["features"]["bienvenida"].clone();
        if !truthy(&c["enabled"]) || !self.once_users.entry("bienvenida".into()).or_default().insert(id.to_string()) { return; }
        let suyas = n0(&self.cfg["points"][id]["coins"]);
        if suyas < nd(&c["minCoins"], 1.0) { return; }
        let delante = self.cfg["points"].as_object().map_or(0, |m| m.values().filter(|u| n0(&u["coins"]) > suyas).count());
        if delante >= nd(&c["top"], 10.0).max(1.0) as usize { return; }
        let mut v = self.vars(ev); v.insert("puesto".into(), json!(delante + 1)); v.insert("coins".into(), jn(suyas));
        let u = &ev["user"];
        log(format!("Llega {} (puesto {} de tus donadores)", js(&u["nick"]), delante + 1));
        if c["alerta"] != json!(false) { broadcast(json!({ "kind": "alert", "alert": { "title": u["nick"], "text": crate::engine::fill_with(&v, &so(&c["text"], "¡Bienvenido de nuevo! Puesto {puesto} de quienes más apoyan"), false), "image": u["avatar"], "sound": so(&c["sound"], ""), "duration": 6, "style": "gold" } })); }
        if truthy(&c["voz"]) {
            v.insert("nick".into(), json!(crate::habla::nombre(&js(&u["nick"]), id)));
            self.say(&crate::engine::fill_with(&v, &so(&c["dice"], "¡Bienvenido, {nick}!"), false), None, None);
        }
        if truthy(&c["rule"]) { self.run_rule(&c["rule"], Some(ev.clone())); }
    }

    // ===================== logros =====================
    fn logro_valor(&self, u: &Value, metrica: &str) -> f64 {
        match metrica {
            "gifts" => n0(&u["reg"]), "coins" => n0(&u["coins"]), "single" => n0(&u["mejor"]["c"]), "likes" => n0(&u["likes"]), "chats" => n0(&u["msgs"]),
            "streak" => n0(&u["asis"]["m"]), "visits" => n0(&u["asis"]["n"]), "level" => self.lvl(u) as f64, "wins" => n0(&u["gana"]), "follow" => n0(&u["sig"]), "shop" => n0(&u["ped"]), "hours" => (n0(&u["tv"]["t"]) / 3600.0).floor(), _ => 0.0,
        }
    }
    /// Da los logros que ya cumple. A quien ya estaba antes de existir los logros se le apuntan sin avisar.
    pub fn logros_mira(&mut self, id: &str, avisa: bool) {
        let c = &self.cfg["features"]["logros"];
        if !truthy(&c["enabled"]) { return; }
        let Some(u) = self.cfg["points"].get(id) else { return };
        let nuevos: Vec<Value> = arr(&c["list"]).iter().filter(|l| l["on"] != json!(false) && n0(&l["n"]) > 0.0 && u["logros"].get(js(&l["id"])).is_none() && self.logro_valor(u, &js(&l["metric"])) >= n0(&l["n"])).cloned().collect();
        if nuevos.is_empty() { if !u["logros"].is_object() { self.cfg["points"][id]["logros"] = json!({}); } return; }
        let puntos = n0(&c["puntos"]); let (nick, avatar) = (u["nick"].clone(), u["avatar"].clone());
        let user = json!({ "id": id, "nick": nick, "avatar": avatar });
        for l in &nuevos { ensure_obj(&mut self.cfg["points"][id], "logros")[js(&l["id"])] = json!(now_ms()); }
        if !avisa { return; }
        for l in nuevos {
            if puntos > 0.0 { self.add_points(&user, puntos, "logro", 0.0, 0.0, false); }
            log(format!("Logro de {}: {}", js(&nick), js(&l["name"])));
            broadcast(json!({ "kind": "logro", "user": user, "logro": { "id": l["id"], "name": l["name"], "icon": l["icon"] }, "puntos": jn(puntos), "tiene": self.cfg["points"][id]["logros"].as_object().map_or(0, |m| m.len()) }));
            self.bot("logro", json!({ "logro": l["name"], "amount": jn(puntos) }), &user);
        }
    }

    // ===================== tops de la semana, del mes y de siempre =====================
    pub fn tops_vista(&self) -> Value {
        let (sem, mes) = (semana(), mes());
        let Some(m) = self.cfg["points"].as_object() else { return json!({ "kind": "tops", "semana": [], "mes": [], "siempre": [] }) };
        let top = |f: &dyn Fn(&Value) -> f64| {
            let mut v: Vec<(&String, &Value, f64)> = m.iter().map(|(id, u)| (id, u, f(u))).filter(|x| x.2 > 0.0).collect();
            v.sort_by(|a, b| b.2.total_cmp(&a.2)); v.truncate(10);
            v.into_iter().map(|(id, u, c)| json!({ "id": id, "nick": u["nick"], "avatar": u["avatar"], "coins": jn(c) })).collect::<Vec<_>>()
        };
        json!({ "kind": "tops", "semana": top(&|u| if u["sem"]["k"] == json!(sem) { n0(&u["sem"]["c"]) } else { 0.0 }), "mes": top(&|u| if u["mes"]["k"] == json!(mes) { n0(&u["mes"]["c"]) } else { 0.0 }), "siempre": top(&|u| n0(&u["coins"])) })
    }

    // ===================== clanes =====================
    fn clan_suma(&mut self, id: &str, tipo: &str, monedas: f64, likes: f64) {
        if !truthy(&self.cfg["features"]["clanes"]["enabled"]) { return; }
        let pts = match tipo { "gift" => monedas, "like" => likes / 100.0, _ => return };
        if pts <= 0.0 { return; }
        let clan = so(&self.cfg["points"][id]["clan"], "");
        if clan.is_empty() || !self.cfg["clanes"][&clan].is_object() { return; }
        let c = &mut self.cfg["clanes"][&clan]; c["total"] = jn(n0(&c["total"]) + pts);
        let e = ensure_obj(&mut self.extra, "clanes"); e[&clan] = jn(n0(&e[&clan]) + pts);
        self.rt.clanes = true;
    }
    pub fn clanes_vista(&self) -> Value {
        let mut l: Vec<Value> = self.cfg["clanes"].as_object().map(|m| m.iter().map(|(k, c)| json!({ "id": k, "name": c["name"], "color": c["color"], "n": c["n"], "total": jn(n0(&c["total"]).floor()), "pts": jn(n0(&self.extra["clanes"][k]).floor()) })).collect()).unwrap_or_default();
        l.sort_by(|a, b| n0(&b["pts"]).total_cmp(&n0(&a["pts"])).then(n0(&b["total"]).total_cmp(&n0(&a["total"]))));
        json!({ "kind": "clanes", "on": truthy(&self.cfg["features"]["clanes"]["enabled"]), "comando": self.cfg["features"]["commands"]["clan"], "clanes": l })
    }
    /// Cuenta cuánta gente hay en cada clan (al entrar o salir alguien).
    fn clanes_cuenta(&mut self) {
        let mut n: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
        if let Some(m) = self.cfg["points"].as_object() { for u in m.values() { if let Some(c) = u["clan"].as_str() { *n.entry(c.to_string()).or_default() += 1; } } }
        if let Some(m) = self.cfg["clanes"].as_object_mut() { for (k, c) in m.iter_mut() { c["n"] = json!(n.get(k).copied().unwrap_or(0)); } }
        store::save(); self.rt.clanes = true;
    }
    pub fn clan_crea(&mut self, nombre: &str) -> anyhow::Result<String> {
        let nombre = clan_nombre(nombre).ok_or_else(|| anyhow::anyhow!("el nombre debe tener de 2 a 16 letras"))?;
        let k = locale_key(&nombre);
        let m = ensure_obj(&mut self.cfg, "clanes");
        if m.get(&k).is_none() {
            let n = m.as_object().map_or(0, |x| x.len());
            if n >= 60 { anyhow::bail!("ya hay demasiados clanes"); }
            m[&k] = json!({ "name": nombre, "color": COLORES[n % COLORES.len()], "n": 0, "total": 0, "t": now_ms() });
            store::save(); self.rt.clanes = true;
        }
        Ok(k)
    }
    pub fn clan_op(&mut self, id: &str, v: &Value) -> anyhow::Result<Value> {
        if self.cfg["clanes"].get(id).is_none() { anyhow::bail!("Ese clan ya no existe"); }
        if truthy(&v["borra"]) {
            if let Some(m) = self.cfg["clanes"].as_object_mut() { m.shift_remove(id); }
            if let Some(m) = self.extra["clanes"].as_object_mut() { m.remove(id); }
            if let Some(m) = self.cfg["points"].as_object_mut() { for u in m.values_mut() { if u["clan"] == json!(id) { if let Some(o) = u.as_object_mut() { o.remove("clan"); } } } }
        } else {
            if let Some(n) = clan_nombre(&js(&v["name"])).filter(|_| v["name"].is_string()) { self.cfg["clanes"][id]["name"] = json!(n); }
            let color = js(&v["color"]); if color.len() == 7 && color.starts_with('#') && color[1..].bytes().all(|b| b.is_ascii_hexdigit()) { self.cfg["clanes"][id]["color"] = json!(color); }
        }
        store::save(); let v = self.clanes_vista(); broadcast(v.clone()); Ok(v)
    }
    /// !clan · !clan nombre · !clan salir
    pub fn clan_chat(&mut self, u: &Value, resto: &str) {
        let c = self.cfg["features"]["clanes"].clone();
        if !truthy(&c["enabled"]) { return; }
        let id = js(&u["id"]); let mio = so(&self.cfg["points"][&id]["clan"], ""); let resto = resto.trim();
        let nombre = |s: &State, k: &str| js(&s.cfg["clanes"][k]["name"]);
        if resto.is_empty() {
            if mio.is_empty() || self.cfg["clanes"].get(&mio).is_none() { return self.bot("clanNo", json!({ "reason": "no estás en ningún clan" }), u); }
            let (n, p) = (nombre(self, &mio), n0(&self.extra["clanes"][&mio]).floor());
            return self.bot("clan", json!({ "clan": n, "points": jn(p) }), u);
        }
        if locale_key(resto) == "salir" {
            if mio.is_empty() { return self.bot("clanNo", json!({ "reason": "no estás en ningún clan" }), u); }
            if let Some(o) = self.cfg["points"][&id].as_object_mut() { o.remove("clan"); }
            self.clanes_cuenta();
            let n = nombre(self, &mio);
            return self.bot("clanNo", json!({ "reason": format!("ya no estás en {n}") }), u);
        }
        let existe = clan_nombre(resto).map(|n| locale_key(&n)).filter(|k| self.cfg["clanes"].get(k).is_some());
        let k = match existe {
            Some(k) => k,
            None if c["libres"] == json!(false) => return self.bot("clanNo", json!({ "reason": "ese clan no existe" }), u),
            None => match self.clan_crea(resto) { Ok(k) => k, Err(e) => return self.bot("clanNo", json!({ "reason": e.to_string() }), u) },
        };
        if k == mio { return self.clan_chat(u, ""); }
        self.cfg["points"][&id]["clan"] = json!(k);
        self.clanes_cuenta();
        let n = nombre(self, &k);
        broadcast(json!({ "kind": "clanEntra", "user": u, "clan": { "id": k, "name": n, "color": self.cfg["clanes"][&k]["color"] } }));
        self.bot("clan", json!({ "clan": n, "points": jn(n0(&self.extra["clanes"][&k]).floor()) }), u);
    }

    // ===================== tienda de puntos =====================
    fn tienda_lista(&self) -> Vec<Value> { arr(&self.cfg["features"]["tienda"]["list"]).iter().filter(|x| x["on"] != json!(false) && truthy(&x["name"])).cloned().collect() }
    pub fn tienda_vista(&self) -> Value {
        let f = &self.cfg["features"];
        json!({ "kind": "tienda", "on": truthy(&f["tienda"]["enabled"]), "comprar": f["commands"]["buy"], "moneda": f["currency"],
            "list": self.tienda_lista().iter().enumerate().map(|(i, x)| json!({ "n": i + 1, "name": x["name"], "icon": x["icon"], "cost": x["cost"] })).collect::<Vec<_>>() })
    }
    pub fn tienda_chat(&mut self, u: &Value) {
        if !truthy(&self.cfg["features"]["tienda"]["enabled"]) { return; }
        let l = self.tienda_lista().iter().enumerate().map(|(i, x)| format!("{}. {} ({})", i + 1, js(&x["name"]), js(&x["cost"]))).collect::<Vec<_>>().join(" · ");
        let c = self.cfg["features"]["commands"]["buy"].clone();
        self.bot("shop", json!({ "items": if l.is_empty() { "la tienda está vacía".into() } else { l }, "buy": c }), u);
    }
    /// !comprar 3 · !comprar confeti · !comprar voz hola a todos
    pub fn tienda_compra(&mut self, ev: &Value, resto: &str) {
        if !truthy(&self.cfg["features"]["tienda"]["enabled"]) { return; }
        let u = &ev["user"];
        let no = |s: &mut State, por: String| s.bot("shopNo", json!({ "reason": por }), u);
        if self.pausa { return no(self, "ahora está todo en pausa".into()); }
        let l = self.tienda_lista();
        let Some((x, mensaje)) = tienda_busca(&l, resto) else { return no(self, "ese artículo no está en la tienda".into()) };
        let id = js(&x["id"]); let t = now_ms();
        let cd = (n0(&x["cooldown"]) * 1000.0) as i64; let ult = self.rt.tienda.get(&id).copied().unwrap_or(0);
        if t - ult < cd { return no(self, format!("espera {} s para volver a usarlo", (cd - (t - ult) + 999) / 1000)); }
        let tipo = js(&x["tipo"]);
        if tipo == "voz" && mensaje.trim().is_empty() { return no(self, "escribe también el mensaje".into()); }
        let Some(accion) = tienda_accion(&x) else { return no(self, "a ese artículo le falta configurar qué hace".into()) };
        let coste = n0(&x["cost"]).max(0.0);
        if !self.charge(u, coste, &format!("tienda: {}", js(&x["name"]))) { let m = js(&self.cfg["features"]["currency"]); return no(self, format!("no tienes suficientes {m}")); }
        self.rt.tienda.insert(id, t);
        let uid = js(&u["id"]); if self.cfg["points"].get(&uid).is_some() { let p = &mut self.cfg["points"][&uid]; p["ped"] = jn(n0(&p["ped"]) + 1.0); }
        log(format!("Tienda: {} canjeó «{}»", js(&u["nick"]), js(&x["name"])));
        broadcast(json!({ "kind": "compra", "user": u, "item": { "name": x["name"], "icon": x["icon"], "cost": x["cost"] } }));
        self.bot("shopOk", json!({ "item": x["name"], "cost": jn(coste) }), u);
        let mut e = ev.clone(); e["comment"] = json!(format!("- {mensaje}"));
        if tipo == "regla" { self.run_rule(&x["arg"], Some(e)); } else { self.queue.push_back(Job { action: accion, ev: e, rule: format!("Tienda: {}", js(&x["name"])), unit: 0 }); self.drain(); }
    }

    /// Botón «Probar» del panel: hace lo mismo sin cobrar.
    pub fn tienda_prueba(&mut self, id: &str) -> anyhow::Result<()> {
        let x = arr(&self.cfg["features"]["tienda"]["list"]).iter().find(|x| js(&x["id"]) == id).cloned().ok_or_else(|| anyhow::anyhow!("Guarda primero la tienda"))?;
        let accion = tienda_accion(&x).ok_or_else(|| anyhow::anyhow!("A ese artículo le falta configurar qué hace"))?;
        let ev = json!({ "type": "chat", "user": { "id": "livetok", "nick": "Prueba", "avatar": "" }, "comment": "- Hola a todos" });
        if js(&x["tipo"]) == "regla" { self.run_rule(&x["arg"], Some(ev)); } else { self.queue.push_back(Job { action: accion, ev, rule: "Tienda".into(), unit: 0 }); self.drain(); }
        Ok(())
    }

    // ===================== ficha de un espectador =====================
    pub fn ficha(&self, id: &str) -> Value {
        let u = self.user_get(id);
        if u.is_null() { return Value::Null; }
        let coins = n0(&u["coins"]);
        let puesto = if coins > 0.0 { 1 + self.cfg["points"].as_object().map_or(0, |m| m.values().filter(|x| n0(&x["coins"]) > coins).count()) } else { 0 };
        let logros: Vec<Value> = arr(&self.cfg["features"]["logros"]["list"]).iter().filter(|l| l["on"] != json!(false)).map(|l| json!({ "name": l["name"], "icon": l["icon"], "n": l["n"], "valor": jn(self.logro_valor(&u, &js(&l["metric"])).min(n0(&l["n"]))), "t": u["logros"][js(&l["id"])] })).collect();
        let dice = arr(&self.cfg["features"]["tts"]["pronuncia"]).iter().find(|p| same_id(&p["de"], id) || js(&p["de"]) == js(&u["nick"])).map(|p| p["como"].clone()).unwrap_or(Value::Null);
        let (sem, mes) = (semana(), mes());
        json!({ "u": u, "puesto": puesto, "logros": logros, "clan": self.cfg["clanes"][so(&u["clan"], "")], "tx": self.transactions(12, id), "pronuncia": dice, "moneda": self.cfg["features"]["currency"],
            "live": jn(n0(&self.top_gifters.get(id).map(|x| x["coins"].clone()).unwrap_or_default())), "semana": if u["sem"]["k"] == json!(sem) { u["sem"]["c"].clone() } else { json!(0) }, "mes": if u["mes"]["k"] == json!(mes) { u["mes"]["c"].clone() } else { json!(0) } })
    }
}

pub fn same_id(a: &Value, id: &str) -> bool { js(a).trim_start_matches('@').to_lowercase() == id.to_lowercase() }

/// Nombre de clan: letras, números, espacios y guiones, de 2 a 16.
fn clan_nombre(s: &str) -> Option<String> {
    let s: String = crate::habla::llano(s).chars().filter(|c| c.is_alphanumeric() || " _-".contains(*c)).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = s.chars().count();
    ((2..=16).contains(&n) && s.chars().any(char::is_alphanumeric)).then_some(s)
}
/// Busca por número o por nombre; lo que sobra es el mensaje.
fn tienda_busca(l: &[Value], resto: &str) -> Option<(Value, String)> {
    let resto = resto.trim();
    let (uno, mas) = resto.split_once(' ').unwrap_or((resto, ""));
    if let Ok(n) = uno.trim_start_matches('#').parse::<usize>() { return if n >= 1 { l.get(n - 1).map(|x| (x.clone(), mas.trim().to_string())) } else { None }; }
    if resto.is_empty() { return None; }
    let k = locale_key(resto);
    // El nombre entero primero (el más largo gana); si no, la primera palabra.
    let mut v: Vec<&Value> = l.iter().filter(|x| { let n = locale_key(&js(&x["name"])); k == n || k.starts_with(&format!("{n} ")) }).collect();
    v.sort_by_key(|x| std::cmp::Reverse(js(&x["name"]).chars().count()));
    if let Some(x) = v.first() { let n = js(&x["name"]).chars().count(); return Some(((*x).clone(), resto.chars().skip(n).collect::<String>().trim().to_string())); }
    let p = locale_key(uno);
    l.iter().find(|x| p.len() >= 3 && (locale_key(&js(&x["name"])).split(' ').any(|w| w == p) || locale_key(&js(&x["id"])) == p)).map(|x| (x.clone(), mas.trim().to_string()))
}
fn tienda_accion(x: &Value) -> Option<Value> {
    let arg = so(&x["arg"], "");
    match js(&x["tipo"]).as_str() {
        "efecto" => EFECTOS.contains(&arg.as_str()).then(|| json!({ "type": "effect", "effect": arg, "amount": 3 })),
        "voz" => Some(json!({ "type": "tts", "text": "{nick} dice: {args}" })),
        "susto" => Some(json!({ "type": "media", "url": "jumpscare", "duration": 2, "fullscreen": true })),
        "sonido" => (!arg.is_empty()).then(|| json!({ "type": "sound", "file": arg, "volume": 1 })),
        "regla" => (!arg.is_empty()).then(|| json!({ "type": "rule", "rule": arg })),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn st() -> State { let mut s = crate::state::nuevo(crate::store::defaults()); s.stats = crate::engine::cero(); s.pausa = false; s }
    fn regalo(uid: &str, monedas: i64) -> Value { json!({ "type": "gift", "user": { "id": uid, "nick": uid, "avatar": "" }, "gift": { "id": "1", "name": "Rosa", "coins": monedas, "count": 1 } }) }
    fn entra(uid: &str) -> Value { json!({ "type": "join", "user": { "id": uid, "nick": uid, "avatar": "" } }) }

    #[tokio::test]
    async fn rachas_de_asistencia() {
        let mut s = st(); s.cfg["features"]["logros"]["enabled"] = json!(false);
        s.cfg["dias"] = json!({ "n": 5, "d": "x" });
        s.handle(&entra("ana")); s.handle(&entra("ana"));
        assert_eq!(s.cfg["points"]["ana"]["asis"], json!({ "n": 1, "r": 1, "m": 1, "u": 5 }));
        assert_eq!(n0(&s.cfg["points"]["ana"]["points"]), 0.0);
        s.cfg["dias"]["n"] = json!(6); s.handle(&entra("ana"));
        assert_eq!(n0(&s.cfg["points"]["ana"]["points"]), 20.0, "segundo día: 10 × 2");
        s.cfg["dias"]["n"] = json!(8); s.handle(&entra("ana"));
        let a = &s.cfg["points"]["ana"]["asis"]; assert_eq!((n0(&a["r"]), n0(&a["m"]), n0(&a["n"])), (1.0, 2.0, 3.0), "faltó un día");
        s.dia_de_live(); assert_eq!(n0(&s.cfg["dias"]["n"]), 9.0); s.dia_de_live(); assert_eq!(n0(&s.cfg["dias"]["n"]), 9.0, "dos lives el mismo día cuentan uno");
    }

    #[tokio::test]
    async fn logros_una_vez_y_sin_avisar_a_los_de_antes() {
        let mut s = st();
        s.cfg["points"] = json!({ "vieja": { "nick": "vieja", "avatar": "", "points": 10, "coins": 5000, "likes": 0, "firstSeen": 1 } });
        s.handle(&entra("vieja"));
        assert!(truthy(&s.cfg["points"]["vieja"]["logros"]["monedas1000"]));
        assert_eq!(n0(&s.cfg["points"]["vieja"]["points"]), 10.0, "lo de antes no da puntos");
        s.handle(&regalo("ana", 600));
        let l = &s.cfg["points"]["ana"]["logros"]; assert!(truthy(&l["regalo1"]) && truthy(&l["grande"]) && l.get("monedas1000").is_none());
        let antes = n0(&s.cfg["points"]["ana"]["points"]);
        s.cfg["settings"]["pointsPerCoin"] = json!(0); s.handle(&regalo("ana", 1));
        assert_eq!(n0(&s.cfg["points"]["ana"]["points"]), antes, "no se repiten");
        let f = s.ficha("ana"); assert_eq!(n0(&f["u"]["mejor"]["c"]), 600.0); assert_eq!(n0(&f["live"]), 601.0); assert_eq!(f["puesto"], 2); assert!(s.ficha("nadie").is_null());
    }

    #[tokio::test]
    async fn tops_por_semana_y_mes() {
        let mut s = st();
        s.handle(&regalo("ana", 50)); s.handle(&regalo("leo", 80)); s.handle(&regalo("ana", 10));
        s.cfg["points"]["leo"]["sem"]["k"] = json!("1999-W01");
        let t = s.tops_vista();
        assert_eq!(t["semana"].as_array().unwrap().len(), 1); assert_eq!((t["semana"][0]["id"].as_str(), n0(&t["semana"][0]["coins"])), (Some("ana"), 60.0));
        assert_eq!(t["mes"][0]["id"], "leo"); assert_eq!(t["siempre"][1]["id"], "ana");
        s.handle(&regalo("leo", 5)); assert_eq!(n0(&s.cfg["points"]["leo"]["sem"]["c"]), 5.0, "semana nueva");
    }

    #[tokio::test]
    async fn clanes() {
        let mut s = st(); s.cfg["features"]["clanes"]["enabled"] = json!(true);
        let u = |id: &str| json!({ "id": id, "nick": id, "avatar": "" });
        for x in ["ana", "leo", "sol"] { s.handle(&entra(x)); }
        s.clan_chat(&u("ana"), "Los Lobos"); s.clan_chat(&u("leo"), "los lobos"); s.clan_chat(&u("sol"), "x");
        assert_eq!(n0(&s.cfg["clanes"]["los lobos"]["n"]), 2.0); assert!(s.cfg["points"]["sol"].get("clan").is_none(), "nombre demasiado corto");
        s.handle(&regalo("ana", 30)); s.handle(&regalo("sol", 99));
        let v = s.clanes_vista(); assert_eq!((v["clanes"][0]["name"].as_str(), n0(&v["clanes"][0]["pts"])), (Some("Los Lobos"), 30.0));
        s.cfg["features"]["clanes"]["libres"] = json!(false); s.clan_chat(&u("sol"), "Nuevos"); assert!(s.cfg["points"]["sol"].get("clan").is_none());
        s.clan_chat(&u("leo"), "salir"); assert_eq!(n0(&s.cfg["clanes"]["los lobos"]["n"]), 1.0);
        s.clan_op("los lobos", &json!({ "borra": true })).unwrap(); assert!(s.cfg["points"]["ana"].get("clan").is_none());
    }

    #[tokio::test]
    async fn tienda() {
        let mut s = st(); s.cfg["features"]["tienda"]["enabled"] = json!(true); s.running = true; // la cola no se vacía sola
        s.handle(&entra("ana")); s.cfg["points"]["ana"]["points"] = json!(200);
        let ev = json!({ "type": "chat", "user": { "id": "ana", "nick": "Ana", "avatar": "" }, "comment": "" });
        s.tienda_compra(&ev, "1"); assert_eq!((n0(&s.cfg["points"]["ana"]["points"]), s.queue.len()), (150.0, 1));
        s.tienda_compra(&ev, "confeti"); assert_eq!(s.queue.len(), 1, "todavía en espera");
        s.tienda_compra(&ev, "voz"); assert_eq!(s.queue.len(), 1, "falta el mensaje");
        s.tienda_compra(&ev, "voz hola a todos"); assert_eq!(s.queue.len(), 2); assert_eq!(s.queue[1].ev["comment"], "- hola a todos");
        s.tienda_compra(&ev, "susto"); assert_eq!(s.queue.len(), 2, "no le alcanza"); assert_eq!(n0(&s.cfg["points"]["ana"]["points"]), 70.0);
        s.tienda_compra(&ev, "99"); s.tienda_compra(&ev, ""); s.tienda_compra(&ev, "0"); assert_eq!(s.queue.len(), 2);
    }

    #[test]
    fn nombres_de_clan() {
        assert_eq!(clan_nombre("  Los   Lobos ").as_deref(), Some("Los Lobos"));
        assert_eq!(clan_nombre("𝓛𝓸𝓫𝓸𝓼✨").as_deref(), Some("Lobos"));
        for x in ["", "a", "<<>>", "--", "un nombre demasiado largo"] { assert_eq!(clan_nombre(x), None, "{x}"); }
    }
}
