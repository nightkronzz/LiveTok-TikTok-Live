//! Juegos para el chat: trivia, ahorcado y adivina el número. Quien acierta se lleva puntos.
//! La respuesta nunca sale hacia los overlays hasta que termina.
use crate::state::{broadcast, log, State};
use crate::util::*;
use once_cell::sync::Lazy;
use serde_json::{json, Value};

/// Preguntas propias de LiveTok: [pregunta, buena, mala, mala, mala].
static TRIVIA: Lazy<Vec<Value>> = Lazy::new(|| lee("recursos/trivia.json"));
/// Palabras del ahorcado: [pista, palabra].
static PALABRAS: Lazy<Vec<Value>> = Lazy::new(|| lee("recursos/palabras.json"));
fn lee(f: &str) -> Vec<Value> { crate::assets::text(f).and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(|v| arr(&v).to_vec()).unwrap_or_default() }

pub const FALLOS: usize = 7;
/// Lo que se sigue viendo el resultado antes de quitarse.
const RESULTADO: i64 = 9000;

/// Minúsculas y sin tildes, pero la ñ sigue siendo ñ.
fn plano(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'ä' | 'â' => 'a', 'é' | 'è' | 'ë' | 'ê' => 'e', 'í' | 'ì' | 'ï' | 'î' => 'i', 'ó' | 'ò' | 'ö' | 'ô' => 'o', 'ú' | 'ù' | 'ü' | 'û' => 'u', c => c }).collect()
}
fn nombre(tipo: &str) -> &'static str { match tipo { "trivia" => "Trivia", "ahorcado" => "Ahorcado", _ => "Adivina el número" } }

