//! Mundos del servidor de Minecraft (reiniciar, copias, reglas) y el mod en el Minecraft de este PC.
use crate::mcserver as srv;
use crate::state::ST;
use crate::store::data_dir;
use crate::util::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

// ---------- server.properties ----------
pub type Props = Vec<(String, String)>;
fn fprops() -> PathBuf { srv::dir().join("server.properties") }
pub fn lee_props() -> Props {
    let mut o: Props = vec![];
    for l in std::fs::read_to_string(fprops()).unwrap_or_default().lines() {
        if l.trim_start().starts_with('#') { continue; }
        if let Some((k, v)) = l.split_once('=') { let k = k.trim().to_string(); if let Some(p) = o.iter_mut().find(|p| p.0 == k) { p.1 = v.to_string() } else { o.push((k, v.to_string())) } }
    }
    o
}
pub fn escribe_props(p: &Props) { let _ = std::fs::write(fprops(), format!("#Generado por LiveTok\n{}\n", p.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("\n"))); }
pub fn prop<'a>(p: &'a Props, k: &str) -> Option<&'a str> { p.iter().find(|x| x.0 == k).map(|x| x.1.as_str()) }
/// Pone un valor. Sin `fuerza` solo si todavía no existe.
pub fn pon(p: &mut Props, k: &str, v: String, fuerza: bool) { if let Some(x) = p.iter_mut().find(|x| x.0 == k) { if fuerza { x.1 = v } } else { p.push((k.into(), v)) } }

