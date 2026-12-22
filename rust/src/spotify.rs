//! Peticiones de canciones con Spotify (OAuth PKCE, sin secreto de cliente).
//! Redirect URI: http://127.0.0.1:8787/spotify/callback · Para la cola Spotify exige Premium.
use crate::state::{broadcast, log, ST};
use crate::store;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};

const API: &str = "https://api.spotify.com/v1";
// pending: intentos de conexión abiertos (state → verificador). Se guardan varios por si pulsas «Conectar» más de una vez.
struct Inner { pending: Vec<(String, String)>, requests: Vec<Value>, current: Value, port: u16 }
static S: Lazy<Mutex<Inner>> = Lazy::new(|| Mutex::new(Inner { pending: vec![], requests: vec![], current: Value::Null, port: 8787 }));

fn conf() -> Value { ST.lock().cfg["features"]["spotify"].clone() }
fn auth() -> Value { ST.lock().cfg["spotifyAuth"].clone() }
fn set_auth(v: Value) { let mut st = ST.lock(); st.cfg["spotifyAuth"] = v; store::save_now(&st); }
fn redirect() -> String { format!("http://127.0.0.1:{}/spotify/callback", S.lock().port) }
pub fn connected() -> bool { truthy(&auth()["refresh"]) }

pub fn init(port: u16) {
    S.lock().port = port;
    tokio::spawn(async { loop { tokio::time::sleep(std::time::Duration::from_secs(5)).await; let _ = poll().await; } });
}

pub fn login_url() -> anyhow::Result<String> {
    let c = conf();
    let id = js(&c["clientId"]).trim().to_string();
    if !truthy(&c["clientId"]) || id.is_empty() { anyhow::bail!("Pega primero tu Client ID de Spotify"); }
    if id.len() != 32 || !id.chars().all(|ch| ch.is_ascii_hexdigit()) { anyhow::bail!("Ese Client ID no parece de Spotify: son 32 letras y números (cópialo de la app en developer.spotify.com)"); }
    use base64::Engine; use sha2::{Digest, Sha256};
    let verifier = rand_b64url(48); let state = rand_b64url(12);
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    { let mut s = S.lock(); s.pending.push((state.clone(), verifier)); let n = s.pending.len(); if n > 5 { s.pending.drain(0..n - 5); } }
    let q = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("client_id", &id).append_pair("response_type", "code").append_pair("redirect_uri", &redirect())
        .append_pair("code_challenge_method", "S256").append_pair("code_challenge", &challenge).append_pair("state", &state)
        .append_pair("scope", "user-read-playback-state user-modify-playback-state user-read-currently-playing").finish();
    Ok(format!("https://accounts.spotify.com/authorize?{q}"))
}

