//! Lo que suena en Windows ahora mismo (cualquier reproductor), leído de los controles multimedia del sistema.
//! Un único PowerShell en segundo plano que solo escribe una línea JSON cuando cambia la canción.
use crate::state::log;
use crate::util::*;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, BufReader};

const SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($op, $type) { $t = $asTask.MakeGenericMethod($type).Invoke($null, @($op)); [void]$t.Wait(5000); $t.Result }
[void][Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType = WindowsRuntime]
[void][Windows.Storage.Streams.DataReader, Windows.Storage.Streams, ContentType = WindowsRuntime]
$mgr = Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
if (-not $mgr) { '{"error":"sin controles multimedia"}'; exit }
$last = ''
while ($true) {
  $out = @{ playing = $false }
  $s = $mgr.GetCurrentSession()
  if ($s) {
    $p = Await ($s.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
    $st = [string]$s.GetPlaybackInfo().PlaybackStatus
    if ($p -and $p.Title) {
      $out = @{ playing = ($st -eq 'Playing'); status = $st; title = [string]$p.Title; artist = [string]$p.Artist; album = [string]$p.AlbumTitle; app = [string]$s.SourceAppUserModelId }
    }
  }
  $key = ($out.title + '|' + $out.artist + '|' + $out.playing)
  if ($key -ne $last) {
    $last = $key
    if ($s -and $p -and $p.Thumbnail) {
      try {
        $stream = Await ($p.Thumbnail.OpenReadAsync()) ([Windows.Storage.Streams.IRandomAccessStreamWithContentType])
        $size = [uint32][Math]::Min($stream.Size, 600000)
        $reader = New-Object Windows.Storage.Streams.DataReader($stream)
        [void](Await ($reader.LoadAsync($size)) ([uint32]))
        $bytes = New-Object byte[] $size; $reader.ReadBytes($bytes)
        $out.image = 'data:' + $stream.ContentType + ';base64,' + [Convert]::ToBase64String($bytes)
      } catch {}
    }
    ($out | ConvertTo-Json -Compress)
  }
  Start-Sleep -Milliseconds 1500
}"#;

struct Inner { task: Option<tokio::task::JoinHandle<()>>, current: Value, stopped: bool }
static N: Lazy<Mutex<Inner>> = Lazy::new(|| Mutex::new(Inner { task: None, current: Value::Null, stopped: false }));

pub fn current() -> Value { N.lock().current.clone() }

/// on_change: se llama cada vez que cambia la canción.
pub fn start(on_change: fn()) {
    let mut n = N.lock();
    if n.task.is_some() { return; }
    n.stopped = false;
    n.task = Some(tokio::spawn(async move {
        loop {
            let child = powershell().args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT])
                .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).kill_on_drop(true).spawn();
            if let Ok(mut child) = child {
                if let Some(out) = child.stdout.take() {
                    let mut lines = BufReader::new(out).lines();
                    while let Ok(Some(line)) = lines.next_line().await {
                        let line = line.trim();
                        if !line.starts_with('{') { continue; }
                        let Ok(m) = serde_json::from_str::<Value>(line) else { continue };
                        if truthy(&m["error"]) { log(format!("🎵 Windows: {}", js(&m["error"]))); continue; }
                        let cur = if truthy(&m["title"]) { json!({
                            "name": m["title"], "artist": if truthy(&m["artist"]) { m["artist"].clone() } else { json!(so(&m["album"], "")) },
                            "image": so(&m["image"], ""), "app": app_name(&so(&m["app"], "")), "playing": truthy(&m["playing"])
                        }) } else { Value::Null };
                        N.lock().current = cur;
                        on_change();
                    }
                }
                let _ = child.wait().await;
            }
            if N.lock().stopped { break; }
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    }));
}
pub fn stop() { let mut n = N.lock(); n.stopped = true; if let Some(t) = n.task.take() { t.abort(); } }

/// Nombre amigable del reproductor a partir del identificador de Windows.
fn app_name(id: &str) -> String {
    let s = id.to_lowercase();
    let known = [("spotify", "Spotify"), ("chrome", "Chrome"), ("msedge", "Edge"), ("brave", "Brave"), ("firefox", "Firefox"), ("opera", "Opera"),
        ("applemusic", "Apple Music"), ("itunes", "Apple Music"), ("vlc", "VLC"), ("zune", "Reproductor de Windows"), ("media", "Reproductor de Windows"),
        ("deezer", "Deezer"), ("tidal", "Tidal"), ("youtube", "YouTube Music")];
    for (k, v) in known { if s.contains(k) { return v.into(); } }
    let last = id.rsplit(['\\', '!', '/']).next().unwrap_or("");
    let lower = last.to_lowercase();
    if lower.ends_with(".exe") { last[..last.len() - 4].to_string() } else { last.to_string() }
}
