//! Cuenta LiveTok: inicio de sesión con Google (Supabase Auth) y ajustes en la nube.
//!
//! Seguridad:
//! - En la app solo va la clave PÚBLICA de Supabase (anon). Quién puede leer o escribir cada fila lo decide el
//!   servidor con RLS: cada usuario solo ve y cambia su propia fila (ver supabase/ajustes.sql).
//! - El inicio de sesión se hace en el navegador del sistema con PKCE (el código que vuelve no sirve sin el
//!   verificador, que nunca sale de este PC) y un estado de un solo uso que caduca en 10 minutos.
//! - La sesión se guarda cifrada con DPAPI de Windows: solo este usuario de Windows en este PC puede leerla.
//! - A la nube solo suben ajustes, reglas, perfiles, metas y ruletas. Nunca contraseñas, tokens, la sesión del
//!   bot de TikTok, la clave de red local ni los puntos de la comunidad.
//! - Las rutas de la cuenta solo responden desde este PC (nunca desde otro equipo de la red).
use crate::state::{broadcast, log, ST};
use crate::store;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::path::PathBuf;

/// Proyecto de Supabase (la URL y la clave anon son públicas por diseño; la clave service_role NUNCA va aquí).
/// Si publicas tu propia versión, crea tu proyecto con los archivos de supabase/ y pon aquí sus datos.
pub const SUPABASE_URL: &str = "https://njywardkqjymedespvqu.supabase.co";
pub const SUPABASE_ANON: &str = "sb_publishable_IgXlguBswOEWjDCIUa4UEA_5eTEZrjO";
/// Clave de formulario de Web3Forms (pública por diseño: solo permite enviar comentarios a su dueño). Cámbiala en tu propia versión.
pub const WEB3FORMS_KEY: &str = "ac30c199-5c7f-4226-94b6-9cc2f9e2dd83";

const TABLE: &str = "user_settings";
const MAX_BYTES: usize = 1_500_000;

struct Pending { verifier: String, state: String, at: i64 }
struct Inner { session: Value, pending: Option<Pending>, last_hash: String, conflict: Value, busy: bool, error: String }
static S: Lazy<Mutex<Inner>> = Lazy::new(|| Mutex::new(Inner { session: Value::Null, pending: None, last_hash: String::new(), conflict: Value::Null, busy: false, error: String::new() }));

pub fn configured() -> bool { !SUPABASE_URL.is_empty() && !SUPABASE_ANON.is_empty() }
fn file() -> PathBuf { store::data_dir().join("account.bin") }

// ---------------------------------------------------------------------
// DPAPI: cifra con la clave del usuario de Windows (otra cuenta o PC no puede descifrarlo).
// ---------------------------------------------------------------------
#[cfg(windows)]
mod dpapi {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB};
    const ENTROPY: &[u8] = b"LiveTok-cuenta-v1";
    const UI_FORBIDDEN: u32 = 0x1;
    fn blob(b: &[u8]) -> CRYPT_INTEGER_BLOB { CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 } }
    unsafe fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        v
    }
    pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
        let (i, e) = (blob(data), blob(ENTROPY));
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        unsafe { if CryptProtectData(&i, std::ptr::null(), &e, std::ptr::null(), std::ptr::null(), UI_FORBIDDEN, &mut out) == 0 { return None; } Some(take(out)) }
    }
    pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
        let (i, e) = (blob(data), blob(ENTROPY));
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        unsafe { if CryptUnprotectData(&i, std::ptr::null_mut(), &e, std::ptr::null(), std::ptr::null(), UI_FORBIDDEN, &mut out) == 0 { return None; } Some(take(out)) }
    }
}
#[cfg(not(windows))]
mod dpapi { pub fn protect(_: &[u8]) -> Option<Vec<u8>> { None } pub fn unprotect(_: &[u8]) -> Option<Vec<u8>> { None } }

