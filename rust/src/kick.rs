//! Conexión al chat de Kick (tiempo real de la web, Centrifugo) sin iniciar sesión.
//! Flujo: kick.com/api/v2/channels/{canal} → ids de canal y sala → dirección del servidor de la región +
//!        token de invitado (web.kick.com/api/v1/realtime) → WebSocket (Origin kick.com) → suscripción a los canales:
//!        chatrooms.{sala}.v2 (chat, subs, hosts), chatroom_{sala} (subs regaladas, recompensas),
//!        channel_{canal} (Kicks), channel.{canal} (en vivo / fin del directo, seguidores).
//! Eventos de LiveTok: chat, gift (Kicks), subscribe, redeem (recompensas del canal), raid (host), follow.
use crate::platforms::{self as pf, UA};
use crate::state::log;
use crate::util::*;
use futures_util::{SinkExt, StreamExt};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::time::Duration;
use tokio_tungstenite::tungstenite::{client::IntoClientRequest, Message};

const P: &str = "kick";
const RT: &str = "https://web.kick.com/api/v1/realtime";

struct K { seq: u64, task: Option<tokio::task::JoinHandle<()>> }
static KK: Lazy<Mutex<K>> = Lazy::new(|| Mutex::new(K { seq: 0, task: None }));
fn current(id: u64) -> bool { KK.lock().seq == id }

/// Para consultar datos públicos la app se presenta con su propio nombre (haciéndose pasar por un navegador, Kick la bloquea).
const APP: &str = concat!("LiveTok/", env!("CARGO_PKG_VERSION"));
fn ask(url: String) -> reqwest::RequestBuilder { http().get(url).header("User-Agent", APP).header("Accept", "application/json").timeout(Duration::from_secs(15)) }
fn req(b: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    b.header("User-Agent", UA).header("Accept", "application/json").header("Origin", "https://kick.com").header("Referer", "https://kick.com/").timeout(Duration::from_secs(15))
}

/// Datos del canal: (id del canal, id de la sala de chat, nombre visible, en vivo).
async fn channel_info(slug: &str) -> anyhow::Result<(u64, u64, String, Value)> {
    let r = ask(format!("https://kick.com/api/v2/channels/{}", urlencoding::encode(slug))).send().await
        .map_err(|e| anyhow::anyhow!("No se pudo contactar con Kick: {e}"))?;
    let st = r.status().as_u16();
    if st == 404 { anyhow::bail!("No existe el canal de Kick «{slug}»"); }
    if st == 403 || st == 429 { anyhow::bail!("Kick bloqueó la consulta por ahora ({st}). Prueba en unos minutos."); }
    if st != 200 { anyhow::bail!("Kick respondió {st} al buscar el canal"); }
    let j: Value = r.json().await.map_err(|_| anyhow::anyhow!("Kick devolvió una respuesta que no se entiende"))?;
    let cid = j["id"].as_u64().unwrap_or(0); let rid = j["chatroom"]["id"].as_u64().unwrap_or(0);
    if cid == 0 || rid == 0 { anyhow::bail!("Kick no devolvió la sala de chat de «{slug}»"); }
    let name = so(&j["user"]["username"], slug);
    Ok((cid, rid, name, json!(j["livestream"].is_object())))
}

/// Espectadores y hora de inicio del directo. Si Kick bloquea la consulta, no pasa nada: solo no se enseñan.
pub async fn poll_stream() {
    let slug = slug_of(&js(&pf::status(P)["channel"]));
    if slug.is_empty() { return; }
    let Ok(r) = ask(format!("https://kick.com/api/v2/channels/{}/livestream", urlencoding::encode(&slug))).send().await else { return };
    if r.status().as_u16() != 200 { return; }
    let Ok(j) = r.json::<Value>().await else { return };
    let d = &j["data"];
    if !d.is_object() { if pf::status(P)["live"] != json!(false) { pf::set_live(P, false); } crate::vivo::clear(P); return; }
    if pf::status(P)["live"] != json!(true) { pf::set_live(P, true); }
    crate::vivo::set(P, iso_ms(&js(&d["created_at"])), Some(n0(&d["viewers"])));
}

