//! Voces de LiveTok (1.7): voces de Windows, voces de TikTok (las de TikTok LIVE Studio, vía un servicio
//! público gratuito que se activa a mano) y efectos de personaje aplicados al audio.
//! Formato de la voz: "Microsoft Helena Desktop" (Windows) · "tiktok:en_us_ghostface",
//! con efecto opcional detrás de '#': "Microsoft Helena Desktop#robot", "tiktok:es_mx_002#eco".
use crate::state::ST;
use crate::util::*;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

// ---------------------------------------------------------------- catálogo
pub const EFFECTS: [(&str, &str); 11] = [("", "Sin efecto"), ("robot", "🤖 Robot"), ("ardilla", "🐿 Ardilla"), ("gigante", "🧌 Gigante"), ("demonio", "😈 Demonio"),
    ("alien", "👽 Alien"), ("fantasma", "👻 Fantasma"), ("eco", "🏔 Eco"), ("cueva", "🕳 Cueva"), ("radio", "📻 Radio"), ("megafono", "📣 Megáfono")];

/// Voces de TikTok (id, nombre, grupo). Las de personaje hablan en inglés pero leen cualquier texto.
pub const TIKTOK: &[(&str, &str, &str)] = &[
    ("es_mx_002", "Álex (México)", "Español"), ("es_002", "Hombre (España)", "Español"), ("es_male_m3", "Julio", "Español"), ("es_female_f6", "Alejandra", "Español"),
    ("es_female_fp1", "Mariana", "Español"), ("es_mx_female_supermom", "Súper mamá", "Español"),
    ("en_us_ghostface", "Ghostface (terror)", "Personajes"), ("en_us_chewbacca", "Wookiee", "Personajes"), ("en_us_c3po", "Droide de protocolo", "Personajes"),
    ("en_us_stitch", "Alien azul", "Personajes"), ("en_us_stormtrooper", "Soldado imperial", "Personajes"), ("en_us_rocket", "Mapache espacial", "Personajes"),
    ("en_female_madam_leota", "Médium fantasma", "Personajes"), ("en_male_ghosthost", "Anfitrión fantasma", "Personajes"), ("en_male_pirate", "Pirata", "Personajes"),
    ("en_male_grinch", "Gruñón verde", "Personajes"), ("en_male_wizard", "Mago", "Personajes"), ("en_male_deadpool", "Antihéroe", "Personajes"),
    ("en_male_santa_narration", "Papá Noel", "Personajes"), ("en_female_grandma", "Abuelita", "Personajes"), ("en_male_ukbutler", "Mayordomo", "Personajes"),
    ("en_male_trevor", "Marty", "Personajes"), ("en_female_betty", "Betty", "Personajes"), ("en_male_cupid", "Cupido", "Personajes"),
    ("en_male_narration", "Narrador de cuentos", "Inglés"), ("en_male_funny", "Chistoso", "Inglés"), ("en_female_emotional", "Tranquila", "Inglés"),
    ("en_us_001", "Mujer (EE. UU.)", "Inglés"), ("en_us_006", "Hombre (EE. UU.)", "Inglés"), ("en_us_010", "Hombre 2 (EE. UU.)", "Inglés"), ("en_uk_001", "Hombre (Reino Unido)", "Inglés"),
    ("en_au_001", "Mujer (Australia)", "Inglés"), ("en_female_samc", "Empática", "Inglés"), ("en_male_cody", "Serio", "Inglés"),
    ("en_female_f08_salut_damour", "Cantante (canta el texto)", "Cantar"), ("en_male_m03_lobby", "Cantante tenor", "Cantar"), ("en_female_ht_f08_glorious", "Cantante glorioso", "Cantar"),
    ("en_male_sing_funny_it_goes_up", "Sube y sube (cantado)", "Cantar"),
    ("br_003", "Português (Brasil)", "Otros idiomas"), ("fr_001", "Français", "Otros idiomas"), ("de_001", "Deutsch", "Otros idiomas"), ("jp_001", "日本語", "Otros idiomas"), ("kr_002", "한국어", "Otros idiomas"),
];

