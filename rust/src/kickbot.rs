//! Escribir en el chat de Kick con su API oficial (docs.kick.com). Cada persona crea su propia aplicación gratuita en
//! kick.com/settings/developer y da permiso una vez (OAuth con PKCE). Las claves se guardan solo en este PC
//! (kick-auth.json en la carpeta de datos): no van a la nube ni a las copias.
use crate::state::log;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::time::Duration;

const PERMISOS: &str = "user:read channel:read chat:write";
/// pending: permisos a medias (state → verificador). canal: el número del canal al que se escribe, si no es el propio.
struct B { auth: Value, pending: Vec<(String, String)>, canal: Option<(String, u64)> }
static KB: Lazy<Mutex<B>> = Lazy::new(|| Mutex::new(B { auth: Value::Null, pending: vec![], canal: None }));
/// Para no renovar el permiso dos veces a la vez: Kick anula el anterior.
static RENUEVA: Lazy<tokio::sync::Mutex<()>> = Lazy::new(|| tokio::sync::Mutex::new(()));

fn ruta() -> std::path::PathBuf { crate::store::data_dir().join("kick-auth.json") }
pub fn carga() { if let Some(v) = std::fs::read_to_string(ruta()).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) { KB.lock().auth = v; } }
fn guarda(v: Value) { let _ = std::fs::write(ruta(), serde_json::to_string_pretty(&v).unwrap_or_default()); KB.lock().auth = v; }
/// En las pruebas se puede usar un Kick de mentira en este PC.
fn de_mentira() -> Option<String> { if cfg!(feature = "prueba") { std::env::var("LIVETOK_KICK").ok() } else { None } }
fn base(oficial: &str) -> String { de_mentira().unwrap_or_else(|| oficial.into()) }
/// Abre la página del permiso en el navegador de este PC.
pub fn abre(u: &str) { if de_mentira().is_none() { let _ = tauri_plugin_opener::open_url(u, None::<&str>); } }
fn id_kick() -> String { base("https://id.kick.com") }
fn api() -> String { base("https://api.kick.com") }
pub fn vuelta() -> String { format!("http://localhost:{}/kick/callback", crate::server::port()) }

pub fn cuenta() -> Option<String> { let b = KB.lock(); if truthy(&b.auth["refresh"]) { Some(js(&b.auth["slug"])) } else { None } }
pub fn vista() -> Value { let app = { let b = KB.lock(); truthy(&b.auth["id"]) && truthy(&b.auth["secreto"]) }; json!({ "account": cuenta(), "app": app, "vuelta": vuelta() }) }

/// Guarda los datos de la aplicación (si vienen) y da la dirección para aceptar el permiso.
pub fn empieza(id: &str, secreto: &str) -> anyhow::Result<String> {
    let (id, secreto) = (id.trim(), secreto.trim());
    if !id.is_empty() || !secreto.is_empty() {
        if id.is_empty() || secreto.is_empty() { anyhow::bail!("Pega los dos datos de tu aplicación de Kick: Client ID y Client Secret"); }
        guarda(json!({ "id": id, "secreto": secreto }));
    }
    let a = KB.lock().auth.clone();
    if !truthy(&a["id"]) || !truthy(&a["secreto"]) { anyhow::bail!("Falta el Client ID y el Client Secret de tu aplicación de Kick"); }
    use base64::Engine; use sha2::{Digest, Sha256};
    let (verifica, state) = (rand_b64url(48), rand_b64url(16));
    let reto = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifica.as_bytes()));
    { let mut b = KB.lock(); b.pending.push((state.clone(), verifica)); let n = b.pending.len(); if n > 5 { b.pending.drain(0..n - 5); } }
    let q = url::form_urlencoded::Serializer::new(String::new()).append_pair("response_type", "code").append_pair("client_id", &js(&a["id"])).append_pair("redirect_uri", &vuelta())
        .append_pair("scope", PERMISOS).append_pair("code_challenge", &reto).append_pair("code_challenge_method", "S256").append_pair("state", &state).finish();
    Ok(format!("{}/oauth/authorize?{q}", id_kick()))
}
async fn pide(form: Vec<(&str, String)>) -> anyhow::Result<Value> {
    let r = http().post(format!("{}/oauth/token", id_kick())).form(&form).timeout(Duration::from_secs(20)).send().await?;
    let st = r.status(); let j: Value = r.json().await.unwrap_or(Value::Null);
    if !st.is_success() || !truthy(&j["access_token"]) {
        let e = [&j["error_description"], &j["message"], &j["error"]].into_iter().find(|x| truthy(x)).map(js).unwrap_or_else(|| st.as_u16().to_string());
        anyhow::bail!(if e == "invalid_client" { "Kick no reconoce esa aplicación: revisa el Client ID y el Client Secret".to_string() } else { format!("Kick no dio el permiso ({e})") });
    }
    Ok(j)
}
fn con_permiso(a: &Value, r: &Value) -> Value {
    spread(a, json!({ "access": r["access_token"], "refresh": if truthy(&r["refresh_token"]) { r["refresh_token"].clone() } else { a["refresh"].clone() }, "exp": now_ms() as f64 + nd(&r["expires_in"], 3600.0) * 1000.0 - 60_000.0 }))
}
/// Vuelta del navegador después de aceptar.
pub async fn termina(code: &str, state: &str, error: &str) -> anyhow::Result<String> {
    if error == "access_denied" { anyhow::bail!("Cancelaste el permiso en Kick. Vuelve a LiveTok y pulsa «Vincular» otra vez."); }
    if !error.is_empty() { anyhow::bail!("Kick respondió: {error}"); }
    let v = { let mut b = KB.lock(); b.pending.iter().position(|(s, _)| same(s, state)).map(|i| b.pending.remove(i).1) };
    let Some(v) = v.filter(|_| !code.is_empty()) else { anyhow::bail!("Este enlace ya no vale. Vuelve a LiveTok y pulsa «Vincular» otra vez.") };
    let a = KB.lock().auth.clone();
    let r = pide(vec![("grant_type", "authorization_code".into()), ("client_id", js(&a["id"])), ("client_secret", js(&a["secreto"])), ("redirect_uri", vuelta()), ("code_verifier", v), ("code", code.into())]).await?;
    let n = con_permiso(&a, &r);
    let c = canales(&js(&n["access"]), None).await?;
    let slug = so(&c["slug"], ""); let Some(num) = c["broadcaster_user_id"].as_u64().filter(|_| !slug.is_empty()) else { anyhow::bail!("Kick no dijo cuál es tu canal. Vuelve a intentarlo.") };
    guarda(spread(&n, json!({ "slug": slug, "canal": num })));
    log(format!("Kick: cuenta vinculada ({slug})"));
    Ok(slug)
}
/// Quita el permiso y las claves de la aplicación.
pub fn quita() { let mut b = KB.lock(); b.auth = Value::Null; b.pending.clear(); b.canal = None; drop(b); let _ = std::fs::remove_file(ruta()); }

