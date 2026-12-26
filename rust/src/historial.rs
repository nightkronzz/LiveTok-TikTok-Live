//! Historial de lives: un resumen de cada directo en historial.json (contadores, los que más apoyaron, el mejor momento,
//! los clips y la gráfica de espectadores). Con eso se hacen la imagen del resumen y la comparación con los anteriores.
use crate::state::{broadcast, log, State, ST};
use crate::store;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::path::PathBuf;

const MAXIMO: usize = 300;
/// Menos que esto no cuenta como live (se conectó y se fue).
const MINIMO: i64 = 60_000;

fn file() -> PathBuf { store::data_dir().join("historial.json") }
static H: Lazy<Mutex<Vec<Value>>> = Lazy::new(|| Mutex::new(std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()));
fn escribe(l: &[Value]) {
    let tmp = file().with_extension("json.tmp");
    if let Ok(s) = serde_json::to_vec(l) { if std::fs::write(&tmp, s).is_ok() { let _ = std::fs::rename(&tmp, file()); } }
}

fn mejores(m: &serde_json::Map<String, Value>, k: &str, base: &Value, n: usize) -> Vec<Value> {
    let mut l: Vec<(f64, &String, &Value)> = m.iter().map(|(id, u)| (n0(&u[k]) - n0(&base[id]), id, u)).filter(|x| x.0 > 0.0).collect();
    l.sort_by(|a, b| b.0.total_cmp(&a.0)); l.truncate(n);
    l.into_iter().map(|(v, id, u)| json!({ "id": id, "nick": u["nick"], "avatar": u["avatar"], "v": jn(v) })).collect()
}
/// Deja la gráfica en unos 60 puntos (el más alto de cada tramo).
fn resume(p: &[(i64, f64)]) -> Vec<Value> {
    let paso = p.len().div_ceil(60).max(1);
    p.chunks(paso).map(|c| json!([c[0].0, jn(c.iter().map(|x| x.1).fold(0.0, f64::max))])).collect()
}