impl State {
    fn juego_cfg(&self) -> &Value { &self.cfg["features"]["juegos"] }
    pub fn juego_empieza(&mut self, tipo: &str) -> anyhow::Result<()> {
        if truthy(&self.extra["juego"]["activo"]) { anyhow::bail!("Ya hay un juego en marcha"); }
        let c = self.juego_cfg().clone();
        let tipo = if ["trivia", "ahorcado", "numero"].contains(&tipo) { tipo } else { ["trivia", "ahorcado", "numero"][rand_idx(3)] };
        let t = now_ms();
        let segs = clampf(nd(&c["segundos"], 60.0), 15.0, 600.0) * if tipo == "ahorcado" { 2.0 } else { 1.0 };
        let mut j = json!({ "tipo": tipo, "activo": true, "id": rand_hex(4), "inicio": t, "fin": t + (segs * 1000.0) as i64, "segundos": jn(segs), "premio": jn(nd(&c["premio"], 100.0).max(0.0)) });
        let texto;
        match tipo {
            "trivia" => {
                let (q, buena, malas) = self.pregunta(&c)?;
                let mut ops: Vec<(bool, String)> = malas.into_iter().take(3).map(|m| (false, m)).collect();
                let donde = rand_idx(ops.len() + 1); ops.insert(donde, (true, buena));
                // Se barajan también las malas para que el orden no dé pistas.
                for i in (1..ops.len()).rev() { let k = rand_idx(i + 1); ops.swap(i, k); }
                let bien = ops.iter().position(|o| o.0).unwrap_or(0);
                let ops: Vec<String> = ops.into_iter().map(|o| o.1).collect();
                texto = format!("{q} {}", ops.iter().enumerate().map(|(i, o)| format!("{}) {o}", (b'A' + i as u8) as char)).collect::<Vec<_>>().join(" "));
                j["pregunta"] = json!(q); j["opciones"] = json!(ops); j["respuestas"] = json!(0); j["sec"] = json!({ "bien": bien, "probaron": {} });
            }
            "ahorcado" => {
                let (pista, palabra) = self.palabra(&c)?;
                let hueco: Vec<Value> = palabra.chars().map(|x| if x.is_alphabetic() { json!("") } else { json!(x.to_string()) }).collect();
                texto = format!("Ahorcado ({pista}): {} letras. Escribe una letra o la palabra entera", palabra.chars().filter(|x| x.is_alphabetic()).count());
                j["pista"] = json!(pista); j["letras"] = json!(hueco); j["usadas"] = json!([]); j["fallos"] = json!(0); j["max"] = json!(FALLOS); j["sec"] = json!({ "palabra": palabra });
            }
            _ => {
                let max = clampf(nd(&c["hasta"], 100.0), 10.0, 100_000.0) as i64;
                texto = format!("Adivina el número: está entre 1 y {max}");
                j["lo"] = json!(1); j["hi"] = json!(max); j["hasta"] = json!(max); j["intentos"] = json!([]); j["n"] = json!(0); j["sec"] = json!({ "num": 1 + rand_idx(max as usize) as i64 });
            }
        }
        self.rt.letras.clear();
        self.extra["juego"] = j;
        log(format!("Juego en el chat: {}", nombre(tipo)));
        broadcast(self.juego_vista());
        self.bot("juego", json!({ "texto": cut(&texto, 140) }), &json!({ "id": "", "nick": "" }));
        Ok(())
    }
    /// Sin la respuesta ni quién ha probado.
    pub fn juego_vista(&self) -> Value {
        let mut j = self.extra["juego"].clone();
        if let Some(m) = j.as_object_mut() { m.remove("sec"); }
        json!({ "kind": "juego", "juego": j, "now": now_ms(), "moneda": self.cfg["features"]["currency"] })
    }
    fn pregunta(&mut self, c: &Value) -> anyhow::Result<(String, String, Vec<String>)> {
        let mias: Vec<Value> = arr(&c["preguntas"]).iter().filter(|p| truthy(&p["q"]) && truthy(&p["a"]) && arr(&p["m"]).iter().any(truthy))
            .map(|p| { let mut v = vec![p["q"].clone(), p["a"].clone()]; v.extend(arr(&p["m"]).iter().filter(|x| truthy(x)).cloned()); Value::Array(v) }).collect();
        let lista: Vec<Value> = if truthy(&c["soloMias"]) && !mias.is_empty() { mias } else { mias.into_iter().chain(TRIVIA.iter().cloned()).collect() };
        let x = self.sin_repetir(&lista).ok_or_else(|| anyhow::anyhow!("No hay preguntas"))?;
        Ok((cut(&js(&x[0]), 160), cut(&js(&x[1]), 60), arr(&x)[2..].iter().map(|m| cut(&js(m), 60)).collect()))
    }
    fn palabra(&mut self, c: &Value) -> anyhow::Result<(String, String)> {
        let mias: Vec<Value> = js(&c["palabras"]).lines().filter_map(|l| {
            let (pista, p) = l.split_once(':').map(|(a, b)| (a.trim(), b.trim())).unwrap_or(("Palabra", l.trim()));
            ((3..=24).contains(&p.chars().filter(|c| c.is_alphabetic()).count())).then(|| json!([pista, p]))
        }).filter(|_| c["palabras"].is_string()).collect();
        let lista: Vec<Value> = if truthy(&c["soloMias"]) && !mias.is_empty() { mias } else { mias.into_iter().chain(PALABRAS.iter().cloned()).collect() };
        let x = self.sin_repetir(&lista).ok_or_else(|| anyhow::anyhow!("No hay palabras"))?;
        Ok((cut(&js(&x[0]), 40), js(&x[1]).to_uppercase()))
    }
    /// Una al azar que no haya salido hace poco.
    fn sin_repetir(&mut self, lista: &[Value]) -> Option<Value> {
        if lista.is_empty() { return None; }
        let clave = |v: &Value| js(&v[0]) + &js(&v[1]);
        let libres: Vec<&Value> = lista.iter().filter(|v| !self.rt.vistas.contains(&clave(v))).collect();
        let x = if libres.is_empty() { lista[rand_idx(lista.len())].clone() } else { libres[rand_idx(libres.len())].clone() };
        self.rt.vistas.push_back(clave(&x));
        while self.rt.vistas.len() > (lista.len() / 2).min(60) { self.rt.vistas.pop_front(); }
        Some(x)
    }