// ---------------------------------------------------------------- voces de TikTok
async fn tiktok_synth(text: &str, voice: &str) -> anyhow::Result<Vec<u8>> {
    let text = cut(text, 290);
    let enabled = truthy(&ST.lock().cfg["features"]["tts"]["tiktokVoices"]);
    use base64::Engine as _;
    // Servicio público gratuito de voces de TikTok. Solo si lo activas (el texto se envía a ese servicio).
    if !enabled { anyhow::bail!("Activa «Usar voces de TikTok» en Voz del chat para usar esta voz"); }
    // Si el servicio está caído no se espera por él en cada frase: se vuelve a probar al minuto.
    if now_ms() < CAIDO.load(Ordering::SeqCst) { anyhow::bail!("el servicio de voces de TikTok no responde"); }
    let r = pide_tiktok(&text, voice).await;
    if r.is_err() { CAIDO.store(now_ms() + 60_000, Ordering::SeqCst); }
    let j = r?;
    if !truthy(&j["success"]) { anyhow::bail!("el servicio de voces de TikTok respondió: {}", so(&j["error"], "error")); }
    Ok(base64::engine::general_purpose::STANDARD.decode(js(&j["data"]))?)
}
static CAIDO: AtomicI64 = AtomicI64::new(0);
async fn pide_tiktok(text: &str, voice: &str) -> anyhow::Result<Value> {
    let r = http().post("https://tiktok-tts.weilnet.workers.dev/api/generation").header("User-Agent", concat!("LiveTok/", env!("CARGO_PKG_VERSION"))).json(&json!({ "text": text, "voice": voice })).timeout(Duration::from_secs(10)).send().await.map_err(|_| anyhow::anyhow!("el servicio de voces de TikTok no responde"))?;
    if r.status().is_server_error() || r.status().as_u16() == 429 { anyhow::bail!("el servicio de voces de TikTok no responde ({})", r.status().as_u16()); }
    Ok(r.json().await.unwrap_or(Value::Null))
}

// ---------------------------------------------------------------- voces de Windows → WAV
async fn sapi_synth(text: &str, voice: &str, rate: f64, pitch: &str) -> anyhow::Result<Vec<u8>> {
    let out = std::env::temp_dir().join(format!("livetok-tts-{}.wav", rand_idx(1_000_000_000)));
    let r = crate::system::windows_voice(text, voice, rate, pitch, 100.0, Some(&out)).await;
    if r.is_err() { let _ = std::fs::remove_file(&out); }
    r?;
    let b = std::fs::read(&out).map_err(|_| anyhow::anyhow!("Windows no generó la voz"))?;
    let _ = std::fs::remove_file(&out);
    Ok(b)
}

