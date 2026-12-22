//! Acciones del sistema en Windows: voz (TTS) y teclas.
//! El texto del chat NUNCA se pega en el comando: viaja en variables de entorno.
use crate::util::*;
use once_cell::sync::Lazy;
use std::sync::atomic::{AtomicUsize, Ordering};

const TTS_SCRIPT: &str = r#"
Add-Type -AssemblyName System.Speech
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
if ($env:LT_VOICE) { try { $s.SelectVoice($env:LT_VOICE) } catch {} }
$s.Rate = [int]$env:LT_RATE
$s.Volume = [int]$env:LT_VOL
$t = [System.Security.SecurityElement]::Escape($env:LT_TEXT)
$lang = $s.Voice.Culture.Name
$s.SpeakSsml("<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='$lang'><prosody pitch='$($env:LT_PITCH)'>$t</prosody></speak>")"#;

const PITCHES: [&str; 5] = ["x-low", "low", "medium", "high", "x-high"];
static TTS_LOCK: Lazy<tokio::sync::Mutex<()>> = Lazy::new(|| tokio::sync::Mutex::new(()));
static TTS_PENDING: AtomicUsize = AtomicUsize::new(0);
pub fn tts_queue_length() -> usize { TTS_PENDING.load(Ordering::SeqCst) }

pub struct Voice { pub voice: String, pub rate: f64, pub volume: f64, pub pitch: String }

/// Lee un texto (en cola para que no se pisen las voces). Vuelve enseguida.
pub fn speak(text: &str, o: Voice) {
    let re = regex::Regex::new(r"https?://\S+").unwrap();
    let clean = cut(&re.replace_all(text, ""), 300);
    if clean.trim().is_empty() { return; }
    TTS_PENDING.fetch_add(1, Ordering::SeqCst);
    tokio::spawn(async move {
        let _g = TTS_LOCK.lock().await;
        let pitch = if PITCHES.contains(&o.pitch.as_str()) { o.pitch } else { "medium".into() };
        // Voces nuevas (neuronales, TikTok, efectos de personaje): se genera el audio y se reproduce aquí.
        if o.voice.contains(':') || o.voice.contains('#') {
            match crate::tts::render(&clean, &o.voice, o.rate, &pitch, o.volume).await {
                Ok(w) => { let _ = crate::tts::play(w).await; }
                Err(e) => crate::state::log(format!("🔊 Voz: {e}")),
            }
        } else {
            let _ = powershell().args(["-NoProfile", "-NonInteractive", "-Command", TTS_SCRIPT])
                .env("LT_TEXT", &clean).env("LT_VOICE", &o.voice)
                .env("LT_RATE", fmt_num(clampf(if o.rate.is_nan() { 0.0 } else { o.rate }, -10.0, 10.0).trunc()))
                .env("LT_VOL", fmt_num(clampf(if o.volume.is_nan() { 100.0 } else { o.volume }, 0.0, 100.0).trunc()))
                .env("LT_PITCH", pitch).kill_on_drop(true).output().await;
        }
        TTS_PENDING.fetch_sub(1, Ordering::SeqCst);
    });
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
pub fn hold(hold_ms: &serde_json::Value) -> u64 { clampf(nd(hold_ms, 80.0), 10.0, 10000.0) as u64 }
pub async fn press_keys(combo: &str, hold_ms: &serde_json::Value) -> anyhow::Result<()> {
    let codes = parse_keys(combo)?;
    press_codes(codes, hold(hold_ms)).await
}
