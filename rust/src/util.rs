//! Utilidades con la misma semántica que JavaScript (Number(), String(), verdad/falsedad…),
//! para que reglas, plantillas y JSON se comporten igual que en el panel.
use serde_json::{Map, Value};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_ms() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0) }


/// Number(v) de JS.
/// «2026-12-22T10:05:03Z» (o con espacio y sin Z, como lo manda Kick) → milisegundos UTC.
pub fn iso_ms(s: &str) -> Option<i64> {
    let n: Vec<i64> = s.get(0..19)?.split(|c: char| !c.is_ascii_digit()).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [y, m, d, h, mi, se] = n[..] else { return None };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return None; }
    // Días desde 1970 (algoritmo del calendario civil).
    let y2 = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y2.div_euclid(400), y2.rem_euclid(400));
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let days = era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468;
    Some((days * 86400 + h * 3600 + mi * 60 + se) * 1000)
}
#[cfg(test)]
mod fecha_tests { #[test] fn iso() { assert_eq!(super::iso_ms("2024-02-29T12:00:00Z"), Some(1709208000000)); assert_eq!(super::iso_ms("1970-01-01 00:00:01"), Some(1000)); assert_eq!(super::iso_ms("ayer"), None); } }

pub fn num(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => if *b { 1.0 } else { 0.0 },
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() { 0.0 } else if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                i64::from_str_radix(h, 16).map(|x| x as f64).unwrap_or(f64::NAN)
            } else { t.parse::<f64>().unwrap_or(f64::NAN) }
        }
        Value::Array(a) => if a.is_empty() { 0.0 } else if a.len() == 1 { num(&a[0]) } else { f64::NAN },
        Value::Object(_) => f64::NAN,
    }
}
/// Number(v) || 0
pub fn n0(v: &Value) -> f64 { let x = num(v); if x.is_nan() { 0.0 } else { x } }
/// Number(v) || d
pub fn nd(v: &Value, d: f64) -> f64 { let x = num(v); if x.is_nan() || x == 0.0 { d } else { x } }
/// Número de JSON con la forma de JS (5 y no 5.0).
pub fn jn(x: f64) -> Value {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 9.0e15 { Value::from(x as i64) } else if x.is_finite() { Value::from(x) } else { Value::Null }
}
/// Verdad/falsedad de JS. (Los objetos y arrays son verdaderos.)
pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => { let x = n.as_f64().unwrap_or(0.0); x != 0.0 && !x.is_nan() }
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
/// String(v) de JS (undefined/null → "" cuando se usa como texto por defecto; ver sd).
pub fn js(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => fmt_num(n.as_f64().unwrap_or(0.0)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { js(x) }).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}
/// String(v ?? d)
pub fn sd(v: &Value, d: &str) -> String { if v.is_null() { d.to_string() } else { js(v) } }
/// Texto si es cadena no vacía; si no, d. (v || d)
pub fn so(v: &Value, d: &str) -> String { if truthy(v) { js(v) } else { d.to_string() } }
pub fn fmt_num(x: f64) -> String {
    if x.is_nan() { return "NaN".into(); }
    if x.is_infinite() { return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() }; }
    if x.fract() == 0.0 && x.abs() < 1e21 { format!("{}", x as i64) } else { let s = format!("{}", x); s }
}
pub fn clampf(x: f64, lo: f64, hi: f64) -> f64 { x.max(lo).min(hi) }

pub fn obj() -> Value { Value::Object(Map::new()) }
pub fn arr<'a>(v: &'a Value) -> &'a [Value] { v.as_array().map(|a| a.as_slice()).unwrap_or(&[]) }

/// Asegura que v[k] sea un objeto y lo devuelve (como `a[k] ||= {}`).
pub fn ensure_obj<'a>(v: &'a mut Value, k: &str) -> &'a mut Value {
    if !v.is_object() { *v = obj(); }
    let m = v.as_object_mut().unwrap();
    let e = m.entry(k.to_string()).or_insert_with(obj);
    if !e.is_object() { *e = obj(); }
    e
}
pub fn ensure_arr<'a>(v: &'a mut Value, k: &str) -> &'a mut Vec<Value> {
    if !v.is_object() { *v = obj(); }
    let m = v.as_object_mut().unwrap();
    let e = m.entry(k.to_string()).or_insert_with(|| Value::Array(vec![]));
    if !e.is_array() { *e = Value::Array(vec![]); }
    e.as_array_mut().unwrap()
}
/// Copia superficial con campos añadidos ({ ...a, ...b }).
pub fn spread(a: &Value, b: Value) -> Value {
    let mut out = a.as_object().cloned().unwrap_or_default();
    if let Value::Object(m) = b { for (k, v) in m { out.insert(k, v); } }
    Value::Object(out)
}

pub fn rand_hex(bytes: usize) -> String { use rand::RngCore; let mut b = vec![0u8; bytes]; rand::thread_rng().fill_bytes(&mut b); b.iter().map(|x| format!("{:02x}", x)).collect() }
pub fn rand_b64url(bytes: usize) -> String {
    use base64::Engine; use rand::RngCore;
    let mut b = vec![0u8; bytes]; rand::thread_rng().fill_bytes(&mut b);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}
