//! Acciones del sistema en Windows: voz (TTS) y teclas.
//! El texto del chat NUNCA se pega en un comando: viaja codificado por la entrada del lector.
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::sync::Notify;

/// Lector de las voces de Windows: se queda abierto y va diciendo lo que se le pide, una petición por línea.
/// Abrir un PowerShell por frase tardaba cerca de un segundo, y la cola se llenaba en cuanto el chat se animaba.
const LECTOR: &str = r#"
Add-Type -AssemblyName System.Speech
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
$def = $s.Voice.Name
while ($null -ne ($l = [Console]::In.ReadLine())) {
  if (-not $l) { continue }
  try {
    $m = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($l)) | ConvertFrom-Json
    $v = if ($m.voice) { [string]$m.voice } else { $def }
    if ($s.Voice.Name -ne $v) { try { $s.SelectVoice($v) } catch { $s.SelectVoice($def) } }
    $s.Rate = [int]$m.rate
    $s.Volume = [int]$m.volume
    if ($m.out) { $s.SetOutputToWaveFile([string]$m.out) } else { $s.SetOutputToDefaultAudioDevice() }
    $t = [Security.SecurityElement]::Escape([string]$m.text)
    try { $s.SpeakSsml("<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='$($s.Voice.Culture.Name)'><prosody pitch='$($m.pitch)'>$t</prosody></speak>") } catch { $s.Speak([string]$m.text) }
    if ($m.out) { $s.SetOutputToNull() }
    [Console]::Out.WriteLine('OK')
  } catch { [Console]::Out.WriteLine('NO ' + ($_.Exception.Message -replace '\s+', ' ')) }
}"#;

struct Lector { _hijo: Child, entra: ChildStdin, sale: Lines<BufReader<ChildStdout>> }
impl Lector {
    fn abre() -> anyhow::Result<Lector> {
        use std::process::Stdio;
        let mut h = powershell().args(["-NoProfile", "-NonInteractive", "-Command", LECTOR]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true).spawn()?;
        let (Some(entra), Some(sale)) = (h.stdin.take(), h.stdout.take()) else { anyhow::bail!("no se pudo abrir la voz de Windows") };
        Ok(Lector { _hijo: h, entra, sale: BufReader::new(sale).lines() })
    }
    /// Err = el lector se cerró. Ok(Some(…)) = la voz no pudo con ese texto.
    async fn pide(&mut self, m: &str) -> anyhow::Result<Option<String>> {
        self.entra.write_all(m.as_bytes()).await?; self.entra.flush().await?;
        loop {
            let Some(l) = self.sale.next_line().await? else { anyhow::bail!("se cerró") };
            if l == "OK" { return Ok(None); }
            if let Some(e) = l.strip_prefix("NO ") { return Ok(Some(e.to_string())); }
        }
    }
}
type Sitio = Lazy<tokio::sync::Mutex<Option<Lector>>>;
// Uno prepara los audios; el otro habla directamente si eso falla.
static HABLA: Sitio = Lazy::new(|| tokio::sync::Mutex::new(None));
static GRABA: Sitio = Lazy::new(|| tokio::sync::Mutex::new(None));

