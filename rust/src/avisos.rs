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
/// Lo que se cuenta al terminar: solo cifras y los nombres que ya se vieron en el live.
fn texto_resumen(f: &Value) -> Value {
    let n = |k: &str| crate::features::group_es(n0(&f["stats"][k])); let m = ((n0(&f["fin"]) - n0(&f["ini"])) / 60_000.0).round() as i64;
    let dura = if m >= 60 { format!("{} h {} min", m / 60, m % 60) } else { format!("{m} min") };
    let mut l = vec![format!("**Live terminado** · {dura}"), format!("{} viendo a la vez · {} likes · {} monedas · {} seguidores nuevos", n("peakViewers"), n("likes"), n("coins"), n("follows"))];
    // Un nombre con asteriscos o guiones bajos cambiaría el formato del mensaje.
    let limpio = |s: String| s.chars().filter(|c| !"*_~`|>@#[]()".contains(*c)).take(32).collect::<String>();
    let top: Vec<String> = arr(&f["top"]).iter().take(3).map(|u| format!("{} ({})", limpio(js(&u["nick"])), crate::features::group_es(n0(&u["v"])))).collect();
    if !top.is_empty() { l.push(format!("Gracias a {}", top.join(", "))); }
    json!({ "content": cut(&l.join("\n"), 1900), "allowed_mentions": { "parse": [] } })
}
pub fn resumen(c: &Value, f: Value) {
    if !truthy(&c["resumen"]) || !vale(&js(&c["url"])) { return; }
    let c = c.clone();
    tokio::spawn(async move { match envia(&c, &texto_resumen(&f)).await { Ok(()) => log("Discord: resumen del live enviado"), Err(e) => log(format!("✖ Discord: {e}")) } });
}
async fn manda(c: &Value, canales: &[(String, String)]) -> anyhow::Result<()> { envia(c, &mensaje(c, canales)).await }
async fn envia(c: &Value, m: &Value) -> anyhow::Result<()> {
    let u = js(&c["url"]); let u = u.trim();
    if !vale(u) { anyhow::bail!("Pega el enlace del webhook de Discord"); }
    // El error de red llevaría dentro el enlace, que es secreto.
    let r = http().post(u).timeout(std::time::Duration::from_secs(12)).json(m).send().await.map_err(|_| anyhow::anyhow!("No se pudo conectar con Discord"))?;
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
    fn el_resumen_no_menciona_ni_rompe_el_formato() {
        let m = texto_resumen(&json!({ "ini": 0, "fin": 5_400_000, "stats": { "likes": 12500, "coins": 3400, "follows": 12, "peakViewers": 87 }, "top": [{ "nick": "**Ana** @everyone", "v": 1200 }] }));
        assert_eq!(m["content"], "**Live terminado** · 1 h 30 min\n87 viendo a la vez · 12.500 likes · 3400 monedas · 12 seguidores nuevos\nGracias a Ana everyone (1200)"); assert_eq!(m["allowed_mentions"]["parse"], json!([]));
    }
    #[test]
    fn el_mensaje_no_menciona_a_nadie_sin_permiso() {
        let l = [("tiktok".to_string(), "ana".to_string()), ("kick".to_string(), "ana".to_string())];
        let m = mensaje(&json!({ "texto": "Hola @everyone" }), &l);
        assert_eq!(m["allowed_mentions"]["parse"], json!([])); assert_eq!(m["content"], "Hola @everyone\nhttps://www.tiktok.com/@ana/live\nhttps://kick.com/ana");
        assert_eq!(mensaje(&json!({ "mencion": true }), &l[..1])["content"], "@everyone ¡@ana está en directo! Ven a verlo:\nhttps://www.tiktok.com/@ana/live");
    }
}
