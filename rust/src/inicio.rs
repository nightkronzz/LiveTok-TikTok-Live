//! Abrir LiveTok al iniciar sesión en Windows, escondido junto al reloj. Así está listo antes que TikTok LIVE Studio u OBS.
//! Solo si se activa en el panel. El desinstalador borra esta entrada.
use crate::util::*;
use serde_json::{json, Value};

/// Con este argumento se abre sin mostrar la ventana.
const ARG: &str = "--inicio";
// La copia de prueba no toca el inicio de Windows de verdad.
const CLAVE: &str = if cfg!(feature = "prueba") { r"HKCU:\Software\LiveTok-prueba" } else { r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" };

fn orden() -> anyhow::Result<String> { Ok(format!("\"{}\" {ARG}", std::env::current_exe()?.display())) }
async fn ps(script: &str, valor: &str) -> anyhow::Result<String> {
    let o = powershell().args(["-NoProfile", "-NonInteractive", "-Command", script]).env("LT_CLAVE", CLAVE).env("LT_VALOR", valor).kill_on_drop(true).output().await?;
    if !o.status.success() { anyhow::bail!("Windows no dejó cambiar el inicio automático"); }
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
}
async fn guardado() -> anyhow::Result<String> { ps("[Console]::OutputEncoding = [Text.Encoding]::UTF8; $p = Get-ItemProperty -LiteralPath $env:LT_CLAVE -ErrorAction SilentlyContinue; if ($p) { $p.LiveTok }; exit 0", "").await }
async fn escribe() -> anyhow::Result<()> {
    ps("$ErrorActionPreference = 'Stop'; if (-not (Test-Path -LiteralPath $env:LT_CLAVE)) { New-Item -Path $env:LT_CLAVE | Out-Null }; Set-ItemProperty -LiteralPath $env:LT_CLAVE -Name LiveTok -Value $env:LT_VALOR", &orden()?).await.map(|_| ())
}

pub async fn estado() -> anyhow::Result<Value> { Ok(json!({ "activo": !guardado().await?.is_empty() })) }
pub async fn pon(activo: bool) -> anyhow::Result<Value> {
    if activo { escribe().await?; } else { ps("Remove-ItemProperty -LiteralPath $env:LT_CLAVE -Name LiveTok -ErrorAction SilentlyContinue; exit 0", "").await?; }
    let v = estado().await?;
    if truthy(&v["activo"]) != activo { anyhow::bail!("Windows no dejó cambiar el inicio automático"); }
    Ok(v)
}
/// Si está activado y el programa cambió de carpeta (la portable), apunta al nuevo sitio.
pub async fn repasa() {
    if let (Ok(g), Ok(o)) = (guardado().await, orden()) { if !g.is_empty() && g != o { let _ = escribe().await; } }
}

fn marca() -> std::path::PathBuf { crate::store::data_dir().join("actualizado") }
/// Antes de instalar una versión nueva: al volver a abrirse, la ventana tiene que verse.
pub fn tras_actualizar() { let _ = std::fs::write(marca(), ""); }
/// ¿Se abrió sola con Windows? Entonces no se enseña la ventana.
pub fn escondido() -> bool {
    let actualizado = std::fs::remove_file(marca()).is_ok();
    !actualizado && std::env::args().any(|a| a == ARG)
}