// ---------- mundos y copias ----------
fn copias_dir() -> PathBuf { data_dir().join("minecraft-copias") }
fn nivel() -> String {
    let n = prop(&lee_props(), "level-name").unwrap_or("world").trim().to_string();
    if n.is_empty() || n.contains(['/', '\\', ':']) || n.contains("..") { "world".into() } else { n }
}
/// Carpetas del mundo actual (Paper guardaba el Nether y el End aparte).
fn mundos() -> Vec<String> { let n = nivel(); [n.clone(), format!("{n}_nether"), format!("{n}_the_end")].into_iter().filter(|x| srv::dir().join(x).is_dir()).collect() }
fn pesa(d: &Path) -> u64 { std::fs::read_dir(d).map(|r| r.flatten().map(|e| match e.metadata() { Ok(m) if m.is_dir() => pesa(&e.path()), Ok(m) => m.len(), _ => 0 }).sum()).unwrap_or(0) }
fn libre(d: &Path) -> u64 {
    use std::os::windows::ffi::OsStrExt;
    let w: Vec<u16> = d.as_os_str().encode_wide().chain([0]).collect(); let mut n = 0u64;
    if unsafe { windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(w.as_ptr(), &mut n, std::ptr::null_mut(), std::ptr::null_mut()) } == 0 { u64::MAX } else { n }
}
fn copia_dir(de: &Path, a: &Path, hecho: &mut u64, total: u64) -> anyhow::Result<()> {
    std::fs::create_dir_all(a)?;
    for e in std::fs::read_dir(de)?.flatten() {
        let (p, q) = (e.path(), a.join(e.file_name()));
        if e.metadata()?.is_dir() { copia_dir(&p, &q, hecho, total)?; continue; }
        if e.file_name() == "session.lock" { continue; }
        std::fs::copy(&p, &q)?; *hecho += e.metadata()?.len();
        srv::avanza("Guardando una copia del mundo", *hecho, total);
    }
    Ok(())
}
/// Semilla del mundo actual, leída de sus archivos (o de los ajustes si aún no se ha creado).
pub fn semilla() -> Option<i64> { semilla_de(&srv::dir().join(nivel())) }
fn semilla_de(w: &Path) -> Option<i64> {
    use std::io::Read;
    for f in ["data/minecraft/world_gen_settings.dat", "dimensions/minecraft/overworld/data/minecraft/world_gen_settings.dat", "level.dat"] {
        let Ok(b) = std::fs::read(w.join(f)) else { continue }; let mut t = vec![];
        if flate2::read::GzDecoder::new(&b[..]).read_to_end(&mut t).is_err() { continue; }
        let k = b"\x04\x00\x04seed"; let Some(i) = t.windows(k.len()).position(|x| x == k) else { continue };
        if let Some(n) = t.get(i + k.len()..i + k.len() + 8) { return Some(i64::from_be_bytes(n.try_into().unwrap())); }
    }
    None
}
fn ficha_copia(motivo: &str, bytes: u64) -> Value {
    let m = srv::meta(); let p = lee_props();
    json!({ "fecha": now_ms(), "motivo": motivo, "version": so(&m["version"], ""), "tipo": srv::tipo(), "bytes": bytes, "nivel": nivel(), "semilla": semilla().map(|s| s.to_string()), "forma": prop(&p, "level-type").unwrap_or("minecraft\\:normal"), "meta": m })
}
fn carpeta_nueva() -> anyhow::Result<PathBuf> { let d = copias_dir().join(now_ms().to_string()); std::fs::create_dir_all(&d)?; Ok(d) }
/// Guarda el mundo en una copia nueva. `mueve`: el mundo deja de estar en el servidor (es instantáneo).
fn guarda(motivo: &str, mueve: bool) -> anyhow::Result<PathBuf> {
    let ms = mundos(); let total: u64 = ms.iter().map(|m| pesa(&srv::dir().join(m))).sum();
    if !mueve && libre(&srv::dir()) < total + 300_000_000 { anyhow::bail!("No hay espacio en el disco para guardar la copia ({} MB)", total / 1_000_000); }
    let f = ficha_copia(motivo, total); let d = carpeta_nueva()?;
    let r = (|| -> anyhow::Result<()> {
        let mut n = 0;
        for m in &ms { let (a, b) = (srv::dir().join(m), d.join(m)); if mueve { std::fs::rename(&a, &b).map_err(|e| anyhow::anyhow!("No se pudo apartar el mundo. Cierra lo que esté usando su carpeta ({e})"))?; } else { copia_dir(&a, &b, &mut n, total)?; } }
        let _ = std::fs::copy(fprops(), d.join("server.properties"));
        std::fs::write(d.join("copia.json"), serde_json::to_string_pretty(&f)?)?; Ok(())
    })();
    if let Err(e) = r {
        // Si se quedó a medias, todo vuelve a su sitio.
        if mueve { for m in &ms { let _ = std::fs::rename(d.join(m), srv::dir().join(m)); } }
        let _ = std::fs::remove_dir_all(&d); return Err(e);
    }
    Ok(d)
}
fn id_ok(id: &str) -> anyhow::Result<PathBuf> { let d = copias_dir().join(id); if id.len() < 10 || !id.bytes().all(|c| c.is_ascii_digit()) || !d.join("copia.json").is_file() { anyhow::bail!("Copia no encontrada"); } Ok(d) }
fn lee_copia(d: &Path) -> Option<Value> { serde_json::from_str(&std::fs::read_to_string(d.join("copia.json")).ok()?).ok() }
pub fn copias() -> Value {
    let mut v: Vec<Value> = std::fs::read_dir(copias_dir()).map(|r| r.flatten().filter_map(|e| { let c = lee_copia(&e.path())?; Some(json!({ "id": e.file_name().to_string_lossy(), "fecha": c["fecha"], "motivo": c["motivo"], "version": c["version"], "tipo": c["tipo"], "bytes": c["bytes"], "semilla": c["semilla"] })) }).collect()).unwrap_or_default();
    v.sort_by_key(|x| -(n0(&x["fecha"]) as i64)); Value::Array(v)
}
/// Para el servidor si estaba encendido. Devuelve si hay que volver a encenderlo.
async fn detiene() -> anyhow::Result<bool> {
    match srv::state() { "stopped" => return Ok(false), "installing" => anyhow::bail!("Espera a que termine la instalación"), _ => {} }
    srv::stop().await; if srv::state() != "stopped" { anyhow::bail!("El servidor no se ha detenido todavía. Prueba otra vez en unos segundos"); } Ok(true)
}
/// Empieza un mundo nuevo: mismo mapa, uno al azar o con una semilla escrita.
pub async fn nuevo(b: &Value) -> anyhow::Result<Value> {
    if !srv::installed() { anyhow::bail!("Primero crea el servidor"); }
    let forma = match js(&b["forma"]).as_str() { "plano" => "flat", "grande" => "large_biomes", "montes" => "amplified", _ => "normal" };
    let semilla = match js(&b["mapa"]).as_str() { "mismo" => semilla().map(|s| s.to_string()).unwrap_or_default(), "semilla" => cut(js(&b["semilla"]).trim(), 60).chars().filter(|c| !c.is_control() && *c != '\\').collect(), _ => String::new() };
    let copia = b["copia"] != json!(false); let vuelve = detiene().await?;
    tokio::task::spawn_blocking(move || -> anyhow::Result<()> { if !mundos().is_empty() { let d = guarda("Antes de reiniciar el mundo", true)?; if !copia { let _ = std::fs::remove_dir_all(d); } } Ok(()) }).await??;
    let mut p = lee_props(); pon(&mut p, "level-seed", semilla, true); pon(&mut p, "level-type", format!("minecraft\\:{forma}"), true); escribe_props(&p);
    srv::apunta("Mundo nuevo listo. Se genera al arrancar.");
    if vuelve { srv::start()?; } Ok(json!({ "arranca": vuelve }))
}
/// Guarda una copia sin parar el servidor.
pub async fn copia_ahora() -> anyhow::Result<()> {
    if mundos().is_empty() { anyhow::bail!("Todavía no hay ningún mundo que guardar"); }
    let viva = srv::state() == "running"; if !viva && srv::state() != "stopped" { anyhow::bail!("Espera a que el servidor termine de arrancar"); }
    if viva { srv::command("save-off").await?; srv::command("save-all flush").await?; tokio::time::sleep(std::time::Duration::from_secs(3)).await; }
    let r = tokio::task::spawn_blocking(|| guarda("Copia guardada a mano", false).map(|_| ())).await?; srv::sin_avance();
    if viva { let _ = srv::command("save-on").await; } r
}
/// Cambia el mundo actual por el de una copia; el actual queda guardado como otra copia.
pub async fn restaura(id: &str) -> anyhow::Result<Value> {
    let d = id_ok(id)?; let c = lee_copia(&d).unwrap_or(json!({})); let vuelve = detiene().await?;
    let deja = d.clone();
    tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        let era = srv::tipo(); if mundos().is_empty() && era != "paper" { for e in std::fs::read_dir(&deja)?.flatten() { if e.path().is_dir() { std::fs::rename(e.path(), srv::dir().join(e.file_name()))?; } } return Ok(()); }
        let nueva = guarda("Antes de recuperar otra copia", true)?; if era == "paper" { let _ = std::fs::rename(srv::dir().join("paper.jar"), nueva.join("paper.jar")); }
        for e in std::fs::read_dir(&deja)?.flatten() { if e.path().is_dir() { std::fs::rename(e.path(), srv::dir().join(e.file_name()))?; } }
        Ok(())
    }).await??;
    if js(&c["tipo"]) == "paper" && d.join("paper.jar").exists() { std::fs::rename(d.join("paper.jar"), srv::dir().join("paper.jar"))?; srv::pone_meta(&c["meta"]); }
    let mut p = lee_props(); pon(&mut p, "level-name", so(&c["nivel"], "world"), true); pon(&mut p, "level-seed", so(&c["semilla"], ""), true); pon(&mut p, "level-type", so(&c["forma"], "minecraft\\:normal"), true); escribe_props(&p);
    let _ = std::fs::remove_dir_all(&d); srv::apunta("Copia recuperada. El mundo de antes también está guardado.");
    if vuelve { srv::start()?; } Ok(json!({ "arranca": vuelve }))
}
pub fn borra(id: &str) -> anyhow::Result<()> { std::fs::remove_dir_all(id_ok(id)?)?; Ok(()) }

