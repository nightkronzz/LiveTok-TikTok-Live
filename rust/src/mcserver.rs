//! Creador y gestor del servidor de Minecraft con el mod de LiveTok (Fabric).
//! - Descarga el servidor oficial de Mojang y el cargador Fabric con sumas SHA-256 fijas; si falta Java, Eclipse Temurin (api.adoptium.net).
//! - Los servidores Paper de versiones anteriores siguen arrancando y se pueden pasar al mod conservando el mundo.
use crate::state::{broadcast, log, ST};
use crate::store::{self, data_dir};
use crate::util::*;
use futures_util::StreamExt;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{BTreeSet, VecDeque};
use std::path::PathBuf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const UA: &str = "LiveTok/1.0 (desktop app)";
/// Versión del mod y de Minecraft, y las piezas del servidor con su suma (incrustado en el .exe).
pub fn ficha() -> &'static Value { static F: Lazy<Value> = Lazy::new(|| { let mut f: Value = serde_json::from_str(crate::assets::MOD_SERVIDOR).unwrap_or(json!({})); f["mod"] = json!(crate::assets::MOD_VERSION); f }); &F }
pub fn mod_nombre() -> String { format!("livetok-mc-{}.jar", js(&ficha()["mod"])) }
pub fn dir() -> PathBuf { data_dir().join("minecraft-server") }
fn fab() -> PathBuf { dir().join("fabric") }
/// "mod" (Fabric con el mod de LiveTok), "paper" (servidor de versiones anteriores) o "" si no hay ninguno.
pub fn tipo() -> &'static str {
    let m = meta(); let p = arr(&m["piezas"]);
    if m["tipo"] == "mod" && !p.is_empty() && p.iter().all(|x| fab().join(js(x)).is_file()) { "mod" } else if dir().join("paper.jar").exists() { "paper" } else { "" }
}
/// ¿La versión `a` es más nueva que la `b`?
pub fn mayor(a: &str, b: &str) -> bool { let n = |s: &str| s.split('.').map(|x| x.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>().unwrap_or(0)).chain([0, 0, 0]).take(3).collect::<Vec<_>>(); n(a) > n(b) }
fn carpeta() -> PathBuf { dir().join(if tipo() == "paper" { "plugins" } else { "mods" }) }

struct Inner {
    running: bool,
    state: &'static str,
    progress: Value,
    lines: VecDeque<String>,
    players: BTreeSet<String>,
    last_progress: i64,
    exit: Option<tokio::sync::oneshot::Receiver<()>>,
}
static M: Lazy<Mutex<Inner>> = Lazy::new(|| Mutex::new(Inner { running: false, state: "stopped", progress: Value::Null, lines: VecDeque::new(), players: BTreeSet::new(), last_progress: 0, exit: None }));
static STDIN: Lazy<tokio::sync::Mutex<Option<tokio::process::ChildStdin>>> = Lazy::new(|| tokio::sync::Mutex::new(None));

async fn get_json(url: &str) -> anyhow::Result<Value> {
    let r = http().get(url).header("User-Agent", UA).send().await?;
    if !r.status().is_success() { anyhow::bail!("HTTP {} en {}", r.status().as_u16(), url::Url::parse(url).ok().and_then(|u| u.host_str().map(String::from)).unwrap_or_default()); }
    Ok(r.json().await?)
}