const PITCHES: [&str; 5] = ["x-low", "low", "medium", "high", "x-high"];
/// Dice un texto con una voz de Windows (o lo guarda en out) y espera a que termine.
pub async fn windows_voice(text: &str, voice: &str, rate: f64, pitch: &str, volume: f64, out: Option<&Path>) -> anyhow::Result<()> {
    use base64::Engine;
    let ent = |x: f64, d: f64, lo: f64, hi: f64| clampf(if x.is_nan() { d } else { x }, lo, hi).trunc() as i64;
    let m = json!({ "text": text, "voice": voice, "rate": ent(rate, 0.0, -10.0, 10.0), "volume": ent(volume, 100.0, 0.0, 100.0), "pitch": if PITCHES.contains(&pitch) { pitch } else { "medium" }, "out": out.map(|p| p.to_string_lossy()) });
    let linea = base64::engine::general_purpose::STANDARD.encode(m.to_string()) + "\n";
    let mut g = if out.is_some() { &GRABA } else { &HABLA }.lock().await;
    for otra in [false, true] {
        if g.is_none() { *g = Some(Lector::abre()?); }
        let Some(l) = g.as_mut() else { break };
        match tokio::time::timeout(Duration::from_secs(90), l.pide(&linea)).await {
            Ok(Ok(None)) => return Ok(()),
            Ok(Ok(Some(e))) => anyhow::bail!("{e}"),
            Ok(Err(e)) => { *g = None; if otra { anyhow::bail!("la voz de Windows {e}"); } }
            Err(_) => { *g = None; anyhow::bail!("la voz de Windows no respondió"); }
        }
    }
    Ok(())
}

#[derive(Default)]
pub struct Voice {
    pub voice: String, pub rate: f64, pub volume: f64, pub pitch: String,
    /// Pasa delante de lo que está esperando (gracias por un regalo).
    pub antes: bool,
    /// Se acelera un poco si se acumulan mensajes, para llegar a leerlos todos.
    pub fluida: bool,
    /// De quién es el mensaje (para no leerlo si se le silencia mientras espera).
    pub de: String,
}
type Audio = tokio::task::JoinHandle<anyhow::Result<Vec<u8>>>;
struct Frase { text: String, o: Voice, audio: Option<Audio> }
impl Frase {
    /// Empieza a preparar el audio si aún no se había hecho. La velocidad depende de lo que haya esperando.
    fn prepara(&mut self) {
        static A_LA_VEZ: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);
        if self.audio.is_some() { return; }
        let rate = if self.o.rate.is_nan() { 0.0 } else { self.o.rate } + if self.o.fluida { prisa(tts_queue_length()) } else { 0.0 };
        let (t, v, p, vol) = (self.text.clone(), self.o.voice.clone(), self.o.pitch.clone(), self.o.volume);
        self.audio = Some(tokio::spawn(async move { let _g = A_LA_VEZ.acquire().await; crate::tts::render(&t, &v, rate, &p, vol).await }));
    }
}
static COLA: Lazy<Mutex<VecDeque<Frase>>> = Lazy::new(|| Mutex::new(VecDeque::new()));
static AVISO: Notify = Notify::const_new();
static ABIERTA: AtomicBool = AtomicBool::new(false);
static TTS_PENDING: AtomicUsize = AtomicUsize::new(0);
/// Lo que falta por leer, contando lo que suena ahora.
pub fn tts_queue_length() -> usize { TTS_PENDING.load(Ordering::SeqCst) }
/// Quita de la cola lo que quedaba por leer de una persona.
pub fn calla(id: &str) {
    let mut c = COLA.lock(); let n = c.len();
    c.retain(|f| f.o.de.is_empty() || f.o.de != id);
    TTS_PENDING.fetch_sub(n - c.len(), Ordering::SeqCst);
}
/// Pausa: se olvida todo lo que esperaba y se corta lo que suena.
pub fn calla_todo() {
    { let mut c = COLA.lock(); let n = c.len(); c.clear(); TTS_PENDING.fetch_sub(n, Ordering::SeqCst); }
    CORTA.fetch_add(1, Ordering::SeqCst);
    #[cfg(windows)] std::thread::spawn(|| unsafe { windows_sys::Win32::Media::Audio::PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0); });
}
/// Sube con cada pausa: una frase que ya se estaba preparando no llega a sonar.
static CORTA: AtomicUsize = AtomicUsize::new(0);
/// ¿Hay algo con preferencia esperando?
pub fn tts_first_waiting() -> bool { COLA.lock().iter().any(|f| f.o.antes) }
/// Cuánto más rápido se habla según lo que haya esperando.
fn prisa(n: usize) -> f64 { match n { 0..=3 => 0.0, 4..=6 => 1.0, 7..=10 => 2.0, 11..=17 => 3.0, _ => 4.0 } }