/// ¿Sigue este usuario al canal conectado? Err = Kick no dejó consultarlo.
pub async fn follows(u: &Value) -> anyhow::Result<bool> {
    let ch = slug_of(&js(&pf::status(P)["channel"]));
    let who = js(&u["login"]); // el nombre, no el «slug»: con guion bajo son distintos y Kick solo encuentra el nombre
    if ch.is_empty() || who.is_empty() { anyhow::bail!("sin canal"); }
    let r = ask(format!("https://kick.com/api/v2/channels/{}/users/{}", urlencoding::encode(&ch), urlencoding::encode(&who))).send().await?;
    if r.status().as_u16() == 404 { return Ok(false); }
    if r.status().as_u16() != 200 { anyhow::bail!("Kick respondió {}", r.status().as_u16()); }
    Ok(truthy(&r.json::<Value>().await?["following_since"]))
}

pub fn slug_of(channel: &str) -> String { channel.trim().trim_start_matches('@').trim_start_matches("https://").trim_start_matches("www.").trim_start_matches("kick.com/").trim_end_matches('/').to_lowercase() }

/// Lee los datos que el usuario pegó desde kick.com/api/v2/channels/{canal} (abierto en su propio navegador).
pub fn parse_pasted(text: &str) -> anyhow::Result<(u64, u64, String)> {
    let start = text.find('{').ok_or_else(|| anyhow::anyhow!("Lo pegado no son los datos del canal"))?;
    let j: Value = serde_json::from_str(text[start..].trim()).map_err(|_| anyhow::anyhow!("Copia la página completa (Ctrl+A y Ctrl+C) y pégala otra vez"))?;
    let cid = j["id"].as_u64().unwrap_or(0); let rid = j["chatroom"]["id"].as_u64().unwrap_or(0);
    if cid == 0 || rid == 0 { anyhow::bail!("En lo pegado no aparecen el canal y la sala de chat"); }
    Ok((cid, rid, so(&j["slug"], "")))
}

/// Conecta. `known` = (canal, sala) guardados de una vez anterior: así no hace falta volver a consultar kick.com.
pub async fn connect(channel: &str, known: Option<(u64, u64)>) -> anyhow::Result<Value> {
    disconnect(true).await;
    let slug = slug_of(channel);
    if slug.is_empty() { anyhow::bail!("Escribe tu canal de Kick"); }
    let id = { let mut k = KK.lock(); k.seq += 1; k.seq };
    pf::set_status(P, "conectando", json!({ "channel": slug }));
    let info = match known { Some((c, r)) => Ok((c, r, slug.clone(), Value::Null)), None => channel_info(&slug).await };
    let (cid, rid, name, live) = match info {
        Ok(x) => x,
        Err(e) => {
            let msg = if e.to_string().contains("bloqueó") { format!("Kick no deja que la app busque el canal. Abre https://kick.com/api/v2/channels/{slug} en tu navegador, copia todo y pégalo en «Datos del canal».") } else { e.to_string() };
            if current(id) { pf::set_status(P, "error", json!({ "error": msg, "needPaste": msg.contains("Datos del canal") })); }
            anyhow::bail!(msg)
        }
    };
    let task = tokio::spawn(run(id, cid, rid, name.clone(), live.clone()));
    KK.lock().task = Some(task);
    Ok(json!({ "channel": name, "channelId": cid, "chatroomId": rid, "live": live }))
}

pub async fn disconnect(silent: bool) {
    let t = { let mut k = KK.lock(); k.seq += 1; k.task.take() };
    if let Some(t) = t { t.abort(); }
    if !silent { pf::set_status(P, "desconectado", json!({})); }
}

/// Mantiene la conexión viva: si se corta, vuelve a entrar sola.
async fn run(id: u64, cid: u64, rid: u64, name: String, live: Value) {
    let mut fails = 0u32;
    while current(id) {
        match session(id, cid, rid, &name, live.clone()).await {
            Ok(()) => fails = 0,
            Err(e) => { fails += 1; log(format!("Kick: {e}")); }
        }
        if !current(id) { break; }
        pf::set_status(P, "reconectando", json!({ "channel": name }));
        tokio::time::sleep(pf::backoff(fails)).await;
    }
}