fn save_session(s: &Value) {
    if s.is_null() { let _ = std::fs::remove_file(file()); return; }
    if let Some(enc) = dpapi::protect(s.to_string().as_bytes()) {
        let tmp = file().with_extension("bin.tmp");
        if std::fs::write(&tmp, enc).is_ok() { let _ = std::fs::rename(&tmp, file()); }
    }
}
fn load_session() -> Value {
    std::fs::read(file()).ok().and_then(|b| dpapi::unprotect(&b)).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null)
}
fn set_session(v: Value) { save_session(&v); S.lock().session = v; }
fn session() -> Value { S.lock().session.clone() }
pub fn logged_in() -> bool { truthy(&session()["refresh"]) }

// ---------------------------------------------------------------------
// Estado para el panel (nunca incluye tokens).
// ---------------------------------------------------------------------
pub fn status() -> Value {
    let s = S.lock();
    let ses = &s.session;
    json!({
        "configured": configured(), "loggedIn": truthy(&ses["refresh"]),
        "email": ses["user"]["email"], "name": ses["user"]["name"], "avatar": ses["user"]["avatar"],
        "autoSync": ses["autoSync"] != json!(false), "lastSync": ses["lastSync"], "lastDevice": ses["lastDevice"],
        "conflict": s.conflict, "busy": s.busy, "error": s.error, "waiting": s.pending.is_some(),
        "feedback": !WEB3FORMS_KEY.is_empty(), "feedbackKey": WEB3FORMS_KEY,
    })
}
fn push() { broadcast(json!({ "kind": "account", "account": status() })); }
fn set_error(e: impl std::fmt::Display) { S.lock().error = e.to_string(); push(); }

pub fn init() {
    if !configured() { return; }
    S.lock().session = load_session();
    // Sincronización automática: cada 20 s sube los cambios (solo si cambió algo de lo que se sincroniza).
    tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_secs(8)).await;
        loop {
            if logged_in() && session()["autoSync"] != json!(false) && S.lock().conflict.is_null() { let _ = auto_upload().await; }
            tokio::time::sleep(std::time::Duration::from_secs(20)).await;
        }
    });
}

// ---------------------------------------------------------------------
// Inicio de sesión (PKCE en el navegador del sistema)
// ---------------------------------------------------------------------
pub fn redirect(port: u16) -> String { format!("http://127.0.0.1:{port}/auth/callback") }

pub fn login_url(port: u16) -> anyhow::Result<String> {
    if !configured() { anyhow::bail!("Las cuentas todavía no están activadas en esta versión de LiveTok."); }
    use base64::Engine; use sha2::{Digest, Sha256};
    let verifier = rand_b64url(48); let state = rand_b64url(18);
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let back = format!("{}?st={}", redirect(port), state);
    S.lock().pending = Some(Pending { verifier, state, at: now_ms() });
    S.lock().error.clear();
    let q = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("provider", "google").append_pair("redirect_to", &back)
        .append_pair("code_challenge", &challenge).append_pair("code_challenge_method", "s256").finish();
    push();
    Ok(format!("{SUPABASE_URL}/auth/v1/authorize?{q}"))
}

fn user_of(r: &Value) -> Value {
    let u = &r["user"]; let m = &u["user_metadata"];
    json!({ "id": u["id"], "email": u["email"], "name": if truthy(&m["full_name"]) { m["full_name"].clone() } else { m["name"].clone() }, "avatar": m["avatar_url"] })
}
fn token_session(r: &Value, keep: &Value) -> Value {
    let mut s = if keep.is_object() { keep.clone() } else { json!({}) };
    s["access"] = r["access_token"].clone(); s["refresh"] = r["refresh_token"].clone();
    s["exp"] = jn(now_ms() as f64 + n0(&r["expires_in"]) * 1000.0 - 60_000.0);
    if r["user"].is_object() { s["user"] = user_of(r); }
    s
}
async fn auth_post(path: &str, body: Value) -> anyhow::Result<Value> {
    let r = http().post(format!("{SUPABASE_URL}/auth/v1/{path}")).header("apikey", SUPABASE_ANON).json(&body)
        .timeout(std::time::Duration::from_secs(20)).send().await?;
    let st = r.status(); let j: Value = r.json().await.unwrap_or(Value::Null);
    if !st.is_success() { anyhow::bail!("{}", if truthy(&j["error_description"]) { js(&j["error_description"]) } else if truthy(&j["msg"]) { js(&j["msg"]) } else { format!("error {}", st.as_u16()) }); }
    Ok(j)
}

