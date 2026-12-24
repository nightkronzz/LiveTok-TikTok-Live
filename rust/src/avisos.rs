//! Aviso en Discord al empezar un live, con el webhook que pone el usuario en Ajustes.
use crate::state::{log, ST};
use crate::store;
use crate::util::*;
use once_cell::sync::Lazy;
use serde_json::{json, Value};

/// Si el live se corta y vuelve como otro, no se avisa dos veces.
const DESCANSO: i64 = 30 * 60_000;

/// Solo webhooks de Discord: el enlace no puede servir para mandar datos a otro sitio.
pub fn vale(u: &str) -> bool {
    static R: Lazy<regex::Regex> = Lazy::new(|| regex::Regex::new(r"^https://(?:ptb\.|canary\.)?discord(?:app)?\.com/api/(?:v\d+/)?webhooks/\d{15,22}/[\w-]{40,100}$").unwrap());
    R.is_match(u.trim())
}
fn enlace(p: &str, u: &str) -> String { match p { "kick" => format!("https://kick.com/{u}"), "twitch" => format!("https://www.twitch.tv/{u}"), _ => format!("https://www.tiktok.com/@{u}/live") } }
/// El mensaje que se manda. Las menciones solo funcionan si el usuario lo eligió.
fn mensaje(c: &Value, canales: &[(String, String)]) -> Value {
    let links = canales.iter().map(|(p, u)| enlace(p, u)).collect::<Vec<_>>().join("\n");
    let canal = canales.first().map(|x| format!("@{}", x.1)).unwrap_or_default();
    let mut t = so(&c["texto"], "¡{canal} está en directo! Ven a verlo:\n{enlace}").replace("{canal}", &canal).replace("{enlace}", &links);
    if !t.contains("http") && !links.is_empty() { t = format!("{t}\n{links}"); }
    let todos = truthy(&c["mencion"]);
    if todos { t = format!("@everyone {t}"); }
    json!({ "content": cut(&t, 1900), "allowed_mentions": { "parse": if todos { json!(["everyone"]) } else { json!([]) } } })
}
async fn manda(c: &Value, canales: &[(String, String)]) -> anyhow::Result<()> {
    let u = js(&c["url"]); let u = u.trim();
    if !vale(u) { anyhow::bail!("Pega el enlace del webhook de Discord"); }
    // El error de red llevaría dentro el enlace, que es secreto.
    let r = http().post(u).timeout(std::time::Duration::from_secs(12)).json(&mensaje(c, canales)).send().await.map_err(|_| anyhow::anyhow!("No se pudo conectar con Discord"))?;
    match r.status().as_u16() { 200..=299 => Ok(()), 401 | 404 => anyhow::bail!("Discord dice que ese webhook ya no existe"), 429 => anyhow::bail!("Discord pide esperar un poco"), n => anyhow::bail!("Discord respondió con el error {n}") }
}
fn canal_de_ajustes() -> Vec<(String, String)> {
    let u = so(&ST.lock().cfg["settings"]["username"], ""); let u = u.trim().trim_start_matches('@').to_string();
    vec![("tiktok".into(), if u.is_empty() { "tu_canal".into() } else { u })]
}
pub async fn prueba(v: &Value) -> anyhow::Result<()> { let c = spread(&ST.lock().cfg["settings"]["discord"], v.clone()); manda(&c, &canal_de_ajustes()).await }

/// Empezó un live: se espera un poco por si se transmite en más de una plataforma.
pub fn live() {
    if !truthy(&ST.lock().cfg["settings"]["discord"]["enabled"]) { return; }
    tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_secs(20)).await;
        let canales: Vec<(String, String)> = crate::vivo::channels().iter().map(|c| (js(&c["p"]), js(&c["u"]))).collect();
        if canales.is_empty() { return; }
        let c = { let mut st = ST.lock(); if now_ms() - (n0(&st.cfg["discordUlt"]) as i64) < DESCANSO { return; } st.cfg["discordUlt"] = json!(now_ms()); store::save(); st.cfg["settings"]["discord"].clone() };
        match manda(&c, &canales).await { Ok(()) => log("Discord: aviso de que estás en directo enviado"), Err(e) => log(format!("✖ Discord: {e}")) }
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn solo_discord() {
        let t = "a".repeat(68);
        for si in [format!("https://discord.com/api/webhooks/123456789012345678/{t}"), format!("https://ptb.discord.com/api/v10/webhooks/123456789012345678/{t} ")] { assert!(vale(&si), "{si}"); }
        for no in [format!("https://discord.com.evil.net/api/webhooks/123456789012345678/{t}"), format!("http://discord.com/api/webhooks/123456789012345678/{t}"), format!("https://discord.com/api/webhooks/123456789012345678/{t}?x=1"), format!("https://discord.com/api/webhooks/%2e%2e/{t}"), String::new()] { assert!(!vale(&no), "{no}"); }
    }
    #[test]
    fn el_mensaje_no_menciona_a_nadie_sin_permiso() {
        let l = [("tiktok".to_string(), "ana".to_string()), ("kick".to_string(), "ana".to_string())];
        let m = mensaje(&json!({ "texto": "Hola @everyone" }), &l);
        assert_eq!(m["allowed_mentions"]["parse"], json!([])); assert_eq!(m["content"], "Hola @everyone\nhttps://www.tiktok.com/@ana/live\nhttps://kick.com/ana");
        assert_eq!(mensaje(&json!({ "mencion": true }), &l[..1])["content"], "@everyone ¡@ana está en directo! Ven a verlo:\nhttps://www.tiktok.com/@ana/live");
    }
}