async fn token(client: &str) -> anyhow::Result<String> {
    let j: Value = req(http().post(format!("{RT}/auth/connection"))).json(&json!({ "client_id": client })).send().await?.json().await?;
    let t = js(&j["data"]["token"]);
    if t.is_empty() || t == "null" { anyhow::bail!("Kick no dio el permiso de conexión"); }
    Ok(t)
}

async fn session(id: u64, cid: u64, rid: u64, name: &str, live: Value) -> anyhow::Result<()> {
    let client = pf::uuid4();
    let body = json!({ "client": { "id": client, "type": "web" }, "capabilities": { "accepted_providers": [{ "provider": "centrifugo" }] } });
    let j: Value = req(http().post(format!("{RT}/channels/{cid}/chat/connection"))).json(&body).send().await?.json().await?;
    let url = arr(&j["data"]["connections"]).iter().find(|c| js(&c["provider"]) == "centrifugo").map(|c| js(&c["credentials"]["url"]))
        .filter(|u| u.starts_with("wss://")).ok_or_else(|| anyhow::anyhow!("Kick no dio la dirección del chat"))?;
    let tok = token(&client).await?;
    let mut rq = url.into_client_request()?;
    rq.headers_mut().insert("Origin", "https://kick.com".parse()?);
    rq.headers_mut().insert("User-Agent", UA.parse()?);
    let (ws, _) = tokio::time::timeout(Duration::from_secs(20), tokio_tungstenite::connect_async(rq)).await
        .map_err(|_| anyhow::anyhow!("Tiempo de espera agotado al abrir el chat"))?.map_err(|e| anyhow::anyhow!("No se pudo abrir el chat: {e}"))?;
    let (mut w, mut r) = ws.split();
    let mut n: u64 = 1;
    w.send(Message::text(json!({ "id": 1, "connect": { "token": tok, "name": "js" } }).to_string())).await?;
    let chans = [format!("chatrooms.{rid}.v2"), format!("chatrooms.{rid}"), format!("chatroom_{rid}"), format!("channel.{cid}"), format!("channel_{cid}")];
    let mut refresh = tokio::time::interval(Duration::from_secs(40 * 60)); refresh.tick().await;
    let mut last = std::time::Instant::now();
    let mut watchdog = tokio::time::interval(Duration::from_secs(15)); watchdog.tick().await;
    loop {
        tokio::select! {
            _ = refresh.tick() => {
                let t = token(&client).await?; n += 1;
                w.send(Message::text(json!({ "id": n, "refresh": { "token": t } }).to_string())).await?;
            }
            _ = watchdog.tick() => {
                if !current(id) { let _ = w.send(Message::Close(None)).await; return Ok(()); }
                // El servidor manda un ping «{}» cada ~25 s; sin nada en 75 s la conexión murió.
                if last.elapsed() > Duration::from_secs(75) { anyhow::bail!("el chat dejó de responder"); }
            }
            m = r.next() => {
                let txt = match m {
                    Some(Ok(Message::Text(t))) => t.to_string(),
                    Some(Ok(Message::Ping(p))) => { last = std::time::Instant::now(); let _ = w.send(Message::Pong(p)).await; continue; }
                    Some(Ok(Message::Close(_))) | None => anyhow::bail!("Kick cerró la conexión"),
                    Some(Err(e)) => anyhow::bail!("conexión perdida: {e}"),
                    _ => continue,
                };
                last = std::time::Instant::now();
                for line in txt.split('\n').filter(|l| !l.trim().is_empty()) {
                    let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
                    if v.as_object().map_or(false, |o| o.is_empty()) { w.send(Message::text("{}")).await?; continue; }
                    if v["id"] == json!(1) {
                        if v.get("error").is_some() { anyhow::bail!("Kick rechazó la conexión: {}", js(&v["error"]["message"])); }
                        for c in &chans { n += 1; w.send(Message::text(json!({ "id": n, "subscribe": { "channel": c } }).to_string())).await?; }
                        pf::set_status(P, "conectado", json!({ "channel": name, "live": live }));
                        continue;
                    }
                    let push = &v["push"];
                    if push.is_object() {
                        if push.get("disconnect").is_some() { anyhow::bail!("Kick pidió reconectar"); }
                        let pubd = &push["pub"]["data"];
                        if pubd.is_object() { on_event(&js(&pubd["event"]), &pubd["data"]); }
                    }
                }
            }
        }
    }
}