/// Un mundo abierto con una versión nueva ya no vuelve atrás: antes se guarda.
pub fn antes_de_subir(motivo: &str) -> anyhow::Result<()> { if !mundos().is_empty() { guarda(motivo, false)?; } Ok(()) }
/// Copia del servidor antes de pasarlo al mod y arreglo de las carpetas que Paper guarda a su manera.
pub fn convierte() -> anyhow::Result<()> {
    if !mundos().is_empty() { let d = guarda("Antes de pasar el servidor al mod", false)?; std::fs::rename(srv::dir().join("paper.jar"), d.join("paper.jar"))?; } else { let _ = std::fs::remove_file(srv::dir().join("paper.jar")); }
    une(&srv::dir(), &nivel())
}
fn une(d: &Path, n: &str) -> anyhow::Result<()> {
    let w = d.join(n);
    for (x, dim) in [("nether", "DIM-1"), ("the_end", "DIM1")] {
        let (de, a) = (d.join(format!("{n}_{x}")).join(dim), w.join(dim)); if de.is_dir() && pesa(&a) == 0 { let _ = std::fs::remove_dir_all(&a); std::fs::create_dir_all(&w)?; std::fs::rename(&de, &a)?; let _ = std::fs::remove_dir_all(d.join(format!("{n}_{x}"))); }
    }
    // Desde la 26.1, Paper guarda la semilla, las reglas y la hora dentro de cada dimensión; el juego normal las busca en la raíz.
    let (de, a) = (w.join("dimensions/minecraft/overworld/data/minecraft"), w.join("data/minecraft"));
    if de.join("world_gen_settings.dat").is_file() && !a.join("world_gen_settings.dat").exists() {
        std::fs::create_dir_all(&a)?; for f in ["world_gen_settings", "game_rules", "scheduled_events", "weather", "world_clocks", "wandering_trader"] { let f = format!("{f}.dat"); if de.join(&f).is_file() { std::fs::copy(de.join(&f), a.join(&f))?; } }
    }
    Ok(())
}