// ---------------------------------------------------------------- audio
/// WAV (PCM 16 bits) o MP3 → muestras mono f32 + frecuencia.
fn decode(b: &[u8]) -> anyhow::Result<(Vec<f32>, u32)> {
    if b.len() > 44 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE" {
        let (mut ch, mut rate, mut bits, mut i) = (1u16, 22050u32, 16u16, 12usize);
        while i + 8 <= b.len() {
            let id = &b[i..i + 4]; let len = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
            if id == b"fmt " && i + 24 <= b.len() { ch = u16::from_le_bytes([b[i + 10], b[i + 11]]); rate = u32::from_le_bytes([b[i + 12], b[i + 13], b[i + 14], b[i + 15]]); bits = u16::from_le_bytes([b[i + 22], b[i + 23]]); }
            if id == b"data" {
                let d = &b[i + 8..(i + 8 + len).min(b.len())];
                if bits != 16 { anyhow::bail!("formato de audio no soportado"); }
                let ch = ch.max(1) as usize;
                let s: Vec<f32> = d.chunks_exact(2 * ch).map(|f| { let mut acc = 0.0; for c in 0..ch { acc += i16::from_le_bytes([f[2 * c], f[2 * c + 1]]) as f32 / 32768.0; } acc / ch as f32 }).collect();
                return Ok((s, rate));
            }
            i += 8 + len + (len & 1);
        }
        anyhow::bail!("WAV sin datos");
    }
    // MP3 (sin la etiqueta ID3 del principio, que el lector no salta solo)
    let b = if b.len() > 10 && &b[0..3] == b"ID3" {
        let size = ((b[6] as usize & 0x7f) << 21) | ((b[7] as usize & 0x7f) << 14) | ((b[8] as usize & 0x7f) << 7) | (b[9] as usize & 0x7f);
        let skip = 10 + size + if b[5] & 0x10 != 0 { 10 } else { 0 };
        &b[skip.min(b.len())..]
    } else { b };
    match mp3(b) {
        Ok(x) => Ok(x),
        // Audios muy cortos («hola»): el lector necesita varios cuadros; se añaden cuadros de silencio.
        Err(_) if b.len() > 4 && b[0] == 0xFF => {
            let (h2, v2) = (b[2], (b[1] >> 3) & 1 == 0);
            let rates: [u32; 3] = if v2 { [22050, 24000, 16000] } else { [44100, 48000, 32000] };
            let kbps: [u32; 15] = if v2 { [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160] } else { [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320] };
            let sr = rates[((h2 >> 2) & 3).min(2) as usize]; let br = kbps[(h2 >> 4).min(14) as usize];
            let size = if v2 { 72 * br * 1000 / sr } else { 144 * br * 1000 / sr } as usize;
            if size < 8 { anyhow::bail!("no se pudo leer el audio"); }
            let mut silent = vec![0u8; size]; silent[..4].copy_from_slice(&[b[0], b[1], b[2] & !2, b[3]]);
            let mut p = b.to_vec(); for _ in 0..12 { p.extend_from_slice(&silent); }
            mp3(&p)
        }
        Err(e) => Err(e),
    }
}
fn mp3(b: &[u8]) -> anyhow::Result<(Vec<f32>, u32)> {
    use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, formats::{FormatOptions, FormatReader}, io::MediaSourceStream};
    let mss = MediaSourceStream::new(Box::new(std::io::Cursor::new(b.to_vec())), Default::default());
    let mut fmt = symphonia::default::formats::MpaReader::try_new(mss, &FormatOptions::default())?;
    let track = fmt.default_track().ok_or_else(|| anyhow::anyhow!("audio vacío"))?.clone();
    let mut dec = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;
    let mut rate = track.codec_params.sample_rate.unwrap_or(24000);
    let mut out = vec![];
    while let Ok(pk) = fmt.next_packet() {
        let Ok(buf) = dec.decode(&pk) else { continue };
        let spec = *buf.spec(); rate = spec.rate;
        let ch = spec.channels.count().max(1);
        let mut sb = SampleBuffer::<f32>::new(buf.capacity() as u64, spec); sb.copy_interleaved_ref(buf);
        for f in sb.samples().chunks(ch) { out.push(f.iter().sum::<f32>() / ch as f32); }
    }
    if out.is_empty() { anyhow::bail!("no se pudo leer el audio"); }
    Ok((out, rate))
}
fn resample(x: &[f32], speed: f32) -> Vec<f32> {
    let n = (x.len() as f32 / speed) as usize;
    (0..n).map(|i| { let p = i as f32 * speed; let j = p as usize; let f = p - j as f32; let a = x.get(j).copied().unwrap_or(0.0); let b = x.get(j + 1).copied().unwrap_or(a); a + (b - a) * f }).collect()
}
fn echo(x: &mut Vec<f32>, rate: u32, delay: f32, fb: f32, taps: usize) {
    let d = (delay * rate as f32) as usize; if d == 0 { return; }
    x.extend(std::iter::repeat(0.0).take(d * taps));
    for i in d..x.len() { x[i] += x[i - d] * fb; }
}
fn ring(x: &mut [f32], rate: u32, hz: f32, mix: f32) { for (i, s) in x.iter_mut().enumerate() { let m = (std::f32::consts::TAU * hz * i as f32 / rate as f32).sin(); *s = *s * (1.0 - mix) + *s * m * mix; } }
fn band(x: &mut [f32], rate: u32, lo: f32, hi: f32, drive: f32) {
    let (a_hp, a_lp) = ((-std::f32::consts::TAU * lo / rate as f32).exp(), (-std::f32::consts::TAU * hi / rate as f32).exp());
    let (mut hp_y, mut hp_x, mut lp) = (0.0f32, 0.0f32, 0.0f32);
    for s in x.iter_mut() {
        let hy = a_hp * (hp_y + *s - hp_x); hp_x = *s; hp_y = hy;
        lp = (1.0 - a_lp) * hy + a_lp * lp;
        *s = (lp * drive).tanh() / drive.tanh();
    }
}
/// Efectos de personaje sobre el audio ya generado.
fn effect(x: Vec<f32>, rate: u32, fx: &str) -> Vec<f32> {
    let mut y = x;
    match fx {
        "robot" => ring(&mut y, rate, 48.0, 0.85),
        "ardilla" => y = resample(&y, 1.55),
        "gigante" => y = resample(&y, 0.7),
        "demonio" => { y = resample(&y, 0.74); let dry = y.clone(); ring(&mut y, rate, 22.0, 0.5); for (i, s) in y.iter_mut().enumerate() { *s = *s * 0.7 + dry[i] * 0.5; } echo(&mut y, rate, 0.06, 0.35, 2); }
        "alien" => { y = resample(&y, 1.18); ring(&mut y, rate, 140.0, 0.6); }
        "fantasma" => { y = resample(&y, 0.93); for (i, s) in y.iter_mut().enumerate() { *s *= 0.75 + 0.25 * (std::f32::consts::TAU * 5.0 * i as f32 / rate as f32).sin(); } echo(&mut y, rate, 0.18, 0.55, 5); }
        "eco" => echo(&mut y, rate, 0.24, 0.45, 4),
        "cueva" => { echo(&mut y, rate, 0.09, 0.5, 6); echo(&mut y, rate, 0.31, 0.3, 3); }
        "radio" => band(&mut y, rate, 350.0, 3200.0, 2.5),
        "megafono" => band(&mut y, rate, 600.0, 2600.0, 6.0),
        _ => {}
    }
    y
}
/// Quita el silencio de los extremos: las voces de Windows dejan más de medio segundo al final de cada frase.
fn recorta(x: Vec<f32>, rate: u32) -> Vec<f32> {
    let u = x.iter().fold(0.0f32, |m, s| m.max(s.abs())) * 0.012;
    let (Some(a), Some(b)) = (x.iter().position(|s| s.abs() > u), x.iter().rposition(|s| s.abs() > u)) else { return x };
    let ms = |n: usize| rate as usize * n / 1000;
    x[a.saturating_sub(ms(30))..(b + ms(160)).min(x.len())].to_vec()
}
fn wav16(x: &[f32], rate: u32, vol: f32) -> Vec<u8> {
    let peak = x.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    let g = vol / peak.max(1.0); // sin saturar
    let mut o = Vec::with_capacity(44 + x.len() * 2);
    let data = (x.len() * 2) as u32;
    o.extend_from_slice(b"RIFF"); o.extend_from_slice(&(36 + data).to_le_bytes()); o.extend_from_slice(b"WAVEfmt ");
    o.extend_from_slice(&16u32.to_le_bytes()); o.extend_from_slice(&1u16.to_le_bytes()); o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&rate.to_le_bytes()); o.extend_from_slice(&(rate * 2).to_le_bytes()); o.extend_from_slice(&2u16.to_le_bytes()); o.extend_from_slice(&16u16.to_le_bytes());
    o.extend_from_slice(b"data"); o.extend_from_slice(&data.to_le_bytes());
    for s in x { o.extend_from_slice(&((((s * g).clamp(-1.0, 1.0)) * 32767.0).round() as i16).to_le_bytes()); }
    o
}