fn data_of(d: &Value) -> Value { if let Some(s) = d.as_str() { serde_json::from_str(s).unwrap_or(Value::Null) } else { d.clone() } }

/// [emote:123:Nombre] → Nombre, y en qué letras va cada emote para pintar su imagen.
fn emotes(s: &str) -> (String, Vec<Value>) {
    static RE: Lazy<regex::Regex> = Lazy::new(|| regex::Regex::new(r"\[emote:(\d+):([^\]]*)\]").unwrap());
    let (s, mut out, mut l, mut p) = (s.trim(), String::new(), vec![], 0);
    for c in RE.captures_iter(s) {
        let m = c.get(0).unwrap(); out.push_str(&s[p..m.start()]);
        if !c[2].is_empty() && l.len() < 20 { l.push(json!({ "i": pf::letras(&out), "n": pf::letras(&c[2]), "img": format!("https://files.kick.com/emotes/{}/fullsize", &c[1]) })); }
        out.push_str(&c[2]); p = m.end();
    }
    out.push_str(&s[p..]); (out, l)
}

/// Traduce un evento de Kick al formato de LiveTok (función pura).
pub fn normalize(event: &str, d: &Value) -> Option<Value> {
    let ev = event.rsplit('\\').next().unwrap_or(event);
    match ev {
        "ChatMessageEvent" => {
            let s = &d["sender"];
            let nick = so(&s["username"], "");
            // Mismo id que en subs y Kicks (esos solo traen el nombre de usuario).
            let mut u = pf::user(P, &nick, &nick, "");
            let badges: Vec<String> = arr(&s["identity"]["badges"]).iter().map(|b| js(&b["type"]).to_lowercase()).collect();
            u["subscriber"] = json!(badges.iter().any(|b| b == "subscriber" || b == "founder" || b == "og"));
            u["moderator"] = json!(badges.iter().any(|b| b == "moderator" || b == "broadcaster"));
            for (b, k) in [("vip", "vip"), ("og", "og"), ("founder", "founder"), ("sub_gifter", "gifter"), ("broadcaster", "owner")] { if badges.iter().any(|x| x == b) { u[k] = json!(true); } }
            let (t, l) = emotes(&js(&d["content"]));
            let mut e = json!({ "type": "chat", "user": u, "comment": t, "mid": so(&d["id"], "") }); if !l.is_empty() { e["emotes"] = json!(l); }
            Some(e)
        }
        "SubscriptionEvent" => Some(json!({ "type": "subscribe", "user": pf::user(P, &js(&d["username"]), &js(&d["username"]), ""), "months": jn(n0(&d["months"]).max(1.0)), "count": 1 })),
        "GiftedSubscriptionsEvent" => {
            let n = arr(&d["gifted_usernames"]).len().max(1);
            Some(json!({ "type": "subscribe", "user": pf::user(P, &js(&d["gifter_username"]), &js(&d["gifter_username"]), ""), "count": n, "gifted": true }))
        }
        "KicksGifted" => {
            let s = &d["sender"]; let g = &d["gift"];
            let amount = n0(&g["amount"]).max(1.0);
            Some(json!({ "type": "gift", "user": pf::user(P, &js(&s["username"]), &js(&s["username"]), &so(&s["profile_picture"], "")),
                "gift": { "id": format!("kick:{}", so(&g["gift_id"], "kicks")), "name": so(&g["name"], "Kicks"), "coins": jn(amount), "count": 1, "image": "", "currency": "kicks" },
                "comment": so(&d["message"], "") }))
        }
        "RewardRedeemedEvent" => {
            let who = if truthy(&d["username"]) { js(&d["username"]) } else { js(&d["user"]["username"]) };
            let title = if truthy(&d["reward_title"]) { js(&d["reward_title"]) } else { so(&d["reward"]["title"], "Recompensa") };
            let input = ["user_input", "input", "message"].iter().map(|k| &d[*k]).find(|x| truthy(x)).map(js).unwrap_or_default();
            let cost = [&d["reward_cost"], &d["cost"], &d["reward"]["cost"]].iter().map(|x| n0(x)).find(|x| *x > 0.0).unwrap_or(0.0);
            Some(json!({ "type": "redeem", "user": pf::user(P, &who, &who, ""), "reward": { "title": title, "cost": jn(cost), "input": input }, "comment": input }))
        }
        "StreamHostEvent" => Some(json!({ "type": "raid", "user": pf::user(P, &js(&d["host_username"]), &js(&d["host_username"]), ""), "viewers": jn(n0(&d["number_viewers"])), "comment": so(&d["optional_message"], "") })),
        "FollowersUpdated" => {
            let who = js(&d["username"]);
            if who.is_empty() || who == "null" || d["followed"] == json!(false) { return None; }
            Some(json!({ "type": "follow", "user": pf::user(P, &who, &who, "") }))
        }
        _ => None,
    }
}