impl State {
    /// Empieza un live de verdad (sesion.rs): a partir de aquí hay algo que resumir.
    pub fn live_empieza(&mut self) {
        self.historial_guarda();
        let t = now_ms();
        self.extra["vivoIni"] = json!(t); self.extra["vivoFin"] = json!(t);
        self.rt.vistos.clear();
        for k in ["momento", "minuto", "clips", "base", "acabado", "retos", "clanes", "ganadores", "tiempo"] { if let Some(m) = self.extra.as_object_mut() { m.remove(k); } }
        // Si los contadores no se reinician, se apunta de cuánto partían para que el resumen sea solo de este live.
        if self.stats.as_object().map_or(false, |m| m.values().any(|v| n0(v) > 0.0)) {
            let saca = |m: &serde_json::Map<String, Value>, k: &str| Value::Object(m.iter().map(|(id, u)| (id.clone(), u[k].clone())).collect());
            self.extra["base"] = json!({ "stats": self.stats, "coins": saca(&self.top_gifters, "coins"), "likes": saca(&self.top_likers, "likes") });
        }
        self.dia_de_live();
        self.momento_live("empieza");
        crate::sesion::toca();
    }
    /// Cada 10 s mientras se está en directo.
    pub fn live_sigue(&mut self) { if n0(&self.extra["vivoIni"]) > 0.0 { self.extra["vivoFin"] = json!(now_ms()); if let Some(m) = self.extra.as_object_mut() { m.remove("acabado"); } } }
    /// Se vuelve a conectar al mismo live. Si mientras tanto se empezó de cero, lo que queda se apunta como otro.
    pub fn live_vuelve(&mut self) { if n0(&self.extra["vivoIni"]) <= 0.0 { self.extra["vivoIni"] = json!(now_ms()); } self.live_sigue(); }
    /// Terminó: se guarda y se ofrece el resumen.
    pub fn live_acaba(&mut self) {
        if truthy(&self.extra["acabado"]) { return; }
        self.extra["acabado"] = json!(true);
        self.momento_live("acaba");
        if let Some(id) = self.historial_guarda() { log("Live terminado: el resumen está listo en «Mis lives»"); broadcast(json!({ "kind": "resumen", "id": id })); if let Some(f) = self.live_foto() { crate::avisos::resumen(&self.cfg["settings"]["discord"], f); } }
        crate::sesion::toca();
    }
    /// Resumen del live de ahora (o del último, si todavía no empezó otro).
    pub fn live_foto(&self) -> Option<Value> {
        let e = &self.extra; let ini = n0(&e["vivoIni"]) as i64;
        if ini <= 0 { return None; }
        let base = &e["base"]; let mut s = self.stats.clone();
        if base.is_object() { for k in ["likes", "coins", "follows", "shares", "gifts", "joins", "subs", "chats", "redeems", "raids"] { s[k] = jn((n0(&s[k]) - n0(&base["stats"][k])).max(0.0)); } }
        let p: Vec<(i64, f64)> = crate::vivo::puntos().into_iter().filter(|x| x.0 >= ini - 30_000).collect();
        if base.is_object() { s["peakViewers"] = jn(p.iter().map(|x| x.1).fold(0.0, f64::max)); }
        let con: Vec<f64> = p.iter().map(|x| x.1).filter(|v| *v > 0.0).collect();
        s["media"] = jn(if con.is_empty() { 0.0 } else { (con.iter().sum::<f64>() / con.len() as f64).round() });
        Some(json!({ "id": ini, "ini": ini, "fin": (n0(&e["vivoFin"]) as i64).max(ini), "canal": self.cfg["settings"]["username"], "stats": s,
            "top": mejores(&self.top_gifters, "coins", &base["coins"], 10), "likes": mejores(&self.top_likers, "likes", &base["likes"], 5),
            "donadores": mejores(&self.top_gifters, "coins", &base["coins"], usize::MAX).len(),
            "fieles": arr(&self.fieles("live", "tiempo", "", 5)["list"]).iter().map(|u| json!({ "id": u["id"], "nick": u["nick"], "avatar": u["avatar"], "v": u["tiempo"] })).collect::<Vec<_>>(), "momento": e["momento"], "clips": if e["clips"].is_array() { e["clips"].clone() } else { json!([]) }, "puntos": resume(&p) }))
    }
    /// Escribe o actualiza el resumen de este live. Devuelve su número si había algo que guardar.
    pub fn historial_guarda(&mut self) -> Option<i64> {
        let f = self.live_foto()?;
        let s = &f["stats"]; let algo = ["likes", "coins", "chats", "follows", "joins", "peakViewers"].iter().any(|k| n0(&s[*k]) > 0.0);
        if n0(&f["fin"]) - n0(&f["ini"]) < MINIMO as f64 || !algo { return None; }
        let id = n0(&f["id"]) as i64;
        let mut l = H.lock();
        match l.iter_mut().find(|x| x["id"] == f["id"]) { Some(x) => *x = f, None => l.push(f) }
        let n = l.len(); if n > MAXIMO { l.drain(0..n - MAXIMO); }
        escribe(&l);
        Some(id)
    }
}