pub fn uuid() -> String {
    use rand::RngCore; let mut b = [0u8; 16]; rand::thread_rng().fill_bytes(&mut b);
    b[6] = (b[6] & 0x0f) | 0x40; b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{:02x}", x)).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}
/// Base 36 como Date.now().toString(36).
pub fn to36(mut n: i64) -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 { return "0".into(); }
    let mut s = vec![]; while n > 0 { s.push(D[(n % 36) as usize]); n /= 36; }
    s.reverse(); String::from_utf8(s).unwrap()
}
/// Fecha y hora de este PC: [año, mes, día, hora, minuto].
pub fn local() -> [i64; 5] {
    #[cfg(windows)] unsafe {
        let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = std::mem::zeroed();
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
        return [t.wYear as i64, t.wMonth as i64, t.wDay as i64, t.wHour as i64, t.wMinute as i64];
    }
    #[cfg(not(windows))] { let s = now_ms() / 1000; let f = fecha_de(s.div_euclid(86400)); [f.0, f.1, f.2, s.rem_euclid(86400) / 3600, s.rem_euclid(3600) / 60] }
}
/// Días desde 1970 de una fecha, y al revés.
fn dias_de(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y }; let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1 - 719468
}
fn fecha_de(dias: i64) -> (i64, i64, i64) {
    let z = dias + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}
/// Semana del año (de lunes a domingo): «2026-W52».
fn semana_de(y: i64, m: i64, d: i64) -> String {
    let n = dias_de(y, m, d); let jueves = n - (n + 3).rem_euclid(7) + 3;
    let ano = fecha_de(jueves).0; format!("{ano}-W{:02}", (jueves - dias_de(ano, 1, 1)) / 7 + 1)
}
/// Día de una marca de tiempo; vacío si no hay.
pub fn fecha_ms(t: f64) -> String { if t <= 0.0 { return String::new(); } let (y, m, d) = fecha_de(t as i64 / 86_400_000); format!("{y}-{m:02}-{d:02}") }
pub fn hoy() -> String { let t = local(); format!("{}-{:02}-{:02}", t[0], t[1], t[2]) }
pub fn mes() -> String { let t = local(); format!("{}-{:02}", t[0], t[1]) }
pub fn semana() -> String { let t = local(); semana_de(t[0], t[1], t[2]) }
#[cfg(test)]
mod calendario {
    use super::*;
    #[test] fn semanas() {
        for (f, s) in [((2026, 12, 24), "2026-W52"), ((2026, 12, 21), "2026-W52"), ((2026, 12, 20), "2026-W51"), ((2027, 1, 1), "2026-W53"), ((2027, 1, 4), "2027-W01"), ((2024, 12, 30), "2025-W01"), ((2021, 1, 3), "2020-W53")] { assert_eq!(semana_de(f.0, f.1, f.2), s, "{f:?}"); }
        for d in [-1, 0, 11016, 19782, 20811] { let f = fecha_de(d); assert_eq!(dias_de(f.0, f.1, f.2), d); }
        assert_eq!(hoy().len(), 10); assert!(hoy().starts_with(&mes()));
    }
}

pub fn rand_f() -> f64 { rand::random::<f64>() }
pub fn rand_idx(n: usize) -> usize { if n == 0 { 0 } else { (rand_f() * n as f64) as usize % n } }

pub fn sha256_b64(s: &str) -> String {
    use base64::Engine; use sha2::{Digest, Sha256};
    base64::engine::general_purpose::STANDARD.encode(Sha256::digest(s.as_bytes()))
}

/// Comparación en tiempo constante.
pub fn same(a: &str, b: &str) -> bool {
    let (x, y) = (a.as_bytes(), b.as_bytes());
    if x.len() != y.len() { return false; }
    x.iter().zip(y).fold(0u8, |acc, (p, q)| acc | (p ^ q)) == 0
}

/// Recorta a n caracteres (no bytes), como String.slice(0, n).
pub fn cut(s: &str, n: usize) -> String { s.chars().take(n).collect() }

/// Ordenación de textos parecida a localeCompare('es'): sin distinguir mayúsculas ni tildes.
pub fn locale_key(s: &str) -> String {
    s.chars().map(|c| match c {
        'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a', 'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i', 'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u', 'ñ' | 'Ñ' => 'n', c => c.to_ascii_lowercase(),
    }).collect()
}

pub fn http() -> &'static reqwest::Client {
    static C: once_cell::sync::Lazy<reqwest::Client> = once_cell::sync::Lazy::new(|| {
        reqwest::Client::builder().gzip(true).connect_timeout(std::time::Duration::from_secs(10)).build().expect("http")
    });
    &C
}

/// Ejecuta PowerShell sin ventana (Windows).
pub fn powershell() -> tokio::process::Command {
    let mut c = tokio::process::Command::new("powershell.exe");
    #[cfg(windows)] { c.creation_flags(0x0800_0000); }
    c
}
pub fn powershell_sync() -> std::process::Command {
    let mut c = std::process::Command::new("powershell.exe");
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    c
}