fn on_event(event: &str, raw: &Value) {
    let d = data_of(raw);
    let ev = event.rsplit('\\').next().unwrap_or(event);
    match ev {
        "StreamerIsLive" => { pf::set_live(P, true); log("Kick: el canal empezó el directo"); return; }
        // Alguien moderó desde Kick: lo borrado se quita también de LiveTok.
        "MessageDeletedEvent" => { crate::moderar::borra(&so(&d["message"]["id"], ""), ""); return; }
        "UserBannedEvent" => { let u = so(&d["user"]["username"], ""); if !u.is_empty() { crate::moderar::borra("", &js(&pf::user(P, &u, &u, "")["id"])); } return; }
        "StopStreamBroadcast" => { pf::set_live(P, false); log("Kick: el directo terminó"); return; }
        _ => {}
    }
    if let Some(e) = normalize(event, &d) { pf::emit(P, e); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore]
    async fn seguidor_real() {
        let r = ask("https://kick.com/api/v2/channels/xqc/users/trainwreckstv".into()).send().await.unwrap();
        assert_eq!(r.status().as_u16(), 200); assert!(truthy(&r.json::<Value>().await.unwrap()["following_since"]));
    }
    #[test]
    fn eventos() {
        let c = normalize("App\\Events\\ChatMessageEvent", &json!({ "content": "hola [emote:37226:KEKW]", "sender": { "username": "Ana_99", "slug": "ana-99", "identity": { "badges": [{ "type": "subscriber" }] } } })).unwrap();
        assert_eq!(c["type"], "chat"); assert_eq!(c["comment"], "hola KEKW"); assert_eq!(c["emotes"], json!([{ "i": 5, "n": 4, "img": "https://files.kick.com/emotes/37226/fullsize" }]));
        assert_eq!(emotes(" 😀[emote:1:A] y [emote:2:BB] "), ("😀A y BB".into(), vec![json!({ "i": 2, "n": 1, "img": "https://files.kick.com/emotes/1/fullsize" }), json!({ "i": 6, "n": 2, "img": "https://files.kick.com/emotes/2/fullsize" })])); assert_eq!(c["user"]["id"], "kick:ana_99"); assert_eq!(c["user"]["subscriber"], true);
        let k = normalize("KicksGifted", &json!({ "message": "gg", "sender": { "username": "Luis" }, "gift": { "gift_id": "hell_yeah", "name": "Hell Yeah", "amount": 100 } })).unwrap();
        assert_eq!(k["type"], "gift"); assert_eq!(k["gift"]["coins"], 100); assert_eq!(k["gift"]["name"], "Hell Yeah");
        let g = normalize("App\\Events\\GiftedSubscriptionsEvent", &json!({ "gifter_username": "Vale", "gifted_usernames": ["a", "b", "c"] })).unwrap();
        assert_eq!(g["count"], 3);
        let r = normalize("RewardRedeemedEvent", &json!({ "reward_title": "Hidratarse", "username": "Sofi", "user_input": "ya" })).unwrap();
        assert_eq!(r["type"], "redeem"); assert_eq!(r["reward"]["title"], "Hidratarse"); assert_eq!(r["comment"], "ya");
        assert!(normalize("FollowersUpdated", &json!({ "followersCount": 5 })).is_none());
        let h = normalize("App\\Events\\StreamHostEvent", &json!({ "host_username": "Mateo", "number_viewers": 42 })).unwrap();
        assert_eq!(h["type"], "raid"); assert_eq!(h["viewers"], 42);
    }
}