// ---------- estado ----------
pub fn meta() -> Value { std::fs::read_to_string(dir().join("livetok.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({})) }
pub fn pone_meta(m: &Value) { let _ = std::fs::write(dir().join("livetok.json"), serde_json::to_string_pretty(m).unwrap_or_default()); }
pub fn status() -> Value {
    let m = meta(); let i = M.lock(); let t = tipo(); let f = ficha();
    let (ram, donde, via) = { let st = ST.lock(); let s = &st.cfg["settings"]; (s["server"]["ram"].clone(), s["mcDonde"].clone(), s["fuera"]["via"].clone()) };
    json!({
        "donde": donde, "via": via, "enlace": crate::mcenlace::vista(), "dir": dir().to_string_lossy(), "state": i.state, "progress": i.progress,
        "installed": !t.is_empty(), "tipo": t, "mod": f["mod"], "modMc": f["minecraft"], "version": so(&m["version"], ""), "build": if truthy(&m["build"]) { m["build"].clone() } else { json!("") }, "java": so(&m["java"], ""),
        "eula": eula_accepted(), "ram": ram, "players": i.players.iter().collect::<Vec<_>>(), "plugins": list_plugins(), "bridge": bridge_state(), "cuentas": crate::mcmundo::prop(&crate::mcmundo::lee_props(), "online-mode") != Some("false")
    })
}
pub fn state() -> &'static str { M.lock().state }
pub fn lines(n: usize) -> Value { let i = M.lock(); let s = i.lines.len().saturating_sub(n); Value::Array(i.lines.iter().skip(s).map(|l| json!(l)).collect()) }
/// Cambió algo que no pasa por el servidor de LiveTok (otro servidor, el Minecraft unido).
pub fn avisa() { emit_status(); }
fn emit_status() { broadcast(json!({ "kind": "mcstatus", "status": status() })); }
fn set_state(s: &'static str, progress: Value) { { let mut i = M.lock(); i.state = s; i.progress = progress; } emit_status(); }
fn emit_progress(p: Value) {
    let n = now_ms();
    let send = { let mut i = M.lock(); i.progress = p.clone(); let fin = p["done"] == p["total"]; if n - i.last_progress > 150 || fin { i.last_progress = n; true } else { false } };
    if send { broadcast(json!({ "kind": "mcprogress", "progress": p })); }
}

/// "ok", "old" (se actualiza solo al arrancar), "servidor" (el mod nuevo pide otra versión de Minecraft), "paper" o "missing".
pub fn bridge_state() -> &'static str {
    match tipo() { "paper" => return "paper", "" => return "missing", _ => {} }
    if js(&meta()["version"]) != js(&ficha()["minecraft"]) { return "servidor"; }
    match std::fs::read(dir().join("mods").join(mod_nombre())) { Ok(a) => if a == crate::assets::MOD_JAR { "ok" } else { "old" }, _ => "old" }
}
/// Pone (o actualiza) el mod en el servidor de LiveTok.
pub fn install_bridge() -> bool {
    if tipo() != "mod" || bridge_state() == "servidor" { return false; }
    match crate::mcmundo::pone_mod(&dir().join("mods")) { Ok(true) => { line(&format!("[LiveTok] Mod {} instalado en el servidor", js(&ficha()["mod"]))); true } Ok(false) => false, Err(e) => { line(&format!("[LiveTok] ✖ {e}")); false } }
}
/// Avance de una tarea larga (copias del mundo).
pub fn avanza(que: &str, hecho: u64, total: u64) { emit_progress(json!({ "label": que, "done": hecho, "total": total })); }
pub fn sin_avance() { M.lock().progress = Value::Null; emit_status(); }
pub fn apunta(t: &str) { line(&format!("[LiveTok] {t}")); emit_status(); }

/// Entra, sale, servidor listo y resultado de una ronda, tal como los escriben el servidor con el mod y los de Paper.
static LINEAS: Lazy<[regex::Regex; 4]> = Lazy::new(|| {
    let p = r"^\[[\d:]+(?: INFO\]|\] \[Server thread/INFO\])(?: \(\w+\))?:? "; let r = |s: &str| regex::Regex::new(&format!("{p}{s}")).unwrap();
    [r(r"(?:System chat: )?(\w{3,16}) joined the game$"), r(r"(?:System chat: )?(\w{3,16}) left the game$"), r(r"Done \([\d.,]+s\)!"), r(r"(?:\[LiveTokBridge\] )?\[LiveTok\] (WIN|LOSE) \w+")]
});
fn line(raw: &str) {
    let ansi = regex::Regex::new(r"\x1b\[[0-9;]*m").unwrap();
    // Se exige el principio exacto de cada línea para que nadie la imite desde el chat.
    let [joined, left, done, fin] = &*LINEAS;
    let clean = ansi.replace_all(raw, "").replace('\r', "");
    for l in clean.split('\n') {
        if l.trim().is_empty() { continue; }
        { let mut i = M.lock(); i.lines.push_back(l.to_string()); if i.lines.len() > 1500 { i.lines.pop_front(); } }
        broadcast(json!({ "kind": "mcline", "line": l }));
        if let Some(c) = joined.captures(l) { M.lock().players.insert(c[1].to_string()); emit_status(); }
        if let Some(c) = left.captures(l) { M.lock().players.remove(&c[1]); emit_status(); }
        if let Some(c) = fin.captures(l) { let mut st = ST.lock(); if st.cfg["settings"]["modosSuma"] != json!(false) { st.wins_op(if &c[1] == "WIN" { "win" } else { "lose" }, 1.0); } }
        if done.is_match(l) && M.lock().state == "starting" { set_state("running", Value::Null); log("⛏ Servidor de Minecraft listo. Entra con: localhost"); if let Ok(h) = tokio::runtime::Handle::try_current() { h.spawn(async { for c in crate::mcmundo::reglas(None) { let _ = command(&c).await; } }); } }
    }
}

// ---------- descarga ----------
async fn download(url: &str, dest: &PathBuf, sha256: Option<String>, sha512: Option<String>, label: &str) -> anyhow::Result<()> {
    use sha2::Digest;
    let r = http().get(url).header("User-Agent", UA).send().await?;
    if !r.status().is_success() { anyhow::bail!("No se pudo descargar {label} (HTTP {})", r.status().as_u16()); }
    let total = r.content_length().unwrap_or(0);
    let tmp = PathBuf::from(format!("{}.part", dest.to_string_lossy()));
    let mut f = tokio::fs::File::create(&tmp).await?;
    let (mut h256, mut h512) = (sha2::Sha256::new(), sha2::Sha512::new());
    let mut done = 0u64;
    let mut stream = r.bytes_stream();
    while let Some(c) = stream.next().await {
        let c = c?; done += c.len() as u64;
        if sha512.is_some() { h512.update(&c) } else { h256.update(&c) }
        f.write_all(&c).await?;
        emit_progress(json!({ "label": label, "done": done, "total": total }));
    }
    f.flush().await?; drop(f);
    let digest: String = if sha512.is_some() { h512.finalize().iter().map(|b| format!("{b:02x}")).collect() } else { h256.finalize().iter().map(|b| format!("{b:02x}")).collect() };
    if let Some(exp) = sha512.or(sha256) {
        if !exp.is_empty() && digest != exp.to_lowercase() { let _ = std::fs::remove_file(&tmp); anyhow::bail!("{label}: la suma de verificación no coincide, descarga corrupta"); }
    }
    std::fs::rename(&tmp, dest)?;
    Ok(())
}

/// Texto de la consola: UTF-8 o, si Java usa la codificación de Windows, un carácter por byte.
fn texto_consola(b: &[u8]) -> String {
    let b = b.strip_suffix(b"\n").unwrap_or(b);
    std::str::from_utf8(b).map(str::to_string).unwrap_or_else(|_| b.iter().map(|c| *c as char).collect())
}
/// Lee línea a línea hasta el final. Una tilde mal codificada no puede cortar la lectura: el servidor se quedaría sin salida y se congelaría.
async fn lee_consola(r: impl tokio::io::AsyncRead + Unpin) {
    let (mut l, mut b) = (BufReader::new(r), Vec::new());
    while let Ok(n) = l.read_until(b'\n', &mut b).await { if n == 0 { break; } line(&texto_consola(&b)); b.clear(); }
}

fn java_major(bin: &str) -> i64 {
    let mut c = std::process::Command::new(bin);
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let Ok(o) = c.arg("-version").output() else { return 0 };
    let txt = format!("{}{}", String::from_utf8_lossy(&o.stderr), String::from_utf8_lossy(&o.stdout));
    let re = regex::Regex::new(r#"version "(\d+)(?:\.(\d+))?"#).unwrap();
    let Some(m) = re.captures(&txt) else { return 0 };
    if &m[1] == "1" { m.get(2).and_then(|x| x.as_str().parse().ok()).unwrap_or(0) } else { m[1].parse().unwrap_or(0) }
}
fn find_java(min: i64) -> Option<String> {
    let local = dir().join("java");
    if let Ok(rd) = std::fs::read_dir(&local) {
        for d in rd.flatten() { let bin = d.path().join("bin").join("java.exe"); if bin.exists() && java_major(&bin.to_string_lossy()) >= min { return Some(bin.to_string_lossy().to_string()); } }
    }
    if java_major("java") >= min { return Some("java".into()); }
    None
}
async fn ensure_java(min: i64) -> anyhow::Result<String> {
    if let Some(j) = find_java(min) { return Ok(j); }
    line(&format!("[LiveTok] No hay Java {min}+. Descargando Eclipse Temurin {min}…"));
    let mut assets = get_json(&format!("https://api.adoptium.net/v3/assets/latest/{min}/hotspot?architecture=x64&image_type=jre&os=windows&vendor=eclipse")).await?;
    if arr(&assets).is_empty() { assets = get_json(&format!("https://api.adoptium.net/v3/assets/latest/{min}/hotspot?architecture=x64&image_type=jdk&os=windows&vendor=eclipse")).await?; }
    let pkg = assets[0]["binary"]["package"].clone();
    if !truthy(&pkg) { anyhow::bail!("No se encontró Java {min} para descargar"); }
    let java_dir = dir().join("java"); std::fs::create_dir_all(&java_dir)?;
    let zip = java_dir.join(js(&pkg["name"]));
    download(&js(&pkg["link"]), &zip, Some(js(&pkg["checksum"])), None, &format!("Java {min}")).await?;
    set_state("installing", json!({ "label": "Descomprimiendo Java…", "done": 0, "total": 0 }));
    let (z, jd) = (zip.clone(), java_dir.clone());
    let res = tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        let f = std::fs::File::open(&z)?;
        zip::ZipArchive::new(f)?.extract(&jd)?; Ok(())
    }).await?;
    let _ = std::fs::remove_file(&zip);
    res.map_err(|e| anyhow::anyhow!("No se pudo descomprimir Java: {e}"))?;
    find_java(min).ok_or_else(|| anyhow::anyhow!("Java descargado pero no encontrado"))
}

fn suma(p: &PathBuf) -> String { use sha2::Digest; std::fs::read(p).map(|b| sha2::Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect()).unwrap_or_default() }
/// Crea el servidor con el mod, lo actualiza o pasa al mod uno de Paper (con una copia del mundo antes de tocar nada).
pub async fn install() -> anyhow::Result<()> {
    if M.lock().running { anyhow::bail!("Detén el servidor antes de instalar o actualizar"); }
    if M.lock().state == "installing" { anyhow::bail!("Ya se está instalando"); }
    let f = ficha(); let (mc, antes, tenia) = (js(&f["minecraft"]), tipo(), js(&meta()["version"]));
    if arr(&f["piezas"]).is_empty() { anyhow::bail!("Falta la lista de piezas del servidor"); }
    if !antes.is_empty() && mayor(&tenia, &mc) { anyhow::bail!("Tu mundo es de Minecraft {tenia} y el mod es para la {mc}. Un mundo no se puede abrir con una versión más antigua: crea un mundo nuevo o espera a la próxima versión de LiveTok."); }
    std::fs::create_dir_all(fab())?;
    set_state("installing", json!({ "label": "Preparando…", "done": 0, "total": 0 }));
    let r: anyhow::Result<()> = async {
        for p in arr(&f["piezas"]) {
            let (n, bien) = (js(&p["archivo"]), js(&p["sha256"])); let dst = fab().join(&n); if suma(&dst) == bien { continue; }
            // Paper ya tenía descargado el mismo servidor de Mojang.
            let viejo = dir().join("cache").join(format!("mojang_{mc}.jar")); if n.starts_with("servidor-") && viejo.is_file() && suma(&viejo) == bien { std::fs::copy(&viejo, &dst)?; continue; }
            download(&js(&p["url"]), &dst, Some(bien), None, if n.starts_with("servidor-") { "Servidor de Minecraft" } else { "Cargador del mod" }).await?;
        }
        let min = n0(&f["java"]) as i64; let java = ensure_java(min).await?;
        if antes == "paper" { set_state("installing", json!({ "label": "Guardando una copia del mundo…", "done": 0, "total": 0 })); tokio::task::spawn_blocking(crate::mcmundo::convierte).await??; }
        if antes == "mod" && tenia != mc { let m = format!("Antes de actualizar a Minecraft {mc}"); tokio::task::spawn_blocking(move || crate::mcmundo::antes_de_subir(&m)).await??; }
        let nombres: Vec<String> = arr(&f["piezas"]).iter().map(|p| js(&p["archivo"])).collect();
        for e in std::fs::read_dir(fab())?.flatten() { let n = e.file_name().to_string_lossy().to_string(); if n.ends_with(".jar") && !nombres.contains(&n) { let _ = std::fs::remove_file(e.path()); } }
        pone_meta(&json!({ "tipo": "mod", "version": mc, "cargador": f["cargador"], "java": java, "minJava": min, "piezas": nombres }));
        configure(); install_bridge();
        { let mut st = ST.lock(); st.cfg["settings"]["server"]["version"] = json!(mc); store::save_now(&st); }
        line(&format!("[LiveTok] ✔ Servidor {mc} con el mod listo.{}", if eula_accepted() { " Pulsa Iniciar." } else { " Acepta el EULA de Minecraft y pulsa Iniciar." }));
        set_state("stopped", Value::Null);
        Ok(())
    }.await;
    if let Err(e) = &r { line(&format!("[LiveTok] ✖ {e}")); set_state("stopped", Value::Null); }
    r
}

/// server.properties con RCON activado; la contraseña se guarda también en los ajustes de LiveTok.
pub fn configure() {
    let es_mod = tipo() == "mod"; let mut props = crate::mcmundo::lee_props();
    let mut st = ST.lock();
    let s = &st.cfg["settings"];
    let cfg = s["server"].clone();
    let pass = crate::mcmundo::prop(&props, "rcon.password").filter(|p| !p.is_empty()).map(String::from).unwrap_or_else(|| rand_hex(12));
    let mut set = |k: &str, v: String, force: bool| crate::mcmundo::pon(&mut props, k, v, force);
    set("enable-rcon", "true".into(), true);
    set("rcon.port", if truthy(&s["rcon"]["port"]) { js(&s["rcon"]["port"]) } else { "25575".into() }, false);
    set("rcon.password", pass.clone(), true);
    set("broadcast-rcon-to-ops", "false".into(), false);
    set("motd", so(&cfg["motd"], "LiveTok Server"), true);
    set("gamemode", so(&cfg["gamemode"], "survival"), true);
    set("difficulty", so(&cfg["difficulty"], "normal"), true);
    set("spawn-protection", "0".into(), false);
    set("online-mode", if cfg["cuentas"] == json!(false) { "false" } else { "true" }.into(), cfg["cuentas"].is_boolean());
    set("white-list", "false".into(), false);
    set("max-players", "20".into(), false);
    // Los efectos lanzan por los aires y mueven muchos bloques: sin esto el juego echa al jugador o se apaga solo.
    set("allow-flight", "true".into(), es_mod);
    set("max-tick-time", "-1".into(), es_mod);
    set("server-port", "25565".into(), false);
    crate::mcmundo::escribe_props(&props);
    let port = crate::mcmundo::prop(&props, "rcon.port").and_then(|p| p.trim().parse::<f64>().ok()).unwrap_or(f64::NAN);
    st.cfg["settings"]["rcon"] = json!({ "host": "127.0.0.1", "port": jn(port), "password": pass });
    if js(&st.cfg["settings"]["mcMode"]) != "bedrock" { st.cfg["settings"]["mcMode"] = json!("java"); }
    store::save_now(&st);
}

pub fn eula_accepted() -> bool {
    std::fs::read_to_string(dir().join("eula.txt")).map_or(false, |t| regex::Regex::new(r"(?i)eula\s*=\s*true").unwrap().is_match(&t))
}
/// Solo se llama cuando el usuario marca la casilla del EULA en la interfaz.
pub fn accept_eula() {
    let _ = std::fs::create_dir_all(dir());
    let iso = chrono_like_iso(now_ms());
    let _ = std::fs::write(dir().join("eula.txt"), format!("#Aceptado por el usuario en LiveTok (https://aka.ms/MinecraftEULA)\n#{iso}\neula=true\n"));
    emit_status();
}
fn chrono_like_iso(ms: i64) -> String {
    let secs = ms.div_euclid(1000); let days = secs.div_euclid(86400); let rem = secs.rem_euclid(86400);
    let (y, m, d) = civil(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", rem / 3600, rem % 3600 / 60, rem % 60, ms.rem_euclid(1000))
}
fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn start() -> anyhow::Result<()> {
    if M.lock().running { anyhow::bail!("El servidor ya está en marcha"); }
    let m = meta();
    let t = tipo(); if t.is_empty() { anyhow::bail!("Primero crea el servidor"); }
    if M.lock().state == "installing" { anyhow::bail!("Espera a que termine la instalación"); }
    if !eula_accepted() { anyhow::bail!("Tienes que aceptar el EULA de Minecraft"); }
    let java = find_java(if truthy(&m["minJava"]) { n0(&m["minJava"]) as i64 } else { 21 }).ok_or_else(|| anyhow::anyhow!("No se encuentra Java; reinstala el servidor"))?;
    configure();
    install_bridge();
    let ram = clampf(nd(&ST.lock().cfg["settings"]["server"]["ram"], 4.0), 1.0, 64.0) as i64;
    let args = vec![format!("-Xms{}G", (ram / 2).max(1)), format!("-Xmx{ram}G"), "-XX:+UseG1GC".into(), "-Dfile.encoding=UTF-8".into(), "-Dstdout.encoding=UTF-8".into(), "-Dstderr.encoding=UTF-8".into(), "-Dsun.stdout.encoding=UTF-8".into(), "-Dsun.stderr.encoding=UTF-8".into()];
    let args = args.into_iter().chain(if t == "paper" { vec!["-jar".to_string(), "paper.jar".into(), "--nogui".into()] } else {
        let l: Vec<String> = arr(&m["piezas"]).iter().map(js).collect(); let srv = l.iter().find(|x| x.starts_with("servidor-")).cloned().unwrap_or_default();
        vec![format!("-Dfabric.gameJarPath.server=fabric/{srv}"), "-cp".into(), l.iter().filter(|x| **x != srv).map(|x| format!("fabric/{x}")).collect::<Vec<_>>().join(";"), "net.fabricmc.loader.impl.launch.knot.KnotServer".into(), "nogui".into()]
    }).collect::<Vec<_>>();
    M.lock().players.clear();
    let exe = std::path::Path::new(&java).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or(java.clone());
    line(&format!("[LiveTok] Iniciando Minecraft {} con {exe} y {ram} GB", js(&m["version"])));
    let mut c = tokio::process::Command::new(&java);
    c.args(&args).current_dir(dir()).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    #[cfg(windows)] { c.creation_flags(0x0800_0000); }
    let mut child = c.spawn().map_err(|e| { line(&format!("[LiveTok] ✖ {e}")); anyhow::anyhow!(e) })?;
    let (out, err) = (child.stdout.take(), child.stderr.take());
    let stdin = child.stdin.take();
    let (etx, erx) = tokio::sync::oneshot::channel();
    { let mut i = M.lock(); i.running = true; i.exit = Some(erx); }
    tokio::spawn(async move { *STDIN.lock().await = stdin; });
    set_state("starting", Value::Null);
    if let Some(o) = out { tokio::spawn(lee_consola(o)); }
    if let Some(e) = err { tokio::spawn(lee_consola(e)); }
    tokio::spawn(async move {
        let code = child.wait().await.ok().and_then(|s| s.code());
        { let mut i = M.lock(); i.running = false; i.players.clear(); }
        *STDIN.lock().await = None;
        line(&format!("[LiveTok] Servidor detenido (código {})", code.map_or("null".into(), |c| c.to_string())));
        set_state("stopped", Value::Null);
        let _ = etx.send(());
    });
    Ok(())
}

pub async fn command(cmd: &str) -> anyhow::Result<()> {
    if !M.lock().running { anyhow::bail!("El servidor no está en marcha"); }
    line(&format!("> {cmd}"));
    let mut g = STDIN.lock().await;
    if let Some(s) = g.as_mut() { s.write_all(format!("{}\n", cmd.strip_prefix('/').unwrap_or(cmd)).as_bytes()).await?; s.flush().await?; }
    Ok(())
}

pub async fn stop() {
    let rx = { let mut i = M.lock(); if !i.running { return; } i.exit.take() };
    set_state("stopping", Value::Null);
    { let mut g = STDIN.lock().await; if let Some(s) = g.as_mut() { let _ = s.write_all(b"stop\n").await; let _ = s.flush().await; } }
    if let Some(rx) = rx { let _ = tokio::time::timeout(std::time::Duration::from_secs(30), rx).await; }
}

// ---------- mods del servidor (Modrinth); en los servidores Paper, plugins ----------
pub fn list_plugins() -> Value {
    let mut v: Vec<String> = std::fs::read_dir(carpeta()).map(|d| d.flatten().filter_map(|e| e.file_name().to_str().filter(|n| n.ends_with(".jar") && !n.starts_with("livetok-mc-") && *n != "LiveTokBridge.jar").map(String::from)).collect()).unwrap_or_default();
    v.sort(); json!(v)
}
pub async fn search_plugins(query: &str) -> anyhow::Result<Value> {
    let f = if tipo() == "paper" { r#"[["project_type:plugin"],["categories:paper","categories:spigot","categories:bukkit"]]"#.to_string() } else { format!(r#"[["project_type:mod"],["categories:fabric"],["versions:{}"],["server_side:required","server_side:optional"]]"#, js(&ficha()["minecraft"])) };
    let facets = urlencoding::encode(&f).to_string();
    let r = get_json(&format!("https://api.modrinth.com/v2/search?limit=20&index=relevance&query={}&facets={facets}", urlencoding::encode(query))).await?;
    Ok(Value::Array(arr(&r["hits"]).iter().map(|h| {
        let vs = arr(&h["versions"]); let s = vs.len().saturating_sub(3);
        json!({ "id": h["project_id"], "slug": h["slug"], "title": h["title"], "description": h["description"], "downloads": h["downloads"], "icon": h["icon_url"], "versions": if h["versions"].is_array() { json!(vs[s..].to_vec()) } else { Value::Null } })
    }).collect()))
}
pub async fn install_plugin(project_id: &str) -> anyhow::Result<String> {
    let v = js(&meta()["version"]); let has_v = truthy(&meta()["version"]);
    let paper = tipo() == "paper"; let loaders = urlencoding::encode(if paper { r#"["paper","spigot","bukkit"]"# } else { r#"["fabric"]"# }).to_string();
    let gv = if has_v { format!("&game_versions={}", urlencoding::encode(&format!("[\"{v}\"]"))) } else { String::new() };
    let list = get_json(&format!("https://api.modrinth.com/v2/project/{}/version?loaders={loaders}{gv}", urlencoding::encode(project_id))).await?;
    if arr(&list).is_empty() && has_v { anyhow::bail!("No tiene versión para Minecraft {v}"); }
    let ver = arr(&list).iter().find(|x| x["version_type"] == "release").or(arr(&list).first()).cloned().unwrap_or(Value::Null);
    let file = arr(&ver["files"]).iter().find(|f| truthy(&f["primary"])).or(arr(&ver["files"]).first()).cloned().unwrap_or(Value::Null);
    if !truthy(&file) || !js(&file["filename"]).ends_with(".jar") { anyhow::bail!("No tiene un archivo .jar que se pueda descargar"); }
    let name = crate::sounds::base_name(&js(&file["filename"]));
    let d = carpeta(); std::fs::create_dir_all(&d)?;
    let sha = if truthy(&file["hashes"]["sha512"]) { Some(js(&file["hashes"]["sha512"])) } else { None };
    download(&js(&file["url"]), &d.join(&name), None, sha.or(Some(String::new())), &name).await?;
    M.lock().progress = Value::Null;
    let faltan = arr(&ver["dependencies"]).iter().filter(|x| x["dependency_type"] == "required" && x["project_id"] != "P7dR8mSH").count();
    line(&format!("[LiveTok] Instalado: {name} ({}). Reinicia el servidor para activarlo.{}", js(&ver["version_number"]), if faltan > 0 { " Necesita otros mods: míralos en su página de Modrinth." } else { "" }));
    emit_status();
    Ok(name)
}
pub fn remove_plugin(name: &str) -> anyhow::Result<()> {
    let f = carpeta().join(crate::sounds::base_name(name));
    if !f.to_string_lossy().ends_with(".jar") || !f.exists() { anyhow::bail!("No está instalado"); }
    if M.lock().running { anyhow::bail!("Detén el servidor para quitarlo"); }
    std::fs::remove_file(f)?;
    emit_status();
    Ok(())
}
pub fn open_folder() { let _ = std::fs::create_dir_all(dir()); let _ = std::process::Command::new("explorer.exe").arg(dir()).spawn(); }
pub fn installed() -> bool { !tipo().is_empty() }

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn consola_con_tildes() {
        assert_eq!(texto_consola("Construcción · 16 trozos\n".as_bytes()), "Construcción · 16 trozos");
        assert_eq!(texto_consola(b"Construcci\xf3n \xb7 16 trozos\r\n"), "Construcción · 16 trozos\r");
    }
    #[tokio::test]
    async fn descarga_y_comprueba() {
        let datos = vec![7u8; 300_000]; let suma256: String = { use sha2::Digest; sha2::Sha256::digest(&datos).iter().map(|x| format!("{x:02x}")).collect() };
        let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let url = format!("http://{}/pieza.jar", s.local_addr().unwrap()); let d2 = datos.clone();
        std::thread::spawn(move || for c in s.incoming().take(2) { use std::io::{Read, Write}; let mut c = c.unwrap(); let mut b = [0u8; 2048]; let _ = c.read(&mut b); let _ = c.write_all(format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", d2.len()).as_bytes()); let _ = c.write_all(&d2); });
        let dst = std::env::temp_dir().join(format!("lt-pieza-{}.jar", std::process::id()));
        download(&url, &dst, Some(suma256.clone()), None, "x").await.unwrap(); assert_eq!(suma(&dst), suma256); std::fs::remove_file(&dst).unwrap();
        assert!(download(&url, &dst, Some("0".repeat(64)), None, "x").await.is_err()); assert!(!dst.exists());
    }
    #[test]
    fn versiones() { assert!(mayor("26.3", "1.21.11")); assert!(mayor("26.3.1", "26.3")); assert!(!mayor("26.3", "26.3")); assert!(!mayor("1.21.4", "1.21.11")); assert!(mayor("1.21.11", "")); }
    #[test]
    fn lineas_del_servidor() {
        let [e, s, d, f] = &*LINEAS; let n = |r: &regex::Regex, t: &str| r.captures(t).map(|c| c[1].to_string());
        for (t, j) in [("[15:52:50] [Server thread/INFO]: System chat: Ana joined the game", "Ana"), ("[15:52:50 INFO]: Leo_1 joined the game", "Leo_1"), ("[15:52:50] [Server thread/INFO] (Minecraft) Ana joined the game", "Ana")] { assert_eq!(n(e, t).as_deref(), Some(j), "{t}"); }
        assert_eq!(n(s, "[15:52:50] [Server thread/INFO]: System chat: Ana left the game").as_deref(), Some("Ana"));
        assert!(d.is_match("[15:52:16] [Server thread/INFO]: Done (0.606s)! For help, type \"help\"")); assert!(d.is_match("[15:52:16 INFO]: Done (4.1s)! For help"));
        assert_eq!(n(f, "[15:52:16] [Server thread/INFO]: [LiveTok] WIN caja 3").as_deref(), Some("WIN")); assert_eq!(n(f, "[15:52:16 INFO]: [LiveTokBridge] [LiveTok] LOSE caja").as_deref(), Some("LOSE"));
        // Nadie lo puede imitar escribiendo en el chat del juego o del directo.
        for t in ["[15:52:50] [Server thread/INFO]: System chat: [♪ LIVE] x: Ana joined the game", "[15:52:50] [Server thread/INFO]: <Ana> [LiveTok] WIN caja 3", "[15:52:50 INFO]: <Leo> Bob joined the game"] { assert!(!e.is_match(t) && !f.is_match(t), "{t}"); }
    }
    #[tokio::test]
    async fn una_tilde_no_corta_la_consola() {
        lee_consola(&b"uno\nd\xf3s\ntres prueba-consola"[..]).await;
        let l = lines(3); assert_eq!(l.as_array().map(Vec::len), Some(3)); assert_eq!(l[1], "dós"); assert_eq!(l[2], "tres prueba-consola");
    }
}