/// La lista, del más nuevo al más antiguo, sin lo que solo se ve al abrir uno.
pub fn lista() -> Value {
    Value::Array(H.lock().iter().rev().map(|x| json!({ "id": x["id"], "ini": x["ini"], "fin": x["fin"], "canal": x["canal"], "stats": x["stats"], "donadores": x["donadores"], "top": arr(&x["top"]).iter().take(3).collect::<Vec<_>>(), "clips": arr(&x["clips"]).len() })).collect())
}
fn dura(x: &Value) -> f64 { (n0(&x["fin"]) - n0(&x["ini"])).max(0.0) }
const COMPARA: [&str; 8] = ["coins", "gifts", "likes", "follows", "shares", "chats", "peakViewers", "media"];
/// Un live con lo que necesita su página: el anterior y la media de los cinco de antes.
fn completo(x: &Value, l: &[Value]) -> Value {
    let antes: Vec<&Value> = l.iter().filter(|y| n0(&y["id"]) < n0(&x["id"])).collect();
    let ult = &antes[antes.len().saturating_sub(5)..];
    let mut media = json!({});
    if !ult.is_empty() {
        for k in COMPARA { media[k] = jn((ult.iter().map(|y| n0(&y["stats"][k])).sum::<f64>() / ult.len() as f64).round()); }
        media["dura"] = jn((ult.iter().map(|y| dura(y)).sum::<f64>() / ult.len() as f64).round());
    }
    let mut records: Vec<&str> = COMPARA.into_iter().filter(|k| antes.len() >= 2 && n0(&x["stats"][*k]) > antes.iter().map(|y| n0(&y["stats"][*k])).fold(0.0, f64::max)).collect();
    if antes.len() >= 2 && dura(x) > antes.iter().map(|y| dura(y)).fold(0.0, f64::max) { records.push("dura"); }
    json!({ "live": x, "anterior": antes.last().map(|y| json!({ "id": y["id"], "ini": y["ini"], "fin": y["fin"], "stats": y["stats"] })), "media": if ult.is_empty() { Value::Null } else { media }, "cuantos": ult.len(), "records": records })
}
pub fn ver(id: &str) -> anyhow::Result<Value> {
    if id == "actual" {
        let (f, vivo) = { let st = ST.lock(); (st.live_foto(), !truthy(&st.extra["acabado"])) };
        let l = H.lock().clone();
        let Some(f) = f.or_else(|| l.last().cloned()) else { return Ok(json!({ "live": null })) };
        return Ok(spread(&completo(&f, &l), json!({ "ahora": vivo && crate::sesion::en_vivo() })));
    }
    let l = H.lock();
    l.iter().find(|x| js(&x["id"]) == id).map(|x| completo(x, &l)).ok_or_else(|| anyhow::anyhow!("Ese live ya no está en el historial"))
}
pub fn borra(id: &str) { let mut l = H.lock(); l.retain(|x| js(&x["id"]) != id); escribe(&l); }

/// ¿Es un clip que guardó LiveTok? Solo esos se pueden enseñar en la carpeta.
pub fn es_clip(ruta: &str) -> bool {
    let esta = |l: &Value| arr(l).iter().any(|c| !ruta.is_empty() && so(&c["ruta"], "") == ruta);
    esta(&ST.lock().extra["clips"]) || H.lock().iter().any(|x| esta(&x["clips"]))
}