/// Vuelta del navegador: ?code=…&st=…  (o ?error=… si el usuario canceló).
pub async fn callback(code: &str, st: &str, error: &str) -> anyhow::Result<()> {
    let p = S.lock().pending.take();
    let Some(p) = p else { anyhow::bail!("No había ningún inicio de sesión en curso. Vuelve a pulsar «Iniciar sesión con Google» en LiveTok.") };
    if !error.is_empty() { push(); anyhow::bail!("Inicio de sesión cancelado."); }
    if code.is_empty() || st.is_empty() || !same(st, &p.state) || now_ms() - p.at > 10 * 60_000 { push(); anyhow::bail!("La respuesta no es válida o caducó. Vuelve a intentarlo desde LiveTok."); }
    let r = auth_post("token?grant_type=pkce", json!({ "auth_code": code, "code_verifier": p.verifier })).await;
    let r = match r { Ok(r) => r, Err(e) => { set_error(&e); return Err(e); } };
    let ses = token_session(&r, &json!({ "autoSync": true }));
    set_session(ses);
    log(format!("👤 Sesión iniciada: {}", js(&session()["user"]["email"])));
    S.lock().error.clear();
    first_sync().await;
    push();
    Ok(())
}

/// Token de acceso válido (lo renueva si caducó). Si la sesión ya no vale, se cierra.
async fn access() -> anyhow::Result<(String, String)> {
    let s = session();
    if !truthy(&s["refresh"]) { anyhow::bail!("No has iniciado sesión"); }
    if (now_ms() as f64) < n0(&s["exp"]) { return Ok((js(&s["access"]), js(&s["user"]["id"]))); }
    match auth_post("token?grant_type=refresh_token", json!({ "refresh_token": s["refresh"] })).await {
        Ok(r) => { let n = token_session(&r, &s); set_session(n.clone()); Ok((js(&n["access"]), js(&n["user"]["id"]))) }
        Err(e) => {
            // Token revocado o caducado: se cierra la sesión local (los ajustes del PC no se tocan).
            if e.to_string().to_lowercase().contains("invalid") || e.to_string().contains("400") { set_session(Value::Null); push(); }
            Err(anyhow::anyhow!("La sesión caducó, vuelve a iniciar sesión ({e})"))
        }
    }
}

// ---------------------------------------------------------------------
// Puente con Roblox (funciones rbx_* de Supabase)
// ---------------------------------------------------------------------
/// Solo para pruebas en este PC: LIVETOK_RELAY=http://127.0.0.1:PUERTO usa un puente local de mentira, sin cuenta.
fn test_relay() -> Option<String> { std::env::var("LIVETOK_RELAY").ok().filter(|u| u.starts_with("http://127.0.0.1:")) }
pub fn bridge_ready() -> bool { test_relay().is_some() || logged_in() }
pub async fn rpc(name: &str, body: Value) -> anyhow::Result<Value> {
    let (base, tok) = match test_relay() { Some(u) => (u, String::new()), None => (SUPABASE_URL.to_string(), access().await?.0) };
    let mut rq = http().post(format!("{base}/rest/v1/rpc/{name}")).header("apikey", SUPABASE_ANON).json(&body).timeout(std::time::Duration::from_secs(12));
    if !tok.is_empty() { rq = rq.bearer_auth(tok); }
    let r = rq.send().await?;
    let st = r.status(); let j: Value = r.json().await.unwrap_or(Value::Null);
    if st.as_u16() == 404 { anyhow::bail!("Esta función todavía no está activada en el servidor de LiveTok"); }
    if !st.is_success() { anyhow::bail!("{}", if truthy(&j["message"]) { js(&j["message"]) } else { format!("error {}", st.as_u16()) }); }
    Ok(j)
}