async fn permiso(renueva: bool) -> anyhow::Result<String> {
    let viejo = KB.lock().auth.clone();
    if !truthy(&viejo["refresh"]) { anyhow::bail!("vincula tu cuenta de Kick en Comandos"); }
    if !renueva && (now_ms() as f64) < n0(&viejo["exp"]) { return Ok(js(&viejo["access"])); }
    let _g = RENUEVA.lock().await;
    let a = KB.lock().auth.clone();
    if a["access"] != viejo["access"] && truthy(&a["access"]) { return Ok(js(&a["access"])); }
    let r = pide(vec![("grant_type", "refresh_token".into()), ("client_id", js(&a["id"])), ("client_secret", js(&a["secreto"])), ("refresh_token", js(&a["refresh"]))]).await?;
    let n = con_permiso(&a, &r); let t = js(&n["access"]); guarda(n); Ok(t)
}
/// Datos de un canal; sin nombre, el de la cuenta vinculada.
async fn canales(tok: &str, slug: Option<&str>) -> anyhow::Result<Value> {
    let mut q = http().get(format!("{}/public/v1/channels", api())).bearer_auth(tok).timeout(Duration::from_secs(15)); if let Some(s) = slug { q = q.query(&[("slug", s)]); }
    let r = q.send().await?; let st = r.status().as_u16(); let j: Value = r.json().await.unwrap_or(Value::Null);
    if st != 200 { anyhow::bail!("Kick respondió {st}"); }
    arr(&j["data"]).first().cloned().ok_or_else(|| anyhow::anyhow!("Kick no encuentra el canal"))
}
fn como_slug(s: &str) -> String { crate::kick::slug_of(s).replace('_', "-") }
/// A qué canal se escribe: el que está conectado, que puede no ser el de la cuenta (un bot aparte).
async fn canal(tok: &str) -> anyhow::Result<u64> {
    let a = KB.lock().auth.clone(); let c = como_slug(&so(&crate::platforms::status("kick")["channel"], ""));
    if c.is_empty() || c == como_slug(&js(&a["slug"])) { return a["canal"].as_u64().ok_or_else(|| anyhow::anyhow!("vuelve a vincular tu cuenta de Kick")); }
    if let Some((s, n)) = &KB.lock().canal { if *s == c { return Ok(*n); } }
    let n = canales(tok, Some(&c)).await?["broadcaster_user_id"].as_u64().ok_or_else(|| anyhow::anyhow!("Kick no encuentra el canal"))?;
    KB.lock().canal = Some((c, n)); Ok(n)
}
pub async fn escribe(texto: &str) -> anyhow::Result<()> {
    let texto = cut(&texto.split_whitespace().collect::<Vec<_>>().join(" "), 500);
    for intento in 0..2 {
        let tok = permiso(intento > 0).await?; let n = canal(&tok).await?;
        let r = http().post(format!("{}/public/v1/chat", api())).bearer_auth(&tok).json(&json!({ "broadcaster_user_id": n, "content": texto, "type": "user" })).timeout(Duration::from_secs(15)).send().await?;
        let st = r.status().as_u16(); let j: Value = r.json().await.unwrap_or(Value::Null);
        match st {
            200..=299 if j["data"]["is_sent"] != json!(false) => return Ok(()),
            200..=299 => anyhow::bail!("no publicó el mensaje"),
            401 if intento == 0 => continue,
            401 => anyhow::bail!("el permiso caducó: vuelve a vincular tu cuenta de Kick"),
            403 => anyhow::bail!("no deja escribir en ese canal con esta cuenta"),
            429 => anyhow::bail!("pide ir más despacio"),
            _ => anyhow::bail!("respondió {st}{}", if truthy(&j["message"]) { format!(" ({})", cut(&js(&j["message"]), 120)) } else { String::new() }),
        }
    }
    Ok(())
}