    /// ¿Este mensaje era un intento? (entonces la voz no lo lee).
    pub fn juego_chat(&mut self, ev: &Value) -> bool {
        if !truthy(&self.extra["juego"]["activo"]) { return false; }
        let txt = js(&ev["comment"]); let txt = txt.trim(); let u = &ev["user"]; let uid = js(&u["id"]);
        if txt.is_empty() || txt.chars().count() > 60 { return false; }
        let espera = |s: &mut State, ms: i64| { let t = now_ms(); let ok = t - s.rt.letras.get(&uid).copied().unwrap_or(0) >= ms; if ok { s.rt.letras.insert(uid.clone(), t); } ok };
        match js(&self.extra["juego"]["tipo"]).as_str() {
            "trivia" => {
                let j = &self.extra["juego"];
                let ops: Vec<String> = arr(&j["opciones"]).iter().map(|o| plano(&js(o))).collect();
                let k = plano(txt.trim_start_matches('!').trim_end_matches([')', '.']));
                let cual = if k.len() == 1 { let c = k.as_bytes()[0]; if (b'a'..=b'd').contains(&c) { Some((c - b'a') as usize) } else if (b'1'..=b'4').contains(&c) { Some((c - b'1') as usize) } else { None } } else { ops.iter().position(|o| *o == k) };
                let Some(i) = cual.filter(|i| *i < ops.len()) else { return false };
                if j["sec"]["probaron"].get(&uid).is_some() { return true; }
                let bien = n0(&j["sec"]["bien"]) as usize == i;
                self.extra["juego"]["sec"]["probaron"][&uid] = json!(i);
                self.extra["juego"]["respuestas"] = jn(n0(&self.extra["juego"]["respuestas"]) + 1.0);
                if bien { self.juego_fin(Some(u)); } else { broadcast(self.juego_vista()); }
                true
            }
            "ahorcado" => {
                let palabra = js(&self.extra["juego"]["sec"]["palabra"]); let k = plano(txt);
                if k.chars().count() > 1 { if k == plano(&palabra) { self.juego_fin(Some(u)); return true; } return false; }
                let Some(c) = k.chars().next().filter(|c| c.is_alphabetic()) else { return false };
                let letra = c.to_uppercase().to_string();
                if arr(&self.extra["juego"]["usadas"]).iter().any(|x| js(x) == letra) || !espera(self, 2500) { return true; }
                let premio = n0(&self.extra["juego"]["premio"]);
                let j = &mut self.extra["juego"];
                ensure_arr(j, "usadas").push(json!(letra));
                let mut hay = 0;
                for (i, x) in palabra.chars().enumerate() { if plano(&x.to_string()) == c.to_string() { j["letras"][i] = json!(x.to_string()); hay += 1; } }
                if hay == 0 { j["fallos"] = jn(n0(&j["fallos"]) + 1.0); }
                j["ult"] = json!({ "nick": u["nick"], "avatar": u["avatar"], "letra": letra, "bien": hay > 0 });
                if arr(&j["letras"]).iter().all(truthy) { self.juego_fin(Some(u)); return true; }
                if n0(&j["fallos"]) as usize >= FALLOS { self.juego_fin(None); return true; }
                if hay > 0 { let p = (premio / 10.0).floor(); if p > 0.0 { self.add_points(u, p, "juego: letra acertada", 0.0, 0.0, false); } }
                broadcast(self.juego_vista());
                true
            }
            _ => {
                let Ok(n) = txt.trim_start_matches('!').parse::<i64>() else { return false };
                let max = n0(&self.extra["juego"]["hasta"]) as i64;
                if n < 1 || n > max { return false; }
                if !espera(self, 1500) { return true; }
                let num = n0(&self.extra["juego"]["sec"]["num"]) as i64;
                self.extra["juego"]["n"] = jn(n0(&self.extra["juego"]["n"]) + 1.0);
                if n == num { self.juego_fin(Some(u)); return true; }
                let j = &mut self.extra["juego"];
                if n < num { j["lo"] = json!((n0(&j["lo"]) as i64).max(n + 1)); } else { j["hi"] = json!((n0(&j["hi"]) as i64).min(n - 1)); }
                let l = ensure_arr(j, "intentos"); l.insert(0, json!({ "nick": u["nick"], "avatar": u["avatar"], "n": n, "mas": n < num })); l.truncate(5);
                broadcast(self.juego_vista());
                true
            }
        }
    }
    /// Termina: enseña la respuesta y, si alguien acertó, le da el premio.
    fn juego_fin(&mut self, u: Option<&Value>) {
        if !truthy(&self.extra["juego"]["activo"]) { return; }
        let tipo = js(&self.extra["juego"]["tipo"]);
        let premio = n0(&self.extra["juego"]["premio"]);
        let j = &mut self.extra["juego"];
        j["activo"] = json!(false); j["acabo"] = json!(now_ms()); j["quita"] = json!(now_ms() + RESULTADO);
        let resp = match tipo.as_str() {
            "trivia" => { let i = n0(&j["sec"]["bien"]) as usize; j["bien"] = json!(i); js(&j["opciones"][i]) }
            "ahorcado" => { let p = js(&j["sec"]["palabra"]); j["letras"] = json!(p.chars().map(|c| c.to_string()).collect::<Vec<_>>()); p }
            _ => js(&j["sec"]["num"]),
        };
        j["respuesta"] = json!(resp);
        if let Some(u) = u {
            j["ganador"] = json!({ "id": u["id"], "nick": u["nick"], "avatar": u["avatar"] });
            let uid = js(&u["id"]);
            let dados = if premio > 0.0 { self.add_points(u, premio, &format!("juego: {}", nombre(&tipo)), 0.0, 0.0, true) } else { 0.0 };
            self.extra["juego"]["premio"] = jn(dados);
            if self.cfg["points"].get(&uid).is_some() { let x = &mut self.cfg["points"][&uid]; x["gana"] = jn(n0(&x["gana"]) + 1.0); }
            let g = ensure_obj(&mut self.extra, "ganadores"); g[&uid] = json!({ "nick": u["nick"], "avatar": u["avatar"], "n": jn(n0(&g[&uid]["n"]) + 1.0) });
            log(format!("{}: gana {} ({resp})", nombre(&tipo), js(&u["nick"])));
            self.bot("juegoGana", json!({ "juego": nombre(&tipo), "amount": jn(dados), "respuesta": resp }), u);
            let r = self.juego_cfg()["rule"].clone();
            if truthy(&r) { self.run_rule(&r, Some(json!({ "type": "chat", "user": u, "comment": "" }))); }
        } else { log(format!("{}: nadie acertó ({resp})", nombre(&tipo))); }
        self.rt.juego = now_ms();
        broadcast(self.juego_vista());
    }
    pub fn juego_para(&mut self) { self.juego_fin(None); }
    /// Cada segundo: se acabó el tiempo.
    pub fn juego_tick(&mut self) { if truthy(&self.extra["juego"]["activo"]) && now_ms() as f64 >= n0(&self.extra["juego"]["fin"]) { self.juego_fin(None); } }
    /// Cada 10 s: empieza uno solo si toca.
    pub fn juego_auto(&mut self) {
        let c = self.juego_cfg().clone();
        if !truthy(&c["auto"]) || !crate::sesion::en_vivo() || self.pausa || truthy(&self.extra["juego"]["activo"]) { return; }
        let cada = (nd(&c["cada"], 20.0).max(2.0) * 60_000.0) as i64;
        if self.rt.juego == 0 { self.rt.juego = now_ms(); return; }
        if now_ms() - self.rt.juego < cada { return; }
        self.rt.juego = now_ms();
        let l: Vec<String> = arr(&c["tipos"]).iter().map(js).collect();
        let t = if l.is_empty() { "azar".to_string() } else { l[rand_idx(l.len())].clone() };
        if let Err(e) = self.juego_empieza(&t) { log(format!("✖ Juego: {e}")); }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn st() -> State { let mut s = crate::state::nuevo(crate::store::defaults()); s.stats = crate::engine::cero(); s }
    fn di(s: &mut State, uid: &str, t: &str) -> bool { s.rt.letras.clear(); s.touch(&json!({ "id": uid, "nick": uid, "avatar": "" })); s.juego_chat(&json!({ "type": "chat", "user": { "id": uid, "nick": uid, "avatar": "" }, "comment": t })) }

    #[test]
    fn las_preguntas_y_palabras_estan_bien() {
        assert!(TRIVIA.len() >= 100, "{}", TRIVIA.len()); assert!(PALABRAS.len() >= 100, "{}", PALABRAS.len());
        let mut vistas = std::collections::HashSet::new();
        for q in TRIVIA.iter() {
            let v: Vec<String> = arr(q).iter().map(js).collect();
            assert_eq!(v.len(), 5, "{q}"); assert!(v[0].chars().count() <= 110, "larga: {}", v[0]); assert!(v[0].starts_with('¿') && v[0].ends_with('?'), "{}", v[0]);
            let o: std::collections::HashSet<_> = v[1..].iter().map(|x| plano(x)).collect(); assert_eq!(o.len(), 4, "opciones repetidas: {q}");
            assert!(v[1..].iter().all(|x| x.chars().count() <= 28), "opción larga: {q}"); assert!(vistas.insert(plano(&v[0])), "repetida: {}", v[0]);
        }
        for p in PALABRAS.iter() { let n = js(&p[1]).chars().count(); assert!((3..=18).contains(&n), "{p}"); assert!(js(&p[1]).chars().all(|c| c.is_alphabetic() || c == ' '), "{p}"); assert!(vistas.insert(plano(&js(&p[1]))), "repetida: {p}"); }
    }

    #[tokio::test]
    async fn trivia() {
        let mut s = st(); s.juego_empieza("trivia").unwrap();
        assert!(s.juego_vista()["juego"].get("sec").is_none(), "la respuesta no sale");
        let bien = n0(&s.extra["juego"]["sec"]["bien"]) as usize; let mal = (bien + 1) % 4; let l = |i: usize| ["a", "B", "3", "D)"][i];
        assert!(!di(&mut s, "ana", "hola"), "un mensaje normal se lee"); assert!(di(&mut s, "ana", l(mal)));
        assert!(di(&mut s, "ana", l(bien))); assert!(truthy(&s.extra["juego"]["activo"]), "solo un intento por persona");
        assert!(di(&mut s, "leo", l(bien))); assert_eq!(s.extra["juego"]["ganador"]["id"], "leo");
        assert_eq!(n0(&s.cfg["points"]["leo"]["points"]), 100.0); assert_eq!(n0(&s.cfg["points"]["leo"]["gana"]), 1.0); assert!(!di(&mut s, "sol", "a"), "ya acabó");
        assert!(s.juego_empieza("trivia").is_ok()); assert!(s.juego_empieza("numero").is_err());
    }

    #[tokio::test]
    async fn ahorcado() {
        let mut s = st(); s.cfg["features"]["juegos"]["palabras"] = json!("Animal: Ñandú\n: x"); s.cfg["features"]["juegos"]["soloMias"] = json!(true);
        s.juego_empieza("ahorcado").unwrap();
        assert!(di(&mut s, "ana", "n")); assert_eq!(s.extra["juego"]["letras"], json!(["", "", "N", "", ""]), "la ñ no es n");
        assert!(di(&mut s, "ana", "z")); assert_eq!(n0(&s.extra["juego"]["fallos"]), 1.0);
        assert!(di(&mut s, "ana", "ú")); assert!(di(&mut s, "ana", "a")); assert!(di(&mut s, "ana", "d")); assert!(!di(&mut s, "leo", "perro"));
        assert!(di(&mut s, "leo", "Ñ")); assert_eq!(s.extra["juego"]["ganador"]["id"], "leo"); assert_eq!(s.extra["juego"]["respuesta"], "ÑANDÚ");
        s.juego_empieza("ahorcado").unwrap(); for l in ["q", "w", "x", "k", "y", "b", "c"] { di(&mut s, "ana", l); }
        assert!(!truthy(&s.extra["juego"]["activo"])); assert!(s.extra["juego"]["ganador"].is_null());
        s.juego_empieza("ahorcado").unwrap(); assert!(di(&mut s, "sol", "ñandu")); assert_eq!(s.extra["juego"]["ganador"]["id"], "sol");
    }

    #[tokio::test]
    async fn numero() {
        let mut s = st(); s.juego_empieza("numero").unwrap(); s.extra["juego"]["sec"]["num"] = json!(40);
        assert!(!di(&mut s, "ana", "500")); assert!(!di(&mut s, "ana", "hola 5")); assert!(di(&mut s, "ana", "50")); assert!(di(&mut s, "leo", "20"));
        assert_eq!((n0(&s.extra["juego"]["lo"]), n0(&s.extra["juego"]["hi"])), (21.0, 49.0)); assert_eq!(s.extra["juego"]["intentos"][0]["mas"], true);
        assert!(di(&mut s, "ana", "40")); assert_eq!(s.extra["juego"]["ganador"]["id"], "ana");
        s.juego_empieza("numero").unwrap(); s.extra["juego"]["fin"] = json!(0); s.juego_tick(); assert!(!truthy(&s.extra["juego"]["activo"]));
    }
}