/// Igual que `rpc`, pero sirve también sin cuenta (el servidor decide qué deja ver a cada quien).
pub async fn rpc_open(name: &str, body: Value) -> anyhow::Result<Value> {
    if bridge_ready() { return rpc(name, body).await; }
    rpc_anon(name, body).await
}
/// Sin identificarse aunque haya sesión: para lo que es igual para todos.
pub async fn rpc_anon(name: &str, body: Value) -> anyhow::Result<Value> {
    let base = test_relay().unwrap_or_else(|| SUPABASE_URL.to_string());
    let r = http().post(format!("{base}/rest/v1/rpc/{name}")).header("apikey", SUPABASE_ANON).json(&body).timeout(std::time::Duration::from_secs(12)).send().await?;
    let st = r.status(); let j: Value = r.json().await.unwrap_or(Value::Null);
    if st.as_u16() == 404 { anyhow::bail!("Esta función todavía no está activada en el servidor de LiveTok"); }
    if !st.is_success() { anyhow::bail!("{}", if truthy(&j["message"]) { js(&j["message"]) } else { format!("error {}", st.as_u16()) }); }
    Ok(j)
}
pub fn logged_in_or_test() -> bool { bridge_ready() }

pub async fn logout() {
    if let Ok((tok, _)) = access().await {
        let _ = http().post(format!("{SUPABASE_URL}/auth/v1/logout?scope=local")).header("apikey", SUPABASE_ANON).bearer_auth(tok)
            .timeout(std::time::Duration::from_secs(10)).send().await;
    }
    set_session(Value::Null);
    { let mut s = S.lock(); s.conflict = Value::Null; s.last_hash.clear(); s.error.clear(); }
    log("👤 Sesión cerrada");
    push();
}

// ---------------------------------------------------------------------
// Qué se sincroniza (lista blanca) y qué se queda SIEMPRE en este PC
// ---------------------------------------------------------------------
const SYNC_KEYS: [&str; 6] = ["profiles", "activeProfile", "goals", "wheels", "settings", "features"];
/// Datos privados o propios de este PC: no suben nunca y, al bajar, se conservan los del PC.
const LOCAL_ONLY: [&[&str]; 16] = [
    &["settings", "flotante"], &["settings", "privacidad"], &["settings", "apiKey"], &["settings", "rcon"], &["settings", "obs", "password"], &["settings", "lan"], &["settings", "agent"],
    &["settings", "server"], &["features", "chatbot", "sessionId"], &["features", "chatbot", "ttTargetIdc"],
    &["features", "streamerbot", "password"], &["features", "eventApi"], &["settings", "discord"], &["settings", "fuera"], &["settings", "mcDonde"], &["settings", "luces"],
];
fn secret_key(k: &str) -> bool {
    let k = k.to_lowercase();
    ["password", "pass", "token", "secret", "sessionid", "apikey", "refresh", "access", "cookie", "auth"].iter().any(|x| k == *x) || k.ends_with("auth") || k.ends_with("token")
}
fn strip_secrets(v: &mut Value) {
    match v {
        Value::Object(m) => { m.retain(|k, _| !secret_key(k)); for x in m.values_mut() { strip_secrets(x); } }
        Value::Array(a) => for x in a { strip_secrets(x) },
        _ => {}
    }
}
fn remove_path(v: &mut Value, p: &[&str]) {
    if p.len() == 1 { if let Some(m) = v.as_object_mut() { m.remove(p[0]); } return; }
    if let Some(x) = v.get_mut(p[0]) { remove_path(x, &p[1..]); }
}
fn get_path<'a>(v: &'a Value, p: &[&str]) -> Option<&'a Value> { p.iter().try_fold(v, |acc, k| acc.get(*k)) }
fn set_path(v: &mut Value, p: &[&str], val: Value) {
    let mut cur = v;
    for k in &p[..p.len() - 1] { if !cur[*k].is_object() { cur[*k] = json!({}); } cur = &mut cur[*k]; }
    cur[p[p.len() - 1]] = val;
}
pub fn sanitize(cfg: &Value) -> Value {
    let mut out = json!({});
    for k in SYNC_KEYS { out[k] = cfg[k].clone(); }
    for p in LOCAL_ONLY { remove_path(&mut out, p); }
    strip_secrets(&mut out["settings"]); strip_secrets(&mut out["features"]);
    out
}
fn hash(v: &Value) -> String { use sha2::{Digest, Sha256}; format!("{:x}", Sha256::digest(v.to_string().as_bytes())) }
fn device() -> String { cut(&std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into()), 40) }