// ---------- reglas del mundo ----------
/// Reglas que se manejan desde el panel: clave, nombre nuevo, nombre antiguo (hasta la 1.21.10) y orden extra.
const REGLAS: [(&str, &str, &str, bool, &str); 4] = [("inventario", "keep_inventory", "keepInventory", false, ""), ("dia", "advance_time", "doDaylightCycle", true, "time set day"), ("sol", "advance_weather", "doWeatherCycle", true, "weather clear"), ("paz", "spawn_monsters", "doMobSpawning", true, "")];
/// Órdenes para dejar las reglas como están en los ajustes (o solo la que se acaba de tocar).
pub fn reglas(solo: Option<&str>) -> Vec<String> {
    let c = ST.lock().cfg["settings"]["server"]["reglas"].clone(); let v = js(&srv::meta()["version"]); let nuevas = !srv::mayor("1.21.11", &v); let mut o = vec![];
    for (k, n, a, inv, extra) in REGLAS { if solo.map_or(false, |s| s != k) { continue; } let Some(b) = c[k].as_bool() else { continue }; o.push(format!("gamerule {} {}", if nuevas { n } else { a }, b != inv)); if b && !extra.is_empty() { o.push(extra.into()); } }
    o
}
pub fn regla_ok(k: &str) -> bool { REGLAS.iter().any(|r| r.0 == k) }

