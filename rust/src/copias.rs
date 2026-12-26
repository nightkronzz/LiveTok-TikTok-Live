//! Copias de los ajustes (perfiles, reglas, overlays, puntos…): una al día, otra antes de cada cambio grande
//! y las que pida el usuario. Si config.json se estropea, LiveTok se recupera solo con la última que esté bien.
use crate::state::{broadcast, log, ST};
use crate::store;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAX_SOLAS: usize = 10;
const MAX_MANUALES: usize = 10;
const DIA: i64 = 20 * 3_600_000;
const MOTIVOS: [&str; 4] = ["dia", "version", "antes", "manual"];

/// Cuándo se hizo la copia con la que se recuperó LiveTok al abrir (si hizo falta).
static RESCATE: Lazy<Mutex<Option<i64>>> = Lazy::new(|| Mutex::new(None));

fn carpeta() -> PathBuf { store::data_dir().join("copias-ajustes") }

/// Escribe sin dejar nunca el archivo a medias, ni siquiera si se va la luz.
pub fn escribe(f: &Path, b: &[u8]) -> std::io::Result<()> {
    let tmp = f.with_extension("json.tmp");
    { let mut a = std::fs::File::create(&tmp)?; a.write_all(b)?; a.sync_all()?; }
    std::fs::rename(&tmp, f)
}

/// El nombre lleva lo que se enseña en la lista: cuándo, por qué, cuántos perfiles y cuántas reglas.
fn nombre(t: i64, motivo: &str, cfg: &Value) -> String {
    let p = arr(&cfg["profiles"]);
    format!("{t}_{motivo}_{}_{}.json", p.len(), p.iter().map(|x| arr(&x["rules"]).len()).sum::<usize>())
}
fn ficha(f: &str) -> Option<(i64, String, usize, usize)> {
    let p: Vec<&str> = f.strip_suffix(".json")?.split('_').collect();
    if p.len() != 4 || !MOTIVOS.contains(&p[1]) { return None; }
    Some((p[0].parse().ok()?, p[1].into(), p[2].parse().ok()?, p[3].parse().ok()?))
}
/// Las que hay, de la más nueva a la más vieja.
fn todas(dir: &Path) -> Vec<(String, i64, String, usize, usize, u64)> {
    let mut l: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned(); let (t, m, p, r) = ficha(&n)?;
        Some((n, t, m, p, r, e.metadata().map(|x| x.len()).unwrap_or(0)))
    }).collect();
    l.sort_by(|a, b| b.1.cmp(&a.1));
    l
}
/// Las viejas sobran, pero las que pidió el usuario no las empujan las automáticas.
fn poda(dir: &Path) {
    let (mut solas, mut manuales) = (0, 0);
    for c in todas(dir) {
        let (n, max) = if c.2 == "manual" { (&mut manuales, MAX_MANUALES) } else { (&mut solas, MAX_SOLAS) };
        *n += 1; if *n > max { let _ = std::fs::remove_file(dir.join(&c.0)); }
    }
}
fn guarda_en(dir: &Path, motivo: &str, cfg: &Value) -> anyhow::Result<String> {
    std::fs::create_dir_all(dir)?;
    let ultima = todas(dir).first().map_or(0, |c| c.1);
    let n = nombre(now_ms().max(ultima + 1), motivo, cfg);
    escribe(&dir.join(&n), &serde_json::to_vec(cfg)?)?;
    poda(dir);
    Ok(n)
}
fn lee(dir: &Path, id: &str) -> Option<Value> {
    ficha(id)?;
    serde_json::from_slice::<Value>(&std::fs::read(dir.join(id)).ok()?).ok().filter(|v| v["profiles"].is_array())
}

/// Antes de algo que cambia muchas cosas a la vez. Si falla, no se estorba: solo se apunta.
pub fn antes(cfg: &Value) { if let Err(e) = guarda_en(&carpeta(), "antes", cfg) { log(format!("✖ Copia de los ajustes: {e}")); } }