// ---------------------------------------------------------------------
// Nube (PostgREST con RLS)
// ---------------------------------------------------------------------
async fn remote() -> anyhow::Result<Option<Value>> {
    let (tok, uid) = access().await?;
    let r = http().get(format!("{SUPABASE_URL}/rest/v1/{TABLE}")).header("apikey", SUPABASE_ANON).bearer_auth(tok)
        .query(&[("select", "data,updated_at,device,app_version"), ("user_id", &format!("eq.{uid}"))])
        .timeout(std::time::Duration::from_secs(25)).send().await?;
    let st = r.status(); let j: Value = r.json().await.unwrap_or(Value::Null);
    if !st.is_success() { anyhow::bail!("No se pudo leer la nube ({})", if truthy(&j["message"]) { js(&j["message"]) } else { st.as_u16().to_string() }); }
    Ok(arr(&j).first().cloned())
}
async fn upload_data(data: &Value) -> anyhow::Result<Value> {
    let size = data.to_string().len();
    if size > MAX_BYTES { anyhow::bail!("Tus ajustes ocupan demasiado para la nube ({} KB, máximo {} KB)", size / 1024, MAX_BYTES / 1024); }
    let (tok, uid) = access().await?;
    let r = http().post(format!("{SUPABASE_URL}/rest/v1/{TABLE}?on_conflict=user_id")).header("apikey", SUPABASE_ANON).bearer_auth(tok)
        .header("Prefer", "resolution=merge-duplicates,return=representation")
        .json(&json!({ "user_id": uid, "data": data, "device": device(), "app_version": crate::server::app_version() }))
        .timeout(std::time::Duration::from_secs(30)).send().await?;
    let st = r.status(); let j: Value = r.json().await.unwrap_or(Value::Null);
    if !st.is_success() { anyhow::bail!("No se pudo guardar en la nube ({})", if truthy(&j["message"]) { js(&j["message"]) } else { st.as_u16().to_string() }); }
    Ok(arr(&j).first().cloned().unwrap_or(Value::Null))
}
fn mark_synced(updated_at: &Value, dev: &Value, h: String) {
    let mut s = session();
    if s.is_null() { return; }
    s["lastSync"] = updated_at.clone(); s["lastDevice"] = dev.clone();
    set_session(s);
    let mut i = S.lock(); i.last_hash = h; i.conflict = Value::Null; i.error.clear();
}

/// Sube los ajustes de este PC (sustituye los de la nube).
pub async fn upload() -> anyhow::Result<()> {
    let data = { let st = ST.lock(); sanitize(&st.cfg) };
    let row = upload_data(&data).await?;
    mark_synced(&row["updated_at"], &row["device"], hash(&data));
    log("☁ Ajustes guardados en tu cuenta");
    push();
    Ok(())
}