// ---------- el mod en el Minecraft de este PC ----------
fn lee(p: PathBuf) -> Value { std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or(Value::Null) }
fn subcarpetas(d: PathBuf) -> Vec<PathBuf> { std::fs::read_dir(d).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default() }
fn nombre(p: &Path) -> String { p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default() }
/// (nombre, lanzador, carpeta del juego, versión de Minecraft, cargador)
fn busca() -> Vec<(String, &'static str, PathBuf, String, String)> {
    let ap = PathBuf::from(std::env::var("APPDATA").unwrap_or_default()); let casa = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()); let mut o = vec![];
    let re = regex::Regex::new(r"^fabric-loader-[\w.+-]+?-(\d+\.\d+(?:\.\d+)?)$").unwrap();
    let mut of: Vec<String> = subcarpetas(ap.join(".minecraft/versions")).iter().filter_map(|p| re.captures(&nombre(p)).map(|c| c[1].to_string())).collect(); of.sort();
    if ap.join(".minecraft").is_dir() { let mc = js(&srv::ficha()["minecraft"]); let v = if of.contains(&mc) { mc } else { of.last().cloned().unwrap_or_default() }; let f = if v.is_empty() { "" } else { "fabric" }; o.push(("Minecraft".into(), "Lanzador oficial", ap.join(".minecraft"), v, f.into())); }
    for i in arr(&lee(ap.join(".sklauncher/instances.json"))["instances"]) { let d = PathBuf::from(js(&i["directory"])); let v = js(&i["minecraftVersion"]); if d.is_dir() && v.starts_with(|c: char| c.is_ascii_digit()) { o.push((so(&i["name"], &nombre(&d)), "SKlauncher", d, v, so(&i["gameType"], ""))); } }
    for (raiz, l) in [("PrismLauncher", "Prism Launcher"), ("MultiMC", "MultiMC"), ("PolyMC", "PolyMC")] {
        for d in subcarpetas(ap.join(raiz).join("instances")) {
            let c = lee(d.join("mmc-pack.json")); let v = |u: &str| arr(&c["components"]).iter().find(|x| x["uid"] == u).map(|x| js(&x["version"])); let Some(mc) = v("net.minecraft") else { continue };
            let j = ["minecraft", ".minecraft"].iter().map(|x| d.join(x)).find(|p| p.is_dir()).unwrap_or(d.join("minecraft"));
            o.push((nombre(&d), l, j, mc, if v("net.fabricmc.fabric-loader").is_some() { "fabric".into() } else { String::new() }));
        }
    }
    for d in subcarpetas(casa.join("curseforge/minecraft/Instances")) { let c = lee(d.join("minecraftinstance.json")); if c.is_object() { o.push((so(&c["name"], &nombre(&d)), "CurseForge", d, js(&c["gameVersion"]), if js(&c["baseModLoader"]["name"]).starts_with("fabric") { "fabric".into() } else { String::new() })); } }
    for d in subcarpetas(ap.join("ModrinthApp/profiles")) { o.push((nombre(&d), "Modrinth", d, String::new(), String::new())); }
    o
}
fn es_mod(n: &str) -> bool { n.starts_with("livetok-mc-") && n.ends_with(".jar") }
fn estado_mod(d: &Path) -> &'static str {
    let l: Vec<PathBuf> = std::fs::read_dir(d.join("mods")).map(|r| r.flatten().filter(|e| es_mod(&e.file_name().to_string_lossy())).map(|e| e.path()).collect()).unwrap_or_default();
    if l.is_empty() { "falta" } else if l.len() == 1 && std::fs::read(&l[0]).map_or(false, |b| b == crate::assets::MOD_JAR) { "ok" } else { "viejo" }
}
/// Instalaciones de Minecraft de este PC. `vale`: sí, no o no se sabe (Modrinth no lo guarda en un archivo legible).
pub fn juegos() -> Value {
    let mc = js(&srv::ficha()["minecraft"]);
    let mut v: Vec<Value> = busca().into_iter().map(|(n, l, d, v, c)| { let vale = if v.is_empty() && l == "Modrinth" { Value::Null } else { json!(v == mc && c == "fabric") }; json!({ "nombre": n, "lanzador": l, "ruta": d.to_string_lossy(), "mc": v, "fabric": c == "fabric", "vale": vale, "estado": estado_mod(&d) }) }).collect();
    v.sort_by_key(|x| if x["vale"] == json!(true) { 0 } else if x["vale"].is_null() { 1 } else { 2 }); Value::Array(v)
}
/// Deja en `mods` solo la versión actual del mod.
pub fn pone_mod(mods: &Path) -> anyhow::Result<bool> {
    let data = crate::assets::MOD_JAR; std::fs::create_dir_all(mods)?; let dst = mods.join(srv::mod_nombre());
    let igual = std::fs::read(&dst).map_or(false, |b| b == data);
    for e in std::fs::read_dir(mods)?.flatten() { let n = e.file_name().to_string_lossy().to_string(); if es_mod(&n) && n != srv::mod_nombre() { std::fs::remove_file(e.path()).map_err(|_| anyhow::anyhow!("Minecraft está abierto y tiene en uso la versión anterior del mod. Ciérralo y vuelve a intentarlo"))?; } }
    if igual { return Ok(false); }
    std::fs::write(&dst, data).map_err(|_| anyhow::anyhow!("No se pudo copiar el mod. Cierra Minecraft y vuelve a intentarlo"))?; Ok(true)
}
/// El .jar en una carpeta aparte, para subirlo al panel de un servidor de otro sitio.
pub fn jar_a_mano() -> anyhow::Result<PathBuf> { let d = crate::store::data_dir().join("Mod para tu servidor"); pone_mod(&d)?; Ok(d.join(srv::mod_nombre())) }
pub fn instala_en(ruta: &str) -> anyhow::Result<bool> { let Some(x) = busca().into_iter().find(|x| x.2.to_string_lossy() == ruta) else { anyhow::bail!("No encuentro esa instalación") }; pone_mod(&x.2.join("mods")) }