/// Lee un texto (en cola para que no se pisen las voces). Vuelve enseguida.
pub fn speak(text: &str, o: Voice) {
    static ENLACE: Lazy<regex::Regex> = Lazy::new(|| regex::Regex::new(r"https?://\S+").unwrap());
    let clean = cut(&crate::habla::llano(&ENLACE.replace_all(text, "")), 300);
    if !clean.chars().any(char::is_alphanumeric) { return; }
    TTS_PENDING.fetch_add(1, Ordering::SeqCst);
    let mut f = Frase { text: clean, o, audio: None };
    // Las voces que llegan por internet se piden ya.
    if f.o.voice.contains(':') { f.prepara(); }
    {
        let mut c = COLA.lock();
        let i = if f.o.antes { c.iter().take_while(|f| f.o.antes).count() } else { c.len() };
        c.insert(i, f);
    }
    if !ABIERTA.swap(true, Ordering::SeqCst) { tokio::spawn(lee_cola()); }
    AVISO.notify_one();
}
async fn lee_cola() {
    loop {
        let f = COLA.lock().pop_front();
        let Some(mut f) = f else {
            // Diez minutos sin hablar: se cierran los lectores para no gastar memoria.
            if tokio::time::timeout(Duration::from_secs(600), AVISO.notified()).await.is_err() { *HABLA.lock().await = None; *GRABA.lock().await = None; AVISO.notified().await; }
            continue;
        };
        f.prepara();
        // Mientras suena esta se prepara la siguiente: así no hay huecos entre frases.
        if let Some(sig) = COLA.lock().front_mut() { sig.prepara(); }
        if let Err(e) = dice(f).await { avisa(&format!("🔊 Voz: {e}")); }
        TTS_PENDING.fetch_sub(1, Ordering::SeqCst);
    }
}
async fn dice(f: Frase) -> anyhow::Result<()> {
    let corta = CORTA.load(Ordering::SeqCst);
    if let Some(a) = f.audio {
        let a = a.await;
        if CORTA.load(Ordering::SeqCst) != corta { return Ok(()); }
        match a {
            Ok(Ok(w)) => return crate::tts::play(w).await,
            // Si esa voz falla, la frase no se pierde: la dice la voz de Windows.
            Ok(Err(e)) => avisa(&format!("🔊 Voz: {e}. Mientras tanto lee la voz de Windows.")),
            Err(_) => {}
        }
    }
    let voz = f.o.voice.split('#').next().filter(|v| !v.contains(':')).unwrap_or("");
    windows_voice(&f.text, voz, f.o.rate, &f.o.pitch, f.o.volume, None).await
}
/// Como mucho un aviso por minuto: con el chat lleno, el registro no se inunda.
fn avisa(t: &str) {
    static ULT: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
    let n = now_ms(); if n - ULT.load(Ordering::SeqCst) < 60_000 { return; }
    ULT.store(n, Ordering::SeqCst); crate::state::log(t.to_string());
}

pub async fn list_voices() -> Vec<String> {
    match powershell().args(["-NoProfile", "-NonInteractive", "-Command",
        "Add-Type -AssemblyName System.Speech; (New-Object System.Speech.Synthesis.SpeechSynthesizer).GetInstalledVoices() | ForEach-Object { $_.VoiceInfo.Name }"]).output().await {
        Ok(o) => String::from_utf8_lossy(&o.stdout).lines().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
        Err(_) => vec![],
    }
}

