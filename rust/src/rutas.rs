//! Rutas de la pausa, los juegos del chat, el público, el historial, la comunidad y el panel del móvil.
use crate::server::{body, err, h, here, ok, q};
use crate::state::ST;
use crate::util::*;
use crate::{avisos, compartir, historial, store};
use axum::body::Bytes;
use axum::extract::{ConnectInfo, Path, Query};
use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::{delete, get, post, put};
use axum::Router;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::SocketAddr;

type Donde = ConnectInfo<SocketAddr>;
type Busca = Query<HashMap<String, String>>;

pub fn rutas() -> Router {
    Router::new()
        // ---------- en directo ----------
        .route("/api/pausa", post(|b: Bytes| async move { let v = body(&b); let mut st = ST.lock(); st.pausa_op(v["on"].as_bool()); ok(st.pausa_vista()) }))
        .route("/api/clip", post(|| async {
            let mut st = ST.lock();
            if !truthy(&st.cfg["settings"]["obs"]["enabled"]) { return Err(err("Para guardar momentos conecta OBS en Ajustes")); }
            ok(json!({ "si": st.clip("Botón", &json!({ "nick": "" })) }))
        }))
        // Enseña el clip en el Explorador: solo los que guardó LiveTok, y solo en este PC.
        .route("/api/clip/abre", post(|ConnectInfo(a): Donde, b: Bytes| async move {
            here(a)?;
            let r = js(&body(&b)["ruta"]);
            if !historial::es_clip(&r) || !std::path::Path::new(&r).is_file() { return Err(err("Ese archivo ya no está")); }
            let _ = std::process::Command::new("explorer.exe").arg("/select,").arg(r.replace('/', "\\")).spawn();
            ok(Value::Null)
        }))
        .route("/api/retos/{id}", post(|Path(id): Path<String>, b: Bytes| async move { h!(ST.lock().reto_op(&id, &js(&body(&b)["op"]))) }))
        .route("/api/animo/{id}", post(|Path(id): Path<String>| async move { h!(ST.lock().idea_haz(&id).map(|_| Value::Null)) }))
        .route("/api/juego", get(|| async { ok(ST.lock().juego_vista()) }))
        .route("/api/juego/{op}", post(|Path(op): Path<String>| async move { h!({ let mut st = ST.lock(); if op == "para" { st.juego_para(); Ok(Value::Null) } else { st.juego_empieza(&op).map(|_| Value::Null) } }) }))
        .route("/api/escena/{que}", get(|Path(k): Path<String>| async move { ok(ST.lock().escena_vista(&k)) }).post(|Path(k): Path<String>, b: Bytes| async move { h!(ST.lock().escena_op(&k, &body(&b))) }))
        .route("/api/reglas/{id}/lanza", post(|Path(id): Path<String>| async move {
            let mut st = ST.lock();
            if !arr(&st.cfg["profiles"]).iter().any(|p| arr(&p["rules"]).iter().any(|r| js(&r["id"]) == id)) { return Err(err("Esa regla ya no existe")); }
            st.run_rule(&json!(id), None); ok(Value::Null)
        }))
        // ---------- público ----------
        .route("/api/users/{id}/ficha", get(|Path(id): Path<String>| async move { ok(ST.lock().ficha(&id)) }))
        .route("/api/users/{id}/pronuncia", put(|Path(id): Path<String>, b: Bytes| async move {
            let como = cut(so(&body(&b)["como"], "").trim(), 60);
            let mut st = ST.lock();
            let l = ensure_arr(&mut st.cfg["features"]["tts"], "pronuncia");
            l.retain(|p| !crate::publico::same_id(&p["de"], &id));
            if !como.is_empty() { l.push(json!({ "de": id, "como": como })); }
            let out = Value::Array(l.clone()); store::save_now(&st); ok(out)
        }))
        .route("/api/tops", get(|| async { ok(ST.lock().tops_vista()) }))
        .route("/api/fidelidad", get(|Query(m): Busca| async move { ok(ST.lock().fieles(&q(&m, "de"), &q(&m, "por"), &q(&m, "q"), q(&m, "n").parse::<usize>().unwrap_or(30).clamp(1, 1000))) }))
        .route("/api/clanes", get(|| async { ok(ST.lock().clanes_vista()) }).post(|b: Bytes| async move { let n = js(&body(&b)["name"]); h!({ let mut st = ST.lock(); st.clan_crea(&n).map(|_| st.clanes_vista()) }) }))
        .route("/api/clanes/{id}", post(|Path(id): Path<String>, b: Bytes| async move { h!(ST.lock().clan_op(&id, &body(&b))) }))
        .route("/api/tienda/prueba", post(|b: Bytes| async move { let id = js(&body(&b)["id"]); h!(ST.lock().tienda_prueba(&id).map(|_| Value::Null)) }))
        // ---------- historial ----------
        .route("/api/historial", get(|| async { ok(historial::lista()) }))
        .route("/api/historial/{id}", get(|Path(id): Path<String>| async move { h!(historial::ver(&id)) }).delete(|Path(id): Path<String>| async move { historial::borra(&id); ok(Value::Null) }))
        .route("/api/foto", get(|Query(m): Busca| async move {
            match historial::foto(&q(&m, "u")).await {
                Ok((tipo, b)) => Ok(([(header::CONTENT_TYPE, tipo), (header::CACHE_CONTROL, "private, max-age=3600".into())], b).into_response()),
                Err(e) => Err(err(e)),
            }
        }))
        .route("/api/discord/prueba", post(|ConnectInfo(a): Donde, b: Bytes| async move { here(a)?; h!(avisos::prueba(&body(&b)).await.map(|_| Value::Null)) }))
        // ---------- compartir y comunidad ----------
        .route("/api/compartir", post(|b: Bytes| async move { h!(compartir::crea(&body(&b))) }))
        .route("/api/compartir/mira", post(|b: Bytes| async move { h!(compartir::mira(&js(&body(&b)["codigo"]))) }))
        .route("/api/compartir/pon", post(|b: Bytes| async move { h!(compartir::pon(&body(&b)).await) }))
        .route("/api/comunidad", get(|Query(m): Busca| async move { h!(compartir::lista(&m).await) }).post(|ConnectInfo(a): Donde, b: Bytes| async move { here(a)?; h!(compartir::publica(&body(&b)).await) }))
        .route("/api/comunidad/{id}", get(|Path(id): Path<i64>| async move { h!(compartir::ver(id).await) }).post(|ConnectInfo(a): Donde, Path(id): Path<i64>, b: Bytes| async move { here(a)?; h!(compartir::haz(id, &body(&b)).await) }))
        .route("/api/comunidad/{id}/quita", delete(|ConnectInfo(a): Donde, Path(id): Path<i64>| async move { here(a)?; h!(compartir::haz(id, &json!({ "op": "quita" })).await) }))
        // ---------- móvil ----------
        .route("/api/movil", get(|| async { ok(movil()) }))
}

