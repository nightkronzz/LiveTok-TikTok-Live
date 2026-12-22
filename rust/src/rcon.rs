//! Envío de comandos a un servidor de Minecraft Java por RCON (protocolo de Source RCON).
use crate::util::*;
use once_cell::sync::Lazy;
use serde_json::Value;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

struct Conn { key: String, sock: TcpStream, id: i32 }
static CONN: Lazy<tokio::sync::Mutex<Option<Conn>>> = Lazy::new(|| tokio::sync::Mutex::new(None));

async fn write_packet(s: &mut TcpStream, id: i32, kind: i32, body: &str) -> anyhow::Result<()> {
    let b = body.as_bytes();
    let mut p = Vec::with_capacity(14 + b.len());
    p.extend_from_slice(&((b.len() + 10) as i32).to_le_bytes());
    p.extend_from_slice(&id.to_le_bytes()); p.extend_from_slice(&kind.to_le_bytes());
    p.extend_from_slice(b); p.extend_from_slice(&[0, 0]);
    s.write_all(&p).await?; Ok(())
}
async fn read_packet(s: &mut TcpStream) -> anyhow::Result<(i32, i32, String)> {
    let len = s.read_i32_le().await?;
    if !(10..=1 << 20).contains(&len) { anyhow::bail!("RCON: paquete no válido"); }
    let mut buf = vec![0u8; len as usize];
    s.read_exact(&mut buf).await?;
    let id = i32::from_le_bytes(buf[0..4].try_into()?); let kind = i32::from_le_bytes(buf[4..8].try_into()?);
    let body = String::from_utf8_lossy(&buf[8..buf.len() - 2]).to_string();
    Ok((id, kind, body))
}

async fn connect(host: &str, port: u16, password: &str) -> anyhow::Result<TcpStream> {
    let mut s = tokio::time::timeout(Duration::from_millis(4000), TcpStream::connect((host, port))).await
        .map_err(|_| anyhow::anyhow!("RCON: tiempo de espera agotado"))??;
    write_packet(&mut s, 1, 3, password).await?;
    loop {
        let (id, kind, _) = tokio::time::timeout(Duration::from_millis(4000), read_packet(&mut s)).await.map_err(|_| anyhow::anyhow!("RCON: tiempo de espera agotado"))??;
        if kind == 2 { if id == -1 { anyhow::bail!("Authentication failed"); } return Ok(s); }
    }
}

/// cfg = settings.rcon ({ host, port, password })
pub async fn run_command(cfg: &Value, command: &str) -> anyhow::Result<String> {
    if !truthy(&cfg["password"]) { anyhow::bail!("RCON sin configurar (pon la contraseña en Ajustes)"); }
    let (host, port, pass) = (js(&cfg["host"]), n0(&cfg["port"]) as u16, js(&cfg["password"]));
    let key = format!("{host}:{port}:{pass}");
    let cmd = command.strip_prefix('/').unwrap_or(command).to_string();
    let mut g = CONN.lock().await;
    for attempt in 0..2 {
        if g.as_ref().map_or(true, |c| c.key != key) { *g = Some(Conn { key: key.clone(), sock: connect(&host, port, &pass).await?, id: 10 }); }
        let c = g.as_mut().unwrap();
        c.id = c.id.wrapping_add(1).max(10);
        let id = c.id;
        let r: anyhow::Result<String> = async {
            write_packet(&mut c.sock, id, 2, &cmd).await?;
            loop {
                let (rid, _, body) = tokio::time::timeout(Duration::from_secs(10), read_packet(&mut c.sock)).await.map_err(|_| anyhow::anyhow!("RCON: el servidor no respondió"))??;
                if rid == id { return Ok(body); }
            }
        }.await;
        match r {
            Ok(b) => return Ok(b),
            Err(e) => { *g = None; if attempt == 1 { return Err(e); } } // conexión caída: se reintenta una vez
        }
    }
    unreachable!()
}