/// Genera el audio final (WAV) de un texto con la voz indicada.
pub async fn render(text: &str, voice_full: &str, rate: f64, pitch: &str, volume: f64) -> anyhow::Result<Vec<u8>> {
    let (voice, fx) = voice_full.split_once('#').unwrap_or((voice_full, ""));
    let raw = if let Some(v) = voice.strip_prefix("tiktok:") { tiktok_synth(text, v).await? }
        else { sapi_synth(text, voice, rate, pitch).await? };
    let (s, r) = decode(&raw)?;
    let s = recorta(effect(s, r, fx), r);
    Ok(wav16(&s, r, (clampf(if volume.is_nan() { 100.0 } else { volume }, 0.0, 100.0) / 100.0) as f32))
}

/// Reproduce un WAV en este PC y espera a que termine.
pub async fn play(wav: Vec<u8>) -> anyhow::Result<()> {
    let path = std::env::temp_dir().join(format!("livetok-say-{}.wav", rand_idx(1_000_000_000)));
    std::fs::write(&path, wav)?;
    let p2 = path.clone();
    tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_FILENAME, SND_NODEFAULT, SND_SYNC};
            let w: Vec<u16> = p2.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
            PlaySoundW(w.as_ptr(), std::ptr::null_mut(), SND_FILENAME | SND_SYNC | SND_NODEFAULT);
        }
    }).await?;
    let _ = std::fs::remove_file(path);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore]
    async fn sapi() {
        let b = sapi_synth("Hola, prueba de voz de Windows", "", 0.0, "medium").await.unwrap();
        let (s, r) = decode(&b).unwrap(); println!("windows: {} muestras a {r} Hz", s.len()); assert!(s.len() > 1000);
        for (fx, _) in EFFECTS { let w = wav16(&effect(s.clone(), r, fx), r, 1.0); assert!(w.len() > 44, "{fx}"); }
        println!("efectos OK");
    }
    #[test]
    #[ignore]
    fn mp3file() {
        let p = std::env::var("LT_MP3").unwrap();
        let b = std::fs::read(p).unwrap();
        match decode(&b) { Ok((s, r)) => println!("OK {} muestras {r} Hz", s.len()), Err(e) => println!("ERR {e:?}") }
    }
    /// Prueba en línea (no suena nada): cargo test -- --ignored tts::tests::live
    #[tokio::test]
    #[ignore]
    async fn live() {
        let r = http().post("https://tiktok-tts.weilnet.workers.dev/api/generation").header("User-Agent", concat!("LiveTok/", env!("CARGO_PKG_VERSION"))).json(&json!({ "text": "hola", "voice": "en_us_ghostface" })).send().await.unwrap();
        let st = r.status(); let t = r.text().await.unwrap(); println!("status {st} body {}", cut(&t, 200));
        let j: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
        use base64::Engine as _;
        println!("respuesta: success={} error={} bytes={}", j["success"], j["error"], js(&j["data"]).len());
        let b = base64::engine::general_purpose::STANDARD.decode(js(&j["data"])).unwrap();
        let (s, r) = decode(&b).unwrap(); println!("tiktok: {} muestras a {r} Hz", s.len()); assert!(!s.is_empty());
        let w = wav16(&effect(s, r, "robot"), r, 1.0); std::fs::write(std::env::temp_dir().join("lt-tts-test.wav"), w).unwrap();
        // Qué voces de TikTok responden de verdad
        let mut bad = vec![];
        for (id, _, _) in TIKTOK { let j: Value = http().post("https://tiktok-tts.weilnet.workers.dev/api/generation").header("User-Agent", concat!("LiveTok/", env!("CARGO_PKG_VERSION"))).json(&json!({ "text": "hola", "voice": id })).send().await.unwrap().json().await.unwrap_or(Value::Null); if !truthy(&j["success"]) { bad.push(*id); } }
        println!("tiktok sin respuesta: {bad:?}");
    }
    #[test]
    fn audio() {
        let s: Vec<f32> = (0..24000).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
        for (fx, _) in EFFECTS { let y = effect(s.clone(), 24000, fx); assert!(!y.is_empty(), "{fx}"); assert!(y.iter().all(|v| v.is_finite()), "{fx}"); }
        let w = wav16(&s, 24000, 1.0); let (d, r) = decode(&w).unwrap();
        assert_eq!(r, 24000); assert_eq!(d.len(), s.len());
        assert_eq!(effect(s.clone(), 24000, "ardilla").len(), (24000.0 / 1.55) as usize);
        let mut m = vec![0.0; 24000]; m.extend(&s); m.extend(vec![0.0; 24000]);
        let n = recorta(m, 24000).len(); assert!(n >= 24000 && n < 30000, "{n}"); assert_eq!(recorta(vec![0.0; 10], 24000).len(), 10);
    }
}