// ---------- fotos de perfil ----------
/// De dónde se aceptan: solo las redes de las que LiveTok recibe eventos.
fn foto_ok(u: &str) -> bool {
    let Ok(u) = url::Url::parse(u) else { return false };
    let h = u.host_str().unwrap_or("").to_lowercase();
    let de = |d: &str| h == d || h.ends_with(&format!(".{d}"));
    u.scheme() == "https" && u.port().is_none() && u.username().is_empty()
        && ["tiktokcdn.com", "tiktokcdn-us.com", "tiktokcdn-eu.com", "ttwstatic.com", "ibyteimg.com", "byteimg.com", "muscdn.com", "files.kick.com", "static-cdn.jtvnw.net"].iter().any(|d| de(d))
}
/// La foto pasa por aquí para poder dibujarla en la imagen del resumen (el navegador no deja usar imágenes de otra web).
pub async fn foto(u: &str) -> anyhow::Result<(String, Vec<u8>)> {
    if !foto_ok(u) { anyhow::bail!("Foto no permitida"); }
    static C: Lazy<reqwest::Client> = Lazy::new(|| reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(std::time::Duration::from_secs(8)).build().expect("http"));
    let mut r = C.get(u).send().await?.error_for_status()?;
    let tipo = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").split(';').next().unwrap_or("").to_string();
    if !["image/jpeg", "image/png", "image/webp", "image/gif", "image/avif"].contains(&tipo.as_str()) { anyhow::bail!("No es una foto"); }
    let mut b = vec![];
    while let Some(c) = r.chunk().await? { b.extend_from_slice(&c); if b.len() > 2_000_000 { anyhow::bail!("Foto demasiado grande"); } }
    Ok((tipo, b))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn fotos_solo_de_sitios_conocidos() {
        for si in ["https://p16-sign-va.tiktokcdn.com/a.webp?x=1", "https://p77.tiktokcdn-us.com/a", "https://files.kick.com/i.png", "https://static-cdn.jtvnw.net/j.png"] { assert!(foto_ok(si), "{si}"); }
        for no in ["http://p16.tiktokcdn.com/a", "https://eviltiktokcdn.com/a", "https://tiktokcdn.com.evil.net/a", "https://127.0.0.1/a", "https://localhost/a", "https://p16.tiktokcdn.com:8443/a", "https://a@p16.tiktokcdn.com/", "file:///c:/x", "", "x"] { assert!(!foto_ok(no), "{no}"); }
    }
    #[test]
    fn compara_con_los_anteriores() {
        let v = |id: i64, c: i64, min: i64| json!({ "id": id, "ini": id, "fin": id + min * 60_000, "stats": { "coins": c, "likes": 10 } });
        let l = vec![v(1, 100, 10), v(2, 300, 30), v(3, 200, 20)];
        let r = completo(&v(4, 500, 25), &l);
        assert_eq!(r["anterior"]["id"], 3); assert_eq!(n0(&r["media"]["coins"]), 200.0); assert_eq!(r["records"], json!(["coins"])); assert_eq!(n0(&r["media"]["dura"]), 1_200_000.0);
        assert!(completo(&l[0], &l)["anterior"].is_null()); assert!(completo(&l[1], &l)["records"].as_array().unwrap().is_empty(), "con uno solo no hay récord");
    }
    #[test]
    fn un_live_empieza_termina_y_queda_guardado() {
        store::de_prueba();
        let mut st = crate::state::nuevo(store::defaults());
        let atras = |st: &mut State, min: i64| { let i = n0(&st.extra["vivoIni"]) as i64 - min * 60_000; st.extra["vivoIni"] = json!(i); i };
        // El primero: 500 monedas de Ana.
        st.live_empieza(); let uno = atras(&mut st, 20);
        st.stats["coins"] = json!(500); st.stats["likes"] = json!(40);
        st.top_gifters.insert("ana".into(), json!({ "nick": "Ana", "coins": 500 }));
        st.live_sigue(); st.live_acaba();
        let hay = |id: i64| H.lock().iter().find(|x| x["id"] == id).cloned();
        let a = hay(uno).expect("se guarda al terminar"); assert_eq!(n0(&a["stats"]["coins"]), 500.0); assert_eq!(a["top"][0]["nick"], "Ana"); assert!(n0(&a["fin"]) - n0(&a["ini"]) >= 1_200_000.0);
        let antes = H.lock().len(); st.live_acaba(); assert_eq!(H.lock().len(), antes, "terminar dos veces no lo repite");
        // El segundo sin reiniciar los tops: solo cuenta lo suyo.
        st.live_empieza(); assert!(!truthy(&st.extra["acabado"])); let dos = atras(&mut st, 5);
        st.stats["coins"] = json!(620); st.top_gifters.insert("ana".into(), json!({ "nick": "Ana", "coins": 510 })); st.top_gifters.insert("leo".into(), json!({ "nick": "Leo", "coins": 110 }));
        st.live_sigue(); st.live_acaba();
        let b = hay(dos).expect("el segundo también"); assert_eq!(n0(&b["stats"]["coins"]), 120.0); assert_eq!(b["top"][0]["nick"], "Leo"); assert_eq!(n0(&b["top"][1]["v"]), 10.0); assert_eq!(b["donadores"], 2);
        // Uno de medio minuto no se guarda.
        st.live_empieza(); let tres = n0(&st.extra["vivoIni"]) as i64; st.stats["coins"] = json!(900); st.live_sigue(); st.live_acaba(); assert!(hay(tres).is_none());
        borra(&uno.to_string()); borra(&dos.to_string()); assert!(hay(uno).is_none() && hay(dos).is_none());
    }
    #[test]
    fn la_grafica_se_resume() {
        let p: Vec<(i64, f64)> = (0..361).map(|i| (i, i as f64)).collect(); let r = resume(&p);
        assert!(r.len() <= 60, "{}", r.len()); assert_eq!(r[r.len() - 1][1], 360); assert!(resume(&[]).is_empty());
    }
}
