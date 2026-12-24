# Crea en dist/ los archivos de una versión: instalador firmado, portable, mod, latest.json y SHA256SUMS.txt.
# Uso: powershell -File tools/publicar.ps1 -Notas "Qué trae la versión"
#
# La clave que firma las actualizaciones no está en el proyecto. Se busca en la carpeta -Claves:
#   livetok-updater.key (tauri signer generate) y password.dpapi (su contraseña, cifrada para tu usuario de Windows).
param([string]$Notas = '', [string]$Claves = (Join-Path $env:USERPROFILE '.livetok-keys'))
$ErrorActionPreference = 'Stop'
$raiz = Resolve-Path (Join-Path $PSScriptRoot '..')
$rust = Join-Path $raiz 'rust'
$ver = (Get-Content (Join-Path $rust 'tauri.conf.json') -Raw -Encoding UTF8 | ConvertFrom-Json).version
$mod = (Get-Content (Join-Path $raiz 'minecraft-mod\resources\fabric.mod.json') -Raw -Encoding UTF8 | ConvertFrom-Json).version
$jar = Join-Path $raiz "minecraft-mod\dist\livetok-mc-$mod.jar"
if (-not (Test-Path $jar)) { throw 'Falta el mod: node minecraft-mod/construir.mjs' }
$destino = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $rust 'target' }

# Que el programa no lleve dentro la ruta de tu carpeta personal.
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$cargo=cargo" + [char]0x1f + "--remap-path-prefix=$raiz=livetok"

$clave = Get-Content (Join-Path $Claves 'password.dpapi') | ConvertTo-SecureString
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content (Join-Path $Claves 'livetok-updater.key') -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringBSTR([Runtime.InteropServices.Marshal]::SecureStringToBSTR($clave))
try {
  Push-Location $rust
  $ErrorActionPreference = 'Continue' # tauri escribe avisos normales por stderr
  & .\node_modules\.bin\tauri.cmd build --config ..\tools\firma.json
  $salida = $LASTEXITCODE
  $ErrorActionPreference = 'Stop'
  if ($salida -ne 0) { throw "La compilación falló ($salida)" }
} finally {
  Pop-Location
  Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
}

$dist = Join-Path $raiz 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null
$nsis = Join-Path $destino "release\bundle\nsis\LiveTok_${ver}_x64-setup.exe"
Copy-Item $nsis (Join-Path $dist "LiveTok-$ver-Instalador.exe") -Force
Copy-Item (Join-Path $destino 'release\livetok.exe') (Join-Path $dist "LiveTok-$ver-Portable.exe") -Force
Copy-Item $jar $dist -Force
$latest = [ordered]@{
  version = $ver
  notes = $Notas
  pub_date = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  platforms = [ordered]@{
    'windows-x86_64' = [ordered]@{
      signature = (Get-Content "$nsis.sig" -Raw).Trim()
      url = "https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/download/v$ver/LiveTok-$ver-Instalador.exe"
    }
  }
}
# Sin BOM: el actualizador lee el JSON tal cual.
$utf8 = [Text.UTF8Encoding]::new($false)
[IO.File]::WriteAllText((Join-Path $dist 'latest.json'), ($latest | ConvertTo-Json -Depth 5), $utf8)
$sumas = "LiveTok-$ver-Instalador.exe", "LiveTok-$ver-Portable.exe", "livetok-mc-$mod.jar" | ForEach-Object { (Get-FileHash (Join-Path $dist $_) -Algorithm SHA256).Hash.ToLower() + '  ' + $_ }
[IO.File]::WriteAllText((Join-Path $dist 'SHA256SUMS.txt'), ($sumas -join "`n") + "`n", $utf8)
$sumas
