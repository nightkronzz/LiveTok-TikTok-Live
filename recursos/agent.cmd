<# :
@echo off
title LiveTok - Agente del PC del juego
powershell -NoProfile -ExecutionPolicy Bypass -Command "$f='%~f0'; iex ([IO.File]::ReadAllText($f, [Text.Encoding]::UTF8))"
pause
exit /b
#>
# =====================================================================
#  LiveTok - Agente para el PC del juego
#  Ejecuta en ESTE PC las teclas y la voz que manda LiveTok desde el otro PC de la red.
#  Solo hace dos cosas: pulsar teclas (codigos validados) y leer texto con las voces de Windows.
#  Cierra esta ventana para desconectarlo.
# =====================================================================
$Url = '__LIVETOK_URL__'
$ErrorActionPreference = 'Stop'
$Host.UI.RawUI.WindowTitle = 'LiveTok - Agente'
Add-Type -AssemblyName System.Speech
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class LTAgent {
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint code, uint type);
  public static void Down(byte vk){ keybd_event(vk, (byte)MapVirtualKey(vk,0), 0x0008, UIntPtr.Zero); }
  public static void Up(byte vk){ keybd_event(vk, (byte)MapVirtualKey(vk,0), 0x000A, UIntPtr.Zero); }
}
'@
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$voices = @($synth.GetInstalledVoices() | ForEach-Object { $_.VoiceInfo.Name })
$pitches = @('x-low', 'low', 'medium', 'high', 'x-high')
$name = ($env:COMPUTERNAME -replace '[^\w.-]', '')
$Url = $Url + '&name=' + [Uri]::EscapeDataString($name)

function Write-Line($color, $text) { Write-Host ('[' + (Get-Date).ToString('HH:mm:ss') + '] ') -NoNewline -ForegroundColor DarkGray; Write-Host $text -ForegroundColor $color }

function Invoke-Keys($m) {
  $codes = @($m.codes | ForEach-Object { [int]$_ } | Where-Object { $_ -ge 1 -and $_ -le 254 } | Select-Object -First 4)
  if (-not $codes.Count) { return }
  $hold = [Math]::Max(10, [Math]::Min(10000, [int]$m.hold))
  foreach ($c in $codes) { [LTAgent]::Down([byte]$c) }
  Start-Sleep -Milliseconds $hold
  [array]::Reverse($codes)
  foreach ($c in $codes) { [LTAgent]::Up([byte]$c) }
  Write-Line Magenta ('Teclas ' + ($codes -join '+') + ' (' + $hold + ' ms)')
}

function Invoke-Speak($m) {
  try { if ($m.voice -and ($voices -contains [string]$m.voice)) { $synth.SelectVoice([string]$m.voice) } } catch {}
  $synth.Rate = [Math]::Max(-10, [Math]::Min(10, [int]$m.rate))
  $synth.Volume = [Math]::Max(0, [Math]::Min(100, [int]$m.volume))
  $p = if ($pitches -contains [string]$m.pitch) { [string]$m.pitch } else { 'medium' }
  $t = [Security.SecurityElement]::Escape(([string]$m.text).Substring(0, [Math]::Min(300, ([string]$m.text).Length)))
  $lang = $synth.Voice.Culture.Name
  [void]$synth.SpeakSsmlAsync("<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='$lang'><prosody pitch='$p'>$t</prosody></speak>")
  Write-Line Cyan ('Voz: ' + [string]$m.text)
}

function Send-Json($ws, $obj) {
  $bytes = [Text.Encoding]::UTF8.GetBytes(($obj | ConvertTo-Json -Compress -Depth 4))
  [void]$ws.SendAsync([ArraySegment[byte]]::new($bytes), 'Text', $true, [Threading.CancellationToken]::None).Wait()
}

$safeUrl = $Url -replace 'key=[^&]+', 'key=***'
Write-Host ''
Write-Host '  LiveTok - Agente del PC del juego' -ForegroundColor Magenta
Write-Host ('  Conectando a ' + $safeUrl) -ForegroundColor DarkGray
Write-Host '  Deja esta ventana abierta mientras haces el live. Las teclas van a la ventana que este activa.' -ForegroundColor DarkGray
Write-Host ''
$buf = New-Object byte[] 65536
while ($true) {
  $ws = New-Object System.Net.WebSockets.ClientWebSocket
  try {
    $ws.ConnectAsync([Uri]$Url, [Threading.CancellationToken]::None).Wait()
    Write-Line Green 'Conectado a LiveTok'
    Send-Json $ws @{ kind = 'agentHello'; name = $name; voices = $voices }
    while ($ws.State -eq 'Open') {
      $ms = New-Object IO.MemoryStream
      do {
        $r = $ws.ReceiveAsync([ArraySegment[byte]]::new($buf), [Threading.CancellationToken]::None).Result
        $ms.Write($buf, 0, $r.Count)
      } while (-not $r.EndOfMessage)
      if ($r.MessageType -eq 'Close') { break }
      try {
        $m = [Text.Encoding]::UTF8.GetString($ms.ToArray()) | ConvertFrom-Json
        if ($m.kind -eq 'agent') {
          if ($m.op -eq 'keys') { Invoke-Keys $m }
          elseif ($m.op -eq 'speak') { Invoke-Speak $m }
          elseif ($m.op -eq 'calla') { $synth.SpeakAsyncCancelAll() }
        }
      } catch { Write-Line Yellow ('Mensaje ignorado: ' + $_.Exception.Message) }
    }
    Write-Line Yellow 'LiveTok cerro la conexion'
  } catch {
    $msg = $_.Exception.Message; if ($_.Exception.InnerException) { $msg = $_.Exception.InnerException.Message }
    Write-Line Red ('Sin conexion con LiveTok: ' + $msg + ' (reintento en 5 s)')
  } finally { $ws.Dispose() }
  Start-Sleep -Seconds 5
}