async fn token(body: Vec<(&str, String)>) -> anyhow::Result<Value> {
    let mut form = vec![("client_id".to_string(), js(&conf()["clientId"]).trim().to_string())];
    form.extend(body.into_iter().map(|(k, v)| (k.to_string(), v)));
    let r = http().post("https://accounts.spotify.com/api/token").form(&form).send().await?;
    let ok = r.status().is_success(); let st = r.status().as_u16();
    let j: Value = r.json().await.unwrap_or(Value::Null);
    if !ok { anyhow::bail!("Spotify: {}", if truthy(&j["error_description"]) { js(&j["error_description"]) } else if truthy(&j["error"]) { js(&j["error"]) } else { st.to_string() }); }
    Ok(j)
}
pub async fn callback(code: &str, state: &str, error: &str) -> anyhow::Result<()> {
    if error == "access_denied" { anyhow::bail!("Cancelaste el permiso en Spotify. Vuelve a LiveTok y pulsa «Conectar» otra vez."); }
    if !error.is_empty() { anyhow::bail!("Spotify respondió: {error}"); }
    let verifier = { let s = S.lock(); s.pending.iter().find(|(st, _)| st == state).map(|(_, v)| v.clone()) };
    let Some(verifier) = verifier.filter(|_| !code.is_empty()) else { anyhow::bail!("Este enlace de Spotify ya no vale (¿cerraste LiveTok o usaste un enlace antiguo?). Vuelve a LiveTok y pulsa «Conectar» otra vez.") };
    let r = token(vec![("grant_type", "authorization_code".into()), ("code", code.into()), ("redirect_uri", redirect()), ("code_verifier", verifier)]).await?;
    { S.lock().pending.clear(); }
    set_auth(json!({ "access": r["access_token"], "refresh": r["refresh_token"], "exp": now_ms() as f64 + n0(&r["expires_in"]) * 1000.0 - 60000.0 }));
    log("🎵 Spotify conectado");
    Ok(())
}
async fn access() -> anyhow::Result<String> {
    let a = auth();
    if !truthy(&a["refresh"]) { anyhow::bail!("Spotify no está conectado"); }
    if (now_ms() as f64) < n0(&a["exp"]) { return Ok(js(&a["access"])); }
    let r = token(vec![("grant_type", "refresh_token".into()), ("refresh_token", js(&a["refresh"]))]).await?;
    let refresh = if truthy(&r["refresh_token"]) { r["refresh_token"].clone() } else { a["refresh"].clone() };
    set_auth(json!({ "access": r["access_token"], "refresh": refresh, "exp": now_ms() as f64 + n0(&r["expires_in"]) * 1000.0 - 60000.0 }));
    Ok(js(&r["access_token"]))
}
async fn call(method: reqwest::Method, path: &str, query: &[(&str, &str)]) -> anyhow::Result<Value> {
    let tok = access().await?;
    let r = http().request(method, format!("{API}{path}")).query(query).bearer_auth(tok).header("content-length", "0").send().await?;
    if r.status().as_u16() == 204 { return Ok(Value::Null); }
    let ok = r.status().is_success(); let st = r.status().as_u16();
    let j: Value = r.json().await.unwrap_or(Value::Null);
    if !ok { anyhow::bail!(if js(&j["error"]["reason"]) == "PREMIUM_REQUIRED" { "Spotify Premium es necesario para la cola".to_string() } else if truthy(&j["error"]["message"]) { js(&j["error"]["message"]) } else { format!("Spotify {st}") }); }
    Ok(j)
}
pub fn logout() { set_auth(Value::Null); S.lock().current = Value::Null; push(); }

fn can_use(u: &Value) -> bool { let c = conf(); js(&c["who"]) == "all" || ST.lock().allowed(u, &js(&c["who"]), &Value::Null) }

pub async fn play(u: &Value, query: &str) -> anyhow::Result<Option<String>> {
    let c = conf();
    if !truthy(&c["playOn"]) || !connected() || !can_use(u) { return Ok(None); }
    if query.is_empty() { return Ok(Some("escribe el nombre de la canción".into())); }
    {
        let s = S.lock();
        let queued: Vec<&Value> = s.requests.iter().filter(|r| r["status"] == "cola").collect();
        if queued.len() as f64 >= nd(&c["maxQueue"], 20.0) { return Ok(Some("la cola está llena".into())); }
        if queued.iter().filter(|r| r["user"] == u["id"]).count() as f64 >= nd(&c["maxPerUser"], 3.0) { return Ok(Some("ya tienes muchas canciones en cola".into())); }
    }
    let res = call(reqwest::Method::GET, "/search", &[("q", query), ("type", "track"), ("limit", "5")]).await?;
    let Some(t) = arr(&res["tracks"]["items"]).iter().find(|x| truthy(&c["explicit"]) || !truthy(&x["explicit"])).cloned() else { return Ok(Some("no encontré esa canción".into())) };
    if n0(&c["playCost"]) > 0.0 {
        let mut st = ST.lock();
        if !st.charge(u, n0(&c["playCost"]), "canción") { let cur = js(&st.cfg["features"]["currency"]); return Ok(Some(format!("necesitas {} {cur}", js(&c["playCost"])))); }
    }
    call(reqwest::Method::POST, "/me/player/queue", &[("uri", &js(&t["uri"]))]).await?;
    let artist = arr(&t["artists"]).iter().map(|a| js(&a["name"])).collect::<Vec<_>>().join(", ");
    let image = arr(&t["album"]["images"]).last().map(|i| i["url"].clone()).unwrap_or(json!(""));
    let req = json!({ "id": uuid(), "user": u["id"], "nick": u["nick"], "uri": t["uri"], "name": t["name"], "artist": artist, "image": image, "status": "cola", "t": now_ms() });
    { let mut s = S.lock(); s.requests.push(req.clone()); if s.requests.len() > 200 { s.requests.remove(0); } }
    log(format!("🎵 {} pidió {} – {}", js(&u["nick"]), js(&req["name"]), artist));
    push();
    Ok(Some(format!("añadida: {} – {}", js(&req["name"]), artist)))
}
pub fn revoke(u: &Value) -> String {
    let mut s = S.lock();
    let Some(r) = s.requests.iter_mut().rev().find(|x| x["user"] == u["id"] && x["status"] == "cola") else { return "no tienes canciones en cola".into() };
    r["status"] = json!("revocada");
    let name = js(&r["name"]); drop(s); push();
    format!("quitada: {name}")
}
pub async fn skip(u: &Value) -> anyhow::Result<Option<String>> {
    let c = conf();
    if !truthy(&c["skipOn"]) || !connected() || !can_use(u) { return Ok(None); }
    if !truthy(&c["skipRequested"]) && S.lock().requests.iter().any(|r| r["status"] == "sonando") { return Ok(Some("no se pueden saltar canciones pedidas".into())); }
    if n0(&c["skipCost"]) > 0.0 {
        let mut st = ST.lock();
        if !st.charge(u, n0(&c["skipCost"]), "saltar canción") { let cur = js(&st.cfg["features"]["currency"]); return Ok(Some(format!("necesitas {} {cur}", js(&c["skipCost"])))); }
    }
    call(reqwest::Method::POST, "/me/player/next", &[]).await?;
    Ok(Some("canción saltada".into()))
}

