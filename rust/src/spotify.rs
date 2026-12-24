//! Canciones que pide el chat: la cola, los límites y Spotify (OAuth PKCE, sin secreto de cliente).
//! Suenan en Spotify (exige Premium; Redirect URI: http://127.0.0.1:8787/spotify/callback) o en YouTube (youtube.rs).
use crate::canciones::{self, Cancion};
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
/// ¿Suenan en YouTube? Sin elegir, solo se usa Spotify si ya estaba conectado.
pub fn youtube() -> bool { match js(&conf()["source"]).as_str() { "youtube" => true, "spotify" => false, _ => !connected() } }
fn activo() -> bool { if youtube() { crate::youtube::disponible() } else { connected() } }
pub fn peticiones<T>(f: impl FnOnce(&mut Vec<Value>, &mut Value) -> T) -> T { let mut s = S.lock(); let s = &mut *s; f(&mut s.requests, &mut s.current) }

pub fn init(port: u16) {
    S.lock().port = port;
    crate::youtube::al_dia();
    tokio::spawn(async { loop { tokio::time::sleep(std::time::Duration::from_secs(5)).await; crate::youtube::vigila(); let _ = poll().await; } });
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

/// Una canción de Spotify que encaje con lo pedido.
async fn en_spotify(pedidos: &[String], explicitas: bool) -> anyhow::Result<Result<Cancion, String>> {
    let busca = |q: String| async move {
        let r = call(reqwest::Method::GET, "/search", &[("q", &q), ("type", "track"), ("limit", "10")]).await?;
        anyhow::Ok(arr(&r["tracks"]["items"]).iter().enumerate().map(|(i, t)| Cancion {
            title: js(&t["name"]), artist: arr(&t["artists"]).iter().map(|a| js(&a["name"])).collect::<Vec<_>>().join(", "), image: arr(&t["album"]["images"]).last().map(|i| js(&i["url"])).unwrap_or_default(),
            uri: js(&t["uri"]), secs: n0(&t["duration_ms"]) / 1000.0, pop: if t["popularity"].is_null() { 0.6 - 0.04 * i as f64 } else { n0(&t["popularity"]) / 100.0 }, explicit: truthy(&t["explicit"]),
        }).collect::<Vec<_>>())
    };
    // Primero se averigua cuál es (los otros buscadores aguantan mejor lo mal escrito) y luego se busca esa en Spotify.
    let (cual, _) = canciones::busca(pedidos).await;
    let mut listas = vec![];
    if let Some(c) = &cual { listas.push(busca(format!("{} {}", canciones::nucleo(&c.title), c.artist)).await?); }
    let exacta = cual.as_ref().and_then(|c| listas[0].iter().find(|x| canciones::misma(x, c) && x.title.eq_ignore_ascii_case(&c.title)).or_else(|| listas[0].iter().find(|x| canciones::misma(x, c))).cloned());
    let elegida = match exacta {
        Some(c) => Some(c),
        None => { for q in pedidos { listas.push(busca(q.clone()).await?); } canciones::mejor(pedidos, &listas, 0.55) }
    };
    Ok(match elegida { Some(c) => canciones::permitida(c, &listas, explicitas), None => Err("no la encontré; escribe también el artista".into()) })
}
/// Una canción para YouTube: (canción, lo que se busca allí, video si mandaron un enlace, si va tal cual la escribieron).
async fn en_youtube(query: &str, c: &Value, yo: bool) -> Result<(Cancion, String, String, bool), String> {
    static ENLACE: Lazy<regex::Regex> = Lazy::new(|| regex::Regex::new(r"(?:youtu\.be/|[?&]v=|/shorts/|/live/)([A-Za-z0-9_-]{11})(?:$|[?&#/\s])").unwrap());
    if query.contains("://") || query.contains("youtu.be/") {
        if !yo && !truthy(&c["links"]) { return Err("escribe el nombre de la canción, sin enlaces".into()); }
        let Some(v) = ENLACE.captures(query).map(|m| m[1].to_string()) else { return Err("ese enlace no es de un video de YouTube".into()) };
        return Ok((Cancion { title: "Video de YouTube".into(), ..Default::default() }, String::new(), v, true));
    }
    let pedidos = canciones::pedidos(query);
    let Some(tal) = pedidos.last().cloned() else { return Err("escribe el nombre de la canción".into()) };
    let (cual, listas) = canciones::busca(&pedidos).await;
    match cual {
        Some(x) => { let x = canciones::permitida(x, &listas, truthy(&c["explicit"]))?; let q = format!("{} {}", canciones::nucleo(&x.title), x.artist); Ok((x, q, String::new(), false)) }
        // No está clara: que la busque YouTube, que también corrige lo mal escrito.
        None => Ok((Cancion { title: tal.clone(), ..Default::default() }, tal, String::new(), true)),
    }
}
pub async fn play(u: &Value, query: &str) -> anyhow::Result<Option<String>> {
    let c = conf(); let yo = js(&u["id"]) == "streamer"; let yt = youtube(); let hora = now_ms();
    if !activo() { if yo { anyhow::bail!(if yt { "Abre el navegador con la extensión de LiveTok" } else { "Conecta primero Spotify" }); } return Ok(None); }
    if !yo && (!truthy(&c["playOn"]) || !can_use(u)) { return Ok(None); }
    if query.trim().is_empty() { return Ok(Some("escribe el nombre de la canción".into())); }
    {
        let s = S.lock();
        let queued: Vec<&Value> = s.requests.iter().filter(|r| r["status"] == "cola").collect();
        if queued.len() as f64 >= nd(&c["maxQueue"], 20.0) { return Ok(Some("la cola está llena".into())); }
        if queued.iter().filter(|r| r["user"] == u["id"]).count() as f64 >= nd(&c["maxPerUser"], 3.0) { return Ok(Some("ya tienes muchas canciones en cola".into())); }
    }
    let (t, q, video, cruda) = if yt {
        match en_youtube(query, &c, yo).await { Ok(x) => x, Err(m) => return Ok(Some(m)) }
    } else {
        let pedidos = canciones::pedidos(query);
        if pedidos.is_empty() { return Ok(Some("escribe el nombre de la canción".into())); }
        match en_spotify(&pedidos, truthy(&c["explicit"])).await? { Ok(x) => (x, String::new(), String::new(), false), Err(m) => return Ok(Some(m)) }
    };
    let uri = if yt { format!("yt:{}", if video.is_empty() { q.to_lowercase() } else { video.clone() }) } else { t.uri.clone() };
    if S.lock().requests.iter().any(|r| r["uri"] == uri && (r["status"] == "cola" || r["status"] == "sonando")) { return Ok(Some(format!("{} ya está en la cola", t.title))); }
    let cost = if yo { 0.0 } else { n0(&c["playCost"]) };
    if cost > 0.0 {
        let mut st = ST.lock();
        if !st.charge(u, cost, "canción") { let cur = js(&st.cfg["features"]["currency"]); return Ok(Some(format!("necesitas {} {cur}", js(&c["playCost"])))); }
    }
    if !yt {
        if let Err(e) = call(reqwest::Method::POST, "/me/player/queue", &[("uri", &uri)]).await {
            if cost > 0.0 { ST.lock().add_points(u, cost, "canción devuelta", 0.0, 0.0, false); }
            return Err(e);
        }
    }
    let req = json!({ "id": uuid(), "user": u["id"], "nick": u["nick"], "uri": uri, "q": q, "video": video, "cruda": cruda, "title": t.title, "name": t.title, "artist": t.artist, "image": t.image, "secs": jn(t.secs), "cost": jn(cost), "status": "cola", "t": hora });
    {
        // Buscar unas tarda más que otras: se respeta el orden en que las pidieron.
        let mut s = S.lock(); let i = s.requests.iter().position(|r| r["status"] == "cola" && n0(&r["t"]) > hora as f64).unwrap_or(s.requests.len());
        s.requests.insert(i, req); if s.requests.len() > 200 { s.requests.remove(0); }
    }
    let nombre = if t.artist.is_empty() { t.title } else { format!("{} – {}", t.title, t.artist) };
    log(format!("🎵 {} pidió {nombre}", js(&u["nick"])));
    if yt { crate::youtube::reanuda(); }
    push();
    Ok(Some(format!("añadida: {nombre}")))
}
/// Desde el panel: quita una de la cola.
pub fn quita(id: &str) { if let Some(r) = S.lock().requests.iter_mut().find(|x| x["id"] == id && x["status"] == "cola") { r["status"] = json!("revocada"); } push(); }
/// Desde el panel: pasa a la siguiente sin coste.
pub async fn salta() -> anyhow::Result<()> { if youtube() { crate::youtube::salta(); } else { call(reqwest::Method::POST, "/me/player/next", &[]).await?; } Ok(()) }
pub async fn pausa(on: bool) -> anyhow::Result<()> {
    if youtube() { crate::youtube::pausa(on); } else { call(reqwest::Method::PUT, if on { "/me/player/pause" } else { "/me/player/play" }, &[]).await?; }
    Ok(())
}
pub fn revoke_chat(u: &Value) -> Option<String> { activo().then(|| revoke(u)) }
fn revoke(u: &Value) -> String {
    let mut s = S.lock();
    let Some(r) = s.requests.iter_mut().rev().find(|x| x["user"] == u["id"] && x["status"] == "cola") else { return "no tienes canciones en cola".into() };
    r["status"] = json!("revocada");
    let name = js(&r["name"]); drop(s); push();
    format!("quitada: {name}")
}
pub async fn skip(u: &Value) -> anyhow::Result<Option<String>> {
    let c = conf();
    if !truthy(&c["skipOn"]) || !activo() || !can_use(u) { return Ok(None); }
    if youtube() && !S.lock().requests.iter().any(|r| r["status"] == "sonando") { return Ok(Some("no hay ninguna canción sonando".into())); }
    // Quien pidió la canción y los moderadores siempre pueden saltarla.
    let ajena = S.lock().requests.iter().any(|r| r["status"] == "sonando" && r["user"] != u["id"]);
    if ajena && !truthy(&c["skipRequested"]) && !ST.lock().allowed(u, "moderators", &Value::Null) { return Ok(Some("solo la puede saltar quien la pidió".into())); }
    if n0(&c["skipCost"]) > 0.0 {
        let mut st = ST.lock();
        if !st.charge(u, n0(&c["skipCost"]), "saltar canción") { let cur = js(&st.cfg["features"]["currency"]); return Ok(Some(format!("necesitas {} {cur}", js(&c["skipCost"])))); }
    }
    salta().await?;
    Ok(Some("canción saltada".into()))
}

async fn poll() -> anyhow::Result<()> {
    if youtube() || !connected() { return Ok(()); }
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
    let yt = youtube();
    let s = S.lock();
    let n = s.requests.len();
    json!({ "connected": connected(), "youtube": yt, "extension": crate::youtube::conectada(), "aviso": if yt { crate::youtube::aviso() } else { "" }, "redirect": format!("http://127.0.0.1:{}/spotify/callback", s.port), "current": s.current,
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