#[cfg(test)]
mod pruebas {
    use super::*;
    fn tmp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("lt-mundo-{n}-{}", now_ms())); std::fs::create_dir_all(&d).unwrap(); d }
    fn gz(t: &[u8]) -> Vec<u8> { use std::io::Write; let mut e = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast()); e.write_all(t).unwrap(); e.finish().unwrap() }
    #[test]
    fn semilla_de_los_dos_formatos() {
        let d = tmp("sem"); let mut t = b"\x0a\x00\x00\x04\x00\x04seed".to_vec(); t.extend((-77i64).to_be_bytes());
        std::fs::write(d.join("level.dat"), gz(&t)).unwrap(); assert_eq!(semilla_de(&d), Some(-77));
        let mut u = b"\x04\x00\x04seed".to_vec(); u.extend(2024i64.to_be_bytes()); std::fs::create_dir_all(d.join("data/minecraft")).unwrap(); std::fs::write(d.join("data/minecraft/world_gen_settings.dat"), gz(&u)).unwrap();
        assert_eq!(semilla_de(&d), Some(2024)); std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn une_los_mundos_de_paper() {
        let d = tmp("une"); let e = |p: &str, t: &str| { let f = d.join(p); std::fs::create_dir_all(f.parent().unwrap()).unwrap(); std::fs::write(f, t).unwrap(); };
        e("world/level.dat", "x"); e("world_nether/DIM-1/region/r.0.0.mca", "nether"); e("world_the_end/DIM1/region/r.0.0.mca", "fin"); e("world/dimensions/minecraft/overworld/data/minecraft/world_gen_settings.dat", "semilla"); e("world/dimensions/minecraft/overworld/data/minecraft/game_rules.dat", "reglas");
        une(&d, "world").unwrap(); let l = |p: &str| std::fs::read_to_string(d.join(p)).unwrap_or_default();
        assert_eq!(l("world/DIM-1/region/r.0.0.mca"), "nether"); assert_eq!(l("world/DIM1/region/r.0.0.mca"), "fin"); assert!(!d.join("world_nether").exists());
        assert_eq!(l("world/data/minecraft/world_gen_settings.dat"), "semilla"); assert_eq!(l("world/data/minecraft/game_rules.dat"), "reglas"); std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn copia_fuera_de_su_carpeta_no() { crate::store::de_prueba(); for x in ["..", "../../x", "123", "1766412345678/../..", ""] { assert!(id_ok(x).is_err(), "{x}"); } }
}
