//! Moderar el chat: borrar un mensaje, silenciar un rato, bloquear o que la voz no lea a alguien.
//! Siempre actúa en LiveTok (overlays, voz, reglas y comandos). En Twitch, además, si la cuenta vinculada dio permiso.
//! TikTok y Kick no dejan hacerlo gratis desde otro programa: para eso se abre su chat oficial (flotante.rs).
use crate::state::{broadcast, State, ST};
use crate::util::*;
use serde_json::{json, Value};

/// Lo máximo que deja Twitch: 14 días.
const TOPE_TWITCH: u64 = 1_209_600;

fn limpio(s: &str) -> String { s.trim().trim_start_matches('@').to_lowercase() }
fn vigente(x: &Value, t: i64) -> bool { let h = n0(&x["hasta"]) as i64; h == 0 || h > t }

impl State {
    pub fn silenciado(&self, user: &Value) -> bool {
        let l = arr(&self.cfg["settings"]["silenciados"]); if l.is_empty() { return false; }
        let (id, t) = (limpio(&js(&user["id"])), now_ms());
        l.iter().any(|x| js(&x["id"]) == id && vigente(x, t))
    }
    /// Lo que LiveTok no tiene en cuenta: todo lo de alguien bloqueado y los mensajes de alguien silenciado.
    pub fn fuera(&self, ev: &Value) -> bool {
        let t = js(&ev["type"]);
        t != "viewers" && (self.is_blocked(&ev["user"]) || (t == "chat" && self.silenciado(&ev["user"])))
    }
    fn moderados(&self) -> Value {
        let s = &self.cfg["settings"]; let t = now_ms();
        let nick = |id: &str| so(&self.cfg["points"][id]["nick"], id.split(':').next_back().unwrap_or(id));
        json!({
            "silenciados": arr(&s["silenciados"]).iter().filter(|x| vigente(x, t)).cloned().collect::<Vec<_>>(),
            "bloqueados": arr(&s["blocked"]).iter().map(|x| { let id = limpio(&js(x)); json!({ "id": id, "nick": nick(&id) }) }).collect::<Vec<_>>(),
            "sinVoz": arr(&self.cfg["features"]["tts"]["special"]).iter().filter(|x| x["allowed"] == json!(false) && truthy(&x["user"])).map(|x| { let id = limpio(&js(&x["user"])); json!({ "id": id, "nick": nick(&id) }) }).collect::<Vec<_>>(),
            "blocked": s["blocked"], "special": self.cfg["features"]["tts"]["special"],
        })
    }
    fn voz_de(&mut self, id: &str, on: bool) {
        let l = ensure_arr(&mut self.cfg["features"]["tts"], "special");
        let i = l.iter().position(|x| limpio(&js(&x["user"])) == id);
        match (i, on) {
            // Si solo estaba ahí para callarlo, se quita; si tenía una voz propia, se conserva.
            (Some(i), true) => if truthy(&l[i]["voice"]) { l[i]["allowed"] = json!(true); } else { l.remove(i); },
            (Some(i), false) => l[i]["allowed"] = json!(false),
            (None, false) => l.push(json!({ "user": id, "allowed": false, "voice": "", "rate": 0 })),
            (None, true) => {}
        }
    }
}

pub fn vista() -> Value { let v = ST.lock().moderados(); spread(&v, json!({ "twitch": crate::twitch::modera() })) }

/// Quita mensajes de la vista «En directo», del chat flotante y de los overlays: uno (`mid`) o todos los de una persona.
pub fn borra(mid: &str, id: &str) {
    if mid.is_empty() && id.is_empty() { return; }
    crate::vivo::borra(mid, id);
    broadcast(json!({ "kind": "borra", "mid": mid, "id": id }));
}
/// La plataforma avisa de que se borraron mensajes. `uid` es el número de usuario (TikTok y Twitch no dan el nombre).
pub fn borra_uid(uid: &str) { if uid.is_empty() || uid == "0" { return; } let id = crate::vivo::id_de(uid); borra("", &id); }

fn cuanto(s: i64) -> String {
    match s { x if x < 60 => format!("{x} s"), x if x < 3600 => format!("{} min", x / 60), 3600 => "1 hora".into(), x if x < 86400 => format!("{} horas", x / 3600), x => format!("{} días", x / 86400) }
}