/// Al abrir, con los ajustes tal como estaban en el disco: una al día y otra al estrenar versión.
pub fn al_abrir(cfg: &Value) {
    if !cfg["profiles"].is_array() { return; }
    let d = carpeta(); let marca = d.join("version.txt"); let v = env!("CARGO_PKG_VERSION");
    let estrena = std::fs::read_to_string(&marca).map_or(true, |x| x.trim() != v);
    let ultima = todas(&d).first().map_or(0, |c| c.1);
    if !estrena && now_ms() - ultima < DIA { return; }
    if guarda_en(&d, if estrena && ultima > 0 { "version" } else { "dia" }, cfg).is_ok() { let _ = std::fs::write(marca, v); }
}
/// config.json no se puede leer: se aparta (por si hiciera falta) y se usa la última copia buena.
pub fn rescata() -> Option<Value> { rescata_en(&carpeta(), &store::data_dir().join("config.json")) }
fn rescata_en(dir: &Path, roto: &Path) -> Option<Value> {
    let _ = std::fs::rename(roto, roto.with_file_name("config-estropeado.json"));
    let (c, v) = todas(dir).into_iter().find_map(|c| lee(dir, &c.0).map(|v| (c, v)))?;
    *RESCATE.lock() = Some(c.1);
    println!("Los ajustes estaban estropeados: se usa la copia {}", c.0);
    Some(v)
}

pub fn vista() -> Value {
    json!({ "rescate": *RESCATE.lock(), "lista": todas(&carpeta()).into_iter().map(|(id, t, m, p, r, b)| json!({ "id": id, "t": t, "motivo": m, "perfiles": p, "reglas": r, "kb": b.div_ceil(1024) })).collect::<Vec<_>>() })
}
/// { op: "crea" | "recupera" | "borra" | "visto", id }
pub fn op(v: &Value) -> anyhow::Result<Value> {
    let d = carpeta(); let id = js(&v["id"]);
    let falta = || anyhow::anyhow!("Esa copia ya no está o no se puede leer");
    match js(&v["op"]).as_str() {
        "crea" => { let c = ST.lock().cfg.clone(); guarda_en(&d, "manual", &c)?; }
        "borra" => { ficha(&id).ok_or_else(falta)?; std::fs::remove_file(d.join(&id)).map_err(|_| falta())?; }
        "visto" => *RESCATE.lock() = None,
        "recupera" => {
            let mut c = store::prepara(lee(&d, &id).ok_or_else(falta)?);
            {
                let mut st = ST.lock();
                antes(&st.cfg);
                // La red es de este momento: cambiarla dejaría fuera a los overlays y al móvil.
                c["settings"]["lan"] = st.cfg["settings"]["lan"].clone();
                st.cfg = c;
                store::save_now(&st);
                st.push_goals(); st.push_timer(); st.push_stats();
            }
            crate::hotkeys_changed();
            log("Ajustes recuperados de una copia");
            broadcast(json!({ "kind": "reload" }));
        }
        _ => anyhow::bail!("Acción desconocida"),
    }
    Ok(vista())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn sitio(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("lt-copias-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    fn cfg(n: usize) -> Value { json!({ "profiles": [{ "id": "p", "rules": vec![json!({}); n] }] }) }
    #[test]
    fn guarda_poda_y_no_pierde_las_manuales() {
        let d = sitio("poda");
        let mia = guarda_en(&d, "manual", &cfg(7)).unwrap();
        for i in 0..MAX_SOLAS + 4 { guarda_en(&d, "dia", &cfg(i)).unwrap(); }
        let l = todas(&d);
        assert_eq!(l.len(), MAX_SOLAS + 1); assert!(l.iter().any(|c| c.0 == mia));
        assert_eq!(l[0].4, MAX_SOLAS + 3, "la primera es la más nueva"); assert_eq!((l[0].3, l[0].2.as_str()), (1, "dia"));
        assert_eq!(arr(&lee(&d, &mia).unwrap()["profiles"][0]["rules"]).len(), 7);
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn si_se_estropea_usa_la_ultima_que_este_bien() {
        let d = sitio("rescate"); let roto = d.join("config.json"); std::fs::write(&roto, b"{\"profiles\": [").unwrap();
        guarda_en(&d, "dia", &cfg(3)).unwrap();
        let mala = guarda_en(&d, "dia", &cfg(9)).unwrap(); std::fs::write(d.join(mala), b"\0\0\0").unwrap();
        let v = rescata_en(&d, &roto).unwrap();
        assert_eq!(arr(&v["profiles"][0]["rules"]).len(), 3);
        assert!(!roto.exists() && d.join("config-estropeado.json").exists(), "el archivo roto se aparta, no se borra");
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn el_nombre_no_deja_salir_de_la_carpeta() {
        for no in ["../config.json", "1_dia_1_1.json/../x", "1_otro_1_1.json", "x_dia_1_1.json", "1_dia_1.json", ""] { assert!(ficha(no).is_none(), "{no}"); }
        assert!(ficha("1766700000000_manual_2_41.json").is_some());
    }
}