/// Aplica los ajustes de la nube en este PC (conserva los datos privados y propios de este PC).
pub async fn download() -> anyhow::Result<()> {
    let Some(row) = remote().await? else { anyhow::bail!("Tu cuenta todavía no tiene ajustes guardados") };
    let mut data = row["data"].clone();
    if !data.is_object() || !data["profiles"].is_array() { anyhow::bail!("Los ajustes de la nube no son válidos"); }
    strip_secrets(&mut data["settings"]); strip_secrets(&mut data["features"]);
    {
        let mut st = ST.lock();
        let local = st.cfg.clone();
        crate::copias::antes(&local);
        for k in SYNC_KEYS { if !data[k].is_null() { st.cfg[k] = if local[k].is_object() && data[k].is_object() { store::merge(local[k].clone(), data[k].clone()) } else { data[k].clone() }; } }
        store::tts_by_platform(&mut st.cfg["features"]["tts"]);
        // Lo privado y lo propio de este PC se queda como estaba.
        for p in LOCAL_ONLY { match get_path(&local, p) { Some(v) => set_path(&mut st.cfg, p, v.clone()), None => remove_path(&mut st.cfg, p) } }
        restore_secrets(&local["settings"], &mut st.cfg["settings"]);
        restore_secrets(&local["features"], &mut st.cfg["features"]);
        let act = js(&st.cfg["activeProfile"]);
        if !arr(&st.cfg["profiles"]).iter().any(|p| js(&p["id"]) == act) { st.cfg["activeProfile"] = st.cfg["profiles"][0]["id"].clone(); }
        store::save_now(&st);
    }
    crate::hotkeys_changed();
    let h = { let st = ST.lock(); hash(&sanitize(&st.cfg)) };
    mark_synced(&row["updated_at"], &row["device"], h);
    log("☁ Ajustes de tu cuenta aplicados en este PC");
    broadcast(json!({ "kind": "reload" }));
    push();
    Ok(())
}
/// Vuelve a poner en `dst` las claves secretas que tenía este PC (las de la nube nunca las traen).
fn restore_secrets(src: &Value, dst: &mut Value) {
    if let (Some(s), true) = (src.as_object(), dst.is_object()) {
        for (k, v) in s {
            if secret_key(k) { dst[k] = v.clone(); } else if v.is_object() && dst[k].is_object() { restore_secrets(v, &mut dst[k]); }
        }
    }
}

/// Al iniciar sesión: si la cuenta ya tiene ajustes, el panel pregunta qué hacer; si no, se suben los de este PC.
async fn first_sync() {
    S.lock().busy = true;
    let r = remote().await;
    S.lock().busy = false;
    match r {
        Ok(Some(row)) => { S.lock().conflict = json!({ "updated_at": row["updated_at"], "device": row["device"], "first": true }); }
        Ok(None) => { if let Err(e) = upload().await { set_error(e); } }
        Err(e) => set_error(e),
    }
}

/// Subida automática: solo si cambió algo y nadie subió algo más nuevo desde otro PC.
async fn auto_upload() -> anyhow::Result<()> {
    let data = { let st = ST.lock(); sanitize(&st.cfg) };
    let h = hash(&data);
    if h == S.lock().last_hash { return Ok(()); }
    let r = remote().await;
    let row = match r { Ok(r) => r, Err(e) => { set_error(&e); return Err(e); } };
    if let Some(row) = row {
        let mine = session()["lastSync"].clone();
        if truthy(&mine) && row["updated_at"] != mine {
            S.lock().conflict = json!({ "updated_at": row["updated_at"], "device": row["device"], "first": false });
            push();
            return Ok(());
        }
        if !truthy(&mine) { S.lock().conflict = json!({ "updated_at": row["updated_at"], "device": row["device"], "first": true }); push(); return Ok(()); }
    }
    if let Err(e) = upload().await { set_error(&e); return Err(e); }
    Ok(())
}

pub fn set_auto(on: bool) { let mut s = session(); if s.is_null() { return; } s["autoSync"] = json!(on); set_session(s); push(); }

/// Borra los ajustes guardados en la nube y cierra la sesión.
pub async fn delete_cloud() -> anyhow::Result<()> {
    let (tok, uid) = access().await?;
    let r = http().delete(format!("{SUPABASE_URL}/rest/v1/{TABLE}")).header("apikey", SUPABASE_ANON).bearer_auth(tok)
        .query(&[("user_id", format!("eq.{uid}"))]).timeout(std::time::Duration::from_secs(20)).send().await?;
    if !r.status().is_success() { anyhow::bail!("No se pudieron borrar los datos de la nube ({})", r.status().as_u16()); }
    log("☁ Datos de la nube borrados");
    logout().await;
    Ok(())
}
