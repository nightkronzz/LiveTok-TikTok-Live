// Puente local para probar sin cuenta ni internet. Imita rbx_room / rbx_push / rbx_pull de supabase/roblox.sql.
// Uso: node roblox/puente-prueba.mjs [puerto]   · código fijo: PRUEBA22
// LiveTok:  LIVETOK_RELAY=http://127.0.0.1:PUERTO     Studio: construir.mjs --prueba http://localhost:PUERTO
import http from 'node:http';
const PORT = Number(process.argv[2]) || 8799, CODE = 'PRUEBA22';
let id = 0, events = [], seenAt = 0, seen = null;
const online = () => Date.now() - seenAt < 20000;
// Imita también supabase/lives.sql, con gente inventada.
const pres = new Map();
const minAtras = n => Date.now() - n * 60000;
const EJEMPLO = [
  { nombre: 'ana_gamer', juego: 'Roblox: torre', redes: [{ p: 'tiktok', u: 'ana_gamer', v: 412, t: minAtras(96) }, { p: 'kick', u: 'anagamer', v: 58, t: minAtras(92) }] },
  { nombre: 'luisplay', juego: 'Minecraft', redes: [{ p: 'twitch', u: 'luisplay', v: 133, t: minAtras(41) }] },
  { nombre: 'sofi.live', juego: '', redes: [{ p: 'tiktok', u: 'sofi.live', v: 27, t: minAtras(8) }] },
];
const USO = [...Array(14)].map((_, i) => ({ nombre: ['ana_gamer', 'luisplay', 'sofi.live', 'mateo', 'vale', 'dani', 'carlos'][i % 7] + (i > 6 ? i : ''), version: i % 4 ? '1.9.0' : '1.8.0', preset: ['Roblox: Torre', 'Minecraft: Caos', 'Subathon', 'Mi perfil'][i % 4], juego: ['Roblox: torre', 'Minecraft', '', ''][i % 4], redes: i % 3 ? [] : ['tiktok'], hace: i < 5 ? 20 + i : i * 3700 }));
const fns = {
  lt_latido: b => { pres.set(b.p_id, b); console.log('latido', JSON.stringify(b)); return { ok: true }; },
  lt_olvidar: b => { pres.delete(b.p_id); console.log('olvidar'); return { ok: true }; },
  lt_vivos: () => [...[...pres.values()].filter(x => x.p_vivo).map(x => x.p_vivo), ...EJEMPLO],
  lt_panel: () => { const l = [...[...pres.values()].filter(x => x.p_uso).map(x => ({ ...x.p_uso, hace: 5 })), ...USO]; return { ok: true, ahora: l.filter(x => x.hace < 180).length, hoy: l.length, semana: l.length, mes: l.length + 9, nuevos: 6, lista: l }; },
  rbx_room: () => ({ code: CODE, seen, online: online() }),
  rbx_push: b => { if (!Array.isArray(b.p_events) || !b.p_events.length || b.p_events.length > 50) throw new Error('Eventos no válidos'); for (const ev of b.p_events) { events.push({ id: ++id, at: Date.now(), ev }); console.log('push', JSON.stringify(ev)); } events = events.filter(e => Date.now() - e.at < 60000); return { online: online(), seen }; },
  rbx_pull: b => {
    if (String(b.p_code).toUpperCase() !== CODE) return { ok: false };
    if (Date.now() - seenAt > 5000) { seenAt = Date.now(); if (b.p_state) seen = b.p_state; }
    if (b.p_after == null) return { ok: true, cur: events.at(-1)?.id || 0, ev: [] };
    const x = events.filter(e => e.id > b.p_after && Date.now() - e.at < 60000).slice(0, 50);
    if (x.length) console.log('pull', x.length);
    return { ok: true, cur: x.at(-1)?.id ?? b.p_after, ev: x.map(e => e.ev) };
  },
};
http.createServer((q, r) => {
  let t = ''; q.on('data', d => { t += d; if (t.length > 1e5) q.destroy(); });
  q.on('end', () => {
    const send = (s, j) => { r.writeHead(s, { 'content-type': 'application/json' }); r.end(JSON.stringify(j)); };
    const f = fns[q.url.replace('/rest/v1/rpc/', '')];
    if (q.method !== 'POST' || !f) return send(404, { message: 'no existe' });
    try { send(200, f(JSON.parse(t || '{}'))); } catch (e) { send(400, { message: e.message }); }
  });
}).listen(PORT, '127.0.0.1', () => console.log(`puente de prueba en http://127.0.0.1:${PORT} · código ${CODE}`));
