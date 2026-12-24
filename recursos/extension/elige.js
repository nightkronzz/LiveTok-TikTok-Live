// LiveTok · Música de YouTube. Creado por Nightkronz · TikTok @nightkronzz
// Elige el video entre los resultados de YouTube.
const palabras = (s) => String(s || '').normalize('NFD').replace(/[\u0300-\u036f'’`]/g, '').toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
const NO = ['karaoke', 'instrumental', 'cover', 'en vivo', 'live', 'remix', 'nightcore', 'sped up', 'speed up', 'slowed', '8d', 'reaccion', 'reaction', 'tutorial', 'tiny desk', 'concierto', 'en directo', 'acustico', 'mashup'];

/** Los videos de la página de resultados (los datos con los que YouTube la dibuja). */
function candidatos(datos) {
  const v = [], junta = (x) => (x?.runs || []).map((r) => r.text).join('') || x?.simpleText || '';
  const ve = (x) => {
    if (!x || typeof x !== 'object' || v.length >= 20) return;
    const r = x.videoRenderer;
    if (r?.videoId) {
      const d = junta(r.lengthText).split(':').map(Number).reduce((a, n) => a * 60 + n, 0);
      v.push({ id: r.videoId, title: junta(r.title), channel: junta(r.ownerText), secs: d || 0, vistas: Number(junta(r.viewCountText).replace(/\D/g, '')) || 0, oficial: (r.ownerBadges || []).some((b) => /VERIFIED_ARTIST/.test(b.metadataBadgeRenderer?.style || '')) });
      return;
    }
    for (const k in x) ve(x[k]);
  };
  ve(datos); return v;
}
/** Los tres que mejor encajan con lo pedido, del mejor al peor. */
function elige(lista, que) {
  const max = que.max || 480, pedido = ` ${palabras(`${que.q} ${que.title}`).join(' ')} `;
  const parte = (a, b) => { const p = palabras(a); return p.length ? p.filter((x) => b.includes(x)).length / p.length : 0; };
  const nota = (c, i) => {
    const t = palabras(c.title), todo = [...t, ...palabras(c.channel)], junto = ` ${t.join(' ')} `;
    let n = (c.oficial ? 0.5 : 0) + Math.log10(c.vistas + 1) * 0.08 - i * (que.title ? 0.05 : 0.3);
    if (que.title) { n += 3 * parte(que.title.replace(/\s*[([].*?[)\]]/g, '') || que.title, t) + 2 * parte(que.artist, todo); if (que.secs) { const d = Math.abs(c.secs - que.secs); n += d <= 5 ? 0.4 : d <= 20 ? 0.3 : d <= 75 ? 0.1 : -0.5; } }
    for (const w of NO) if (junto.includes(` ${w} `) && !pedido.includes(` ${w} `)) { n -= 1.2; break; }
    return n;
  };
  const vale = lista.filter((c) => c.secs >= 45 && c.secs <= max);
  return vale.map((c, i) => [nota(c, i), c.id]).sort((a, b) => b[0] - a[0]).slice(0, 3).map((x) => x[1]);
}