async fn poll() -> anyhow::Result<()> {
    if !connected() { return Ok(()); }
    let p = call(reqwest::Method::GET, "/me/player/currently-playing", &[]).await.unwrap_or(Value::Null);
    let item = p["item"].clone();
    let uri = item["uri"].clone();
    let changed = { let s = S.lock(); uri != s.current["uri"] && !(uri.is_null() && s.current.is_null()) };
    if !changed { return Ok(()); }
    let mut skip_rev = false;
    {
        let mut s = S.lock();
        for r in s.requests.iter_mut() { if r["status"] == "sonando" { r["status"] = json!("reproducida"); } }
        let mut by = json!("");
        if let Some(r) = s.requests.iter_mut().find(|r| r["uri"] == uri && r["status"] == "cola") { r["status"] = json!("sonando"); by = r["nick"].clone(); }
        // Las canciones revocadas se saltan cuando les toca.
        if let Some(r) = s.requests.iter_mut().find(|r| r["uri"] == uri && r["status"] == "revocada") { r["status"] = json!("saltada"); skip_rev = true; }
        s.current = if item.is_null() { Value::Null } else { json!({
            "uri": uri, "name": item["name"], "artist": arr(&item["artists"]).iter().map(|a| js(&a["name"])).collect::<Vec<_>>().join(", "),
            "image": arr(&item["album"]["images"]).last().map(|i| i["url"].clone()).unwrap_or(json!("")), "by": by
        }) };
    }
    if skip_rev { tokio::spawn(async { let _ = call(reqwest::Method::POST, "/me/player/next", &[]).await; }); }
    push();
    Ok(())
}

pub fn state() -> Value {
    let s = S.lock();
    let n = s.requests.len();
    json!({ "connected": connected(), "redirect": format!("http://127.0.0.1:{}/spotify/callback", s.port), "current": s.current,
        "queue": s.requests.iter().filter(|r| r["status"] == "cola").cloned().collect::<Vec<_>>(),
        "history": s.requests[n.saturating_sub(50)..].iter().rev().cloned().collect::<Vec<_>>() })
}
/// Música: Spotify o, si no, lo que suene en cualquier reproductor de Windows.
pub fn songs_state() -> Value {
    let mut st = state();
    let (windows, always) = { let s = ST.lock(); (s.cfg["features"]["spotify"]["windowsSource"] != json!(false), s.cfg["features"]["spotify"]["alwaysShow"].clone()) };
    if !truthy(&st["current"]) && windows { let np = crate::nowplaying::current(); if !np.is_null() { st["current"] = spread(&np, json!({ "by": "", "source": "windows" })); } }
    st["alwaysShow"] = always;
    st
}
pub fn push() { broadcast(spread(&json!({ "kind": "songs" }), songs_state())); }