/// Todo lo que enseña el panel del móvil, en una sola petición.
fn movil() -> Value {
    // Lo del servidor de Minecraft se mira antes de coger el estado: él hace lo contrario y se quedarían esperando el uno al otro.
    let (live, corre) = (crate::vivo::channels(), crate::server::mc_running());
    let srv = if crate::mcserver::installed() { json!({ "estado": crate::mcserver::state(), "listo": crate::mcserver::eula_accepted() }) } else { Value::Null };
    let hechas: Vec<Value> = arr(&crate::state::logs()).iter().rev().filter(|l| js(&l["text"]).starts_with("▶ ")).take(6).cloned().collect();
    let st = ST.lock(); let f = &st.cfg["features"];
    let java = js(&st.cfg["settings"]["mcMode"]) != "bedrock"; let fuera = js(&st.cfg["settings"]["mcDonde"]) == "fuera";
    let reglas: Vec<Value> = arr(store::active_rules(&st.cfg)).iter().filter(|r| !arr(&r["actions"]).is_empty()).take(200).map(|r| json!({ "id": r["id"], "name": r["name"], "on": truthy(&r["enabled"]), "tipo": r["actions"][0]["type"], "cuando": r["trigger"] })).collect();
    json!({
        "canal": st.cfg["settings"]["username"], "live": live, "stats": spread(&st.stats, json!({ "points": jn(st.session_earned) })), "pausa": st.pausa, "espera": st.queue.len(),
        "perfiles": arr(&st.cfg["profiles"]).iter().map(|p| json!({ "id": p["id"], "name": p["name"] })).collect::<Vec<_>>(), "perfil": st.cfg["activeProfile"], "reglas": reglas,
        "sonidos": arr(&f["sounds"]["list"]).iter().filter(|s| !arr(&s["files"]).is_empty()).map(|s| json!({ "id": s["id"], "name": s["name"] })).collect::<Vec<_>>(),
        "timer": { "remaining": jn(st.timer_remaining.ceil()), "running": st.timer_running, "step": f["timer"]["step"], "start": f["timer"]["start"] },
        "encuestas": arr(&f["polls"]).iter().filter(|p| arr(&p["options"]).len() >= 2).cloned().collect::<Vec<_>>(), "extras": st.extras_view(), "juego": st.juego_vista()["juego"], "retos": st.retos_vista()["retos"],
        "clip": truthy(&st.cfg["settings"]["obs"]["enabled"]), "wins": { "win": f["wins"]["win"], "lose": f["wins"]["lose"] }, "batalla": st.battle_view(), "tts": truthy(&f["tts"]["enabled"]), "destacado": st.destacado(),
        "mc": java && (fuera || corre), "srv": if java && !fuera { srv } else { Value::Null }, "hechas": hechas
    })
}