/// Códigos de tecla virtuales de Windows.
fn vk(k: &str) -> Option<u8> {
    Some(match k {
        "backspace" => 0x08, "tab" => 0x09, "enter" => 0x0d, "shift" => 0x10, "ctrl" => 0x11, "alt" => 0x12, "esc" => 0x1b, "space" => 0x20,
        "pageup" => 0x21, "pagedown" => 0x22, "end" => 0x23, "home" => 0x24, "left" => 0x25, "up" => 0x26, "right" => 0x27, "down" => 0x28, "delete" => 0x2e,
        _ => {
            let b = k.as_bytes();
            if b.len() == 1 && b[0].is_ascii_lowercase() { 0x41 + (b[0] - b'a') }
            else if b.len() == 1 && b[0].is_ascii_digit() { 0x30 + (b[0] - b'0') }
            else if let Some(n) = k.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()).filter(|n| (1..=12).contains(n)) { 0x6f + n }
            else { return None }
        }
    })
}

pub fn parse_keys(combo: &str) -> anyhow::Result<Vec<u8>> {
    let mut codes = vec![];
    for k in combo.to_lowercase().split('+').map(|k| k.trim()).filter(|k| !k.is_empty()) {
        codes.push(vk(k).ok_or_else(|| anyhow::anyhow!("Tecla no soportada: {k}"))?);
    }
    if codes.is_empty() { anyhow::bail!("Combinación de teclas vacía"); }
    Ok(codes)
}

/// Pulsa la combinación con scan codes (funciona también en juegos con DirectInput).
pub async fn press_codes(codes: Vec<u8>, hold_ms: u64) -> anyhow::Result<()> {
    tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{keybd_event, MapVirtualKeyW};
            for c in &codes { keybd_event(*c, MapVirtualKeyW(*c as u32, 0) as u8, 0x0008, 0); }
            std::thread::sleep(std::time::Duration::from_millis(hold_ms));
            for c in codes.iter().rev() { keybd_event(*c, MapVirtualKeyW(*c as u32, 0) as u8, 0x000A, 0); }
        }
    }).await?;
    Ok(())
}
pub fn hold(hold_ms: &Value) -> u64 { clampf(nd(hold_ms, 80.0), 10.0, 10000.0) as u64 }
pub async fn press_keys(combo: &str, hold_ms: &Value) -> anyhow::Result<()> {
    let codes = parse_keys(combo)?;
    press_codes(codes, hold(hold_ms)).await
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Sin sonido (volumen 0): cargo test --features prueba -- --ignored system --nocapture
    #[tokio::test(flavor = "multi_thread")]
    #[ignore]
    async fn la_cola_se_lee_entera() {
        let t = std::time::Instant::now();
        for i in 0..12 { speak(&format!("Usuario {i} dice: hola"), Voice { volume: 0.0, fluida: true, ..Default::default() }); }
        speak("gracias", Voice { volume: 0.0, antes: true, ..Default::default() });
        assert_eq!(tts_queue_length(), 13);
        while tts_queue_length() > 0 { tokio::time::sleep(Duration::from_millis(50)).await; assert!(t.elapsed().as_secs() < 60); }
        println!("13 frases en {:.1} s", t.elapsed().as_secs_f64());
        // Caracteres que antes dejaban la frase muda, y una voz que no existe.
        for x in ["<b>Ana & Luis</b> \"dice\": 5 > 3", "ñandú ¿qué? 日本語 مرحبا", "a\u{1}b\u{ffff}c"] {
            let out = std::env::temp_dir().join("livetok-prueba-voz.wav");
            windows_voice(&crate::habla::llano(x), "No existe", 0.0, "medium", 100.0, Some(&out)).await.unwrap();
            let n = std::fs::metadata(&out).unwrap().len(); println!("{n} bytes · {x:?}"); assert!(n > 5000); let _ = std::fs::remove_file(&out);
        }
        // Una voz que falla no se lleva la frase: la lee la de Windows.
        let t = std::time::Instant::now(); speak("prueba", Voice { voice: "nada:x#eco".into(), volume: 0.0, ..Default::default() });
        while tts_queue_length() > 0 { tokio::time::sleep(Duration::from_millis(50)).await; } println!("voz con efecto: {:.1} s", t.elapsed().as_secs_f64());
    }
}