pub async fn haz(b: &Value) -> anyhow::Result<Value> {
    let op = js(&b["op"]); let u = &b["user"]; let id = limpio(&js(&u["id"])); let mid = so(&b["mid"], "");
    let nick = so(&u["nick"], id.split(':').next_back().unwrap_or(""));
    let twitch = id.starts_with("twitch:");
    if op == "borrar" { if mid.is_empty() { anyhow::bail!("Ese mensaje ya no se puede borrar"); } }
    else if !truthy(&u["id"]) || id.is_empty() || id == "anonimo" { anyhow::bail!("No se sabe quién escribió ese mensaje"); }
    if truthy(&u["owner"]) && ["silenciar", "bloquear"].contains(&op.as_str()) { anyhow::bail!("Ese es tu propio canal"); }
    let seg = n0(&b["segundos"]).clamp(0.0, 31_536_000.0) as i64;

    // 1. En LiveTok, siempre y al momento.
    let mut texto = match op.as_str() {
        "borrar" => { borra(&mid, ""); "Mensaje borrado".to_string() }
        "silenciar" | "hablar" | "bloquear" | "desbloquear" | "voz" => {
            let mut st = ST.lock(); let t = now_ms();
            let r = match op.as_str() {
                "voz" => { let on = truthy(&b["on"]); st.voz_de(&id, on); if on { format!("La voz vuelve a leer a {nick}") } else { format!("La voz ya no lee a {nick}") } }
                "bloquear" | "desbloquear" => {
                    let l = ensure_arr(&mut st.cfg["settings"], "blocked"); l.retain(|x| limpio(&js(x)) != id);
                    if op == "bloquear" { l.push(json!(id)); format!("Bloqueaste a {nick}") } else { format!("{nick} ya no está en tu lista de bloqueados") }
                }
                _ => {
                    let l = ensure_arr(&mut st.cfg["settings"], "silenciados"); l.retain(|x| js(&x["id"]) != id && vigente(x, t));
                    if op == "hablar" { format!("{nick} puede volver a escribir") }
                    else { l.push(json!({ "id": id, "nick": nick, "hasta": if seg == 0 { 0 } else { t + seg * 1000 } })); if seg == 0 { format!("Silenciaste a {nick} hasta que lo quites") } else { format!("Silenciaste a {nick} {}", cuanto(seg)) } }
                }
            };
            crate::store::save_now(&st); drop(st);
            if ["silenciar", "bloquear"].contains(&op.as_str()) { borra("", &id); }
            if op != "hablar" && op != "desbloquear" && !(op == "voz" && truthy(&b["on"])) { crate::system::calla(&id); }
            r
        }
        _ => anyhow::bail!("Acción no válida"),
    };

    // 2. En Twitch, si se puede.
    let mut aviso = String::new();
    if twitch && op != "voz" {
        match crate::twitch::modera() {
            "si" => {
                let r = match op.as_str() {
                    "borrar" => crate::twitch::borra(&mid).await,
                    "silenciar" => crate::twitch::sanciona(u, Some(if seg == 0 { TOPE_TWITCH } else { (seg as u64).min(TOPE_TWITCH) })).await,
                    "bloquear" => crate::twitch::sanciona(u, None).await,
                    _ => crate::twitch::perdona(u).await,
                };
                match r {
                    Ok(()) => texto += if op == "silenciar" && seg == 0 { ", y 14 días en Twitch (el máximo)" } else { ", también en Twitch" },
                    Err(e) => aviso = format!("En Twitch no se pudo: {e}"),
                }
            }
            "permiso" => aviso = "Para que también valga en Twitch, desvincula tu cuenta en Inicio y vuelve a vincularla".into(),
            _ => aviso = "Para que también valga en Twitch, vincula tu cuenta en Inicio".into(),
        }
    }
    let v = vista();
    if op != "borrar" { broadcast(spread(&json!({ "kind": "moderados" }), v.clone())); }
    crate::state::log(format!("Moderación: {texto}{}", if aviso.is_empty() { String::new() } else { format!(". {aviso}") }));
    Ok(json!({ "texto": texto, "aviso": aviso, "moderados": v }))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn st() -> State { crate::state::nuevo(crate::store::defaults()) }
    #[test]
    fn silenciar_calla_el_chat_pero_no_los_regalos() {
        let mut s = st(); let u = json!({ "id": "Ana.1", "nick": "Ana" }); let ev = |t: &str| json!({ "type": t, "user": u });
        assert!(!s.fuera(&ev("chat")));
        s.cfg["settings"]["silenciados"] = json!([{ "id": "ana.1", "nick": "Ana", "hasta": now_ms() + 60_000 }]);
        assert!(s.fuera(&ev("chat"))); assert!(!s.fuera(&ev("gift"))); assert!(!s.fuera(&json!({ "type": "chat", "user": { "id": "luis" } })));
        // Se acaba solo; con 0 dura hasta que se quite.
        s.cfg["settings"]["silenciados"][0]["hasta"] = json!(now_ms() - 1); assert!(!s.fuera(&ev("chat")));
        s.cfg["settings"]["silenciados"][0]["hasta"] = json!(0); assert!(s.fuera(&ev("chat")));
        s.cfg["settings"]["blocked"] = json!(["@ANA.1"]); assert!(s.fuera(&ev("gift"))); assert!(!s.fuera(&ev("viewers")));
        assert_eq!(s.moderados()["bloqueados"][0]["id"], "ana.1");
    }
    #[test]
    fn la_voz_propia_no_se_pierde() {
        let mut s = st();
        s.voz_de("ana", false); assert_eq!(s.moderados()["sinVoz"][0]["id"], "ana");
        s.voz_de("ana", true); assert!(arr(&s.cfg["features"]["tts"]["special"]).is_empty());
        s.cfg["features"]["tts"]["special"] = json!([{ "user": "@Luis", "allowed": true, "voice": "tiktok:es_mx_002", "rate": 0 }]);
        s.voz_de("luis", false); s.voz_de("luis", true);
        assert_eq!(s.cfg["features"]["tts"]["special"], json!([{ "user": "@Luis", "allowed": true, "voice": "tiktok:es_mx_002", "rate": 0 }]));
    }
    #[test]
    fn tiempos() { assert_eq!((cuanto(300), cuanto(3600), cuanto(7200), cuanto(1_209_600)), ("5 min".into(), "1 hora".into(), "2 horas".into(), "14 días".into())); }
}
