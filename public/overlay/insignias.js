// Insignias junto al nombre (nivel de donador, club de fans, moderador, suscriptor…) y stickers dentro de los mensajes.
// Lo usan el overlay del chat, el chat flotante y «En directo». Todo lo que escribe la gente se pinta como texto, nunca como HTML.
window.INS = (() => {
  const css = `
.ins{display:inline-flex;align-items:center;justify-content:center;gap:.25em;height:1.55em;padding:0 .5em;margin:0;border-radius:.5em;box-sizing:border-box;font-size:.74em;font-weight:800;font-style:normal;line-height:1;letter-spacing:0;color:#fff;background:var(--c,#6d5b8f);box-shadow:inset 0 0 0 1px rgba(255,255,255,.18);text-shadow:none;text-transform:none;vertical-align:.12em;white-space:nowrap;flex:none;font-variant-numeric:tabular-nums}
.ins svg,.ins img{width:1.15em;height:1.15em;object-fit:contain;flex:none;border-radius:0;background:none;box-shadow:none;margin:0}
.ins svg{fill:currentColor}
.ins-don,.ins-fan{border-radius:99px;padding:0 .6em 0 .45em}
.ins-foto{padding:0;background:none;box-shadow:none}.ins-foto img{width:auto;height:1.5em;max-width:5em}
.ins-ver{padding:0;background:none;box-shadow:none;color:inherit}.ins-ver svg{width:1.35em;height:1.35em}
.ins.gris{--c:#6b6b76!important;opacity:.85}.ins.gris img{filter:grayscale(1)}
.ins i{font-style:normal;font-weight:600;max-width:9em;overflow:hidden;text-overflow:ellipsis}
html .lt-glass .ins.ins,html .lt-glass .ins.ins *{color:#fff;text-shadow:none}
.ins-st{display:inline-block;width:auto;height:1.7em;max-width:4em;object-fit:contain;vertical-align:-.42em;margin:0 .1em;border-radius:0;background:none}
.ins-solo .ins-st{height:3.4em;max-width:8em;vertical-align:middle}
.ins-at{font-weight:700;opacity:.78}`;
  const st = document.createElement('style'); st.textContent = css; document.head.append(st);

  const ICO = {
    don: '<path d="M6.500 3h11L23 9.700 12 22 1 9.700z"/><path d="M1.500 9.700h21M8 9.700L12 21l4-11.300M8 9.700L12 3.500l4 6.200" fill="none" stroke="var(--c,#6a45d8)" stroke-width="1.700"/>',
    fan: '<path d="M12 21S2.500 15.300 2.500 8.900A5.300 5.300 0 0 1 12 5.700a5.300 5.300 0 0 1 9.500 3.200C21.500 15.300 12 21 12 21z"/>',
    mod: '<path d="M12 2l8 3v6.500c0 5.200-3.400 8.700-8 10.500-4.600-1.800-8-5.300-8-10.500V5z"/>',
    sub: '<path d="M12 2.500l2.900 6 6.600.9-4.800 4.600 1.200 6.500L12 17.400l-5.900 3.100 1.200-6.500L2.500 9.400l6.600-.9z"/>',
    top: '<path d="M2.500 7l5 4L12 4l4.500 7 5-4-2 12.500h-15z"/>',
    ver: '<path fill="#1597c4" d="M12 1.500l2.800 2.100 3.500-.1 1 3.300 2.800 2-1.200 3.200 1.200 3.300-2.800 2-1 3.300-3.500-.1L12 22.500l-2.800-2-3.500.1-1-3.300-2.800-2L3.100 12 1.900 8.800l2.800-2 1-3.300 3.500.1z"/><path d="M7.700 12.200l3 3 5.600-6" fill="none" stroke="#fff" stroke-width="2.200" stroke-linecap="round" stroke-linejoin="round"/>',
    sube: '<path d="M12 3l8 8.500h-4.800V21H8.800v-9.500H4z"/>', fija: '<path d="M15 2.500l6.500 6.500-2 1.200-1.300-.2-3.700 3.700.3 4.300-1.600 1.500-4.400-4.400L3.600 21.500l-1.100-1.100 6.400-5.200L4.500 10.800 6 9.200l4.300.3L14 5.800l-.2-1.300z"/>',
    resp: '<path d="M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-7.500L7 21.500V17H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M7 8h10M7 12h6" fill="none" stroke="#160b2b" stroke-width="2" stroke-linecap="round"/>',
    duda: '<path d="M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm.1 15.800a1.300 1.300 0 1 1 0-2.600 1.300 1.300 0 0 1 0 2.600zm1.100-4.700v.8h-2.300v-1.400c0-1.500 2.600-1.900 2.600-3.500 0-.8-.6-1.300-1.500-1.300-1 0-1.700.6-1.900 1.600L8 8.900C8.300 6.900 9.800 5.600 12 5.600c2.300 0 3.900 1.300 3.900 3.300 0 2.500-2.700 2.800-2.700 4.200z"/>',
    regalo: '<path d="M3 8h8v4H3zM13 8h8v4h-8zM4.500 13.500H11V21H4.500zM13 13.500h6.500V21H13zM12 7.500C10 7.500 6 7 6 4.700 6 3.400 7 2.500 8.200 2.500 10.500 2.500 12 5 12 7.500zm0 0c2 0 6-.5 6-2.800 0-1.300-1-2.200-2.200-2.200C13.500 2.500 12 5 12 7.500z"/>',
    entra: '<path d="M13 3h6a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-6v-2.500h5.500v-13H13zM9.500 7l5 5-5 5v-3.700H3v-2.600h6.500z"/>', sigue: '<path d="M10 3.500a4.500 4.500 0 1 1 0 9 4.500 4.500 0 0 1 0-9zM2 21c0-4 3.500-6.500 8-6.500s8 2.500 8 6.500zM18.500 6h2v2.500H23v2h-2.500V13h-2v-2.500H16v-2h2.500z"/>',
    comparte: '<path d="M13.500 4l8 7.500-8 7.500v-4.500C8 14.500 4.500 16 2.500 20c0-7 4-11 11-11.500z"/>',
  };
  const ico = n => { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('aria-hidden', 'true'); s.innerHTML = ICO[n] || ''; return s; };
  const url = u => /^(https:\/\/|\/(?!\/))/.test(u || '') ? u : '';
  /** Imagen de TikTok; si no carga, se pone lo de repuesto. */
  function foto(u, repuesto, cls) {
    if (!url(u)) return repuesto();
    const i = document.createElement('img'); i.alt = ''; i.referrerPolicy = 'no-referrer'; if (cls) i.className = cls; i.onerror = () => i.replaceWith(repuesto()); i.src = u; return i;
  }
  // El color sube con el nivel, como en TikTok: cada tramo tiene el suyo.
  const DON = [[1, '#4c7391'], [10, '#2f6fbf'], [15, '#4356d6'], [20, '#6a45d8'], [25, '#8f35c9'], [30, '#b52a9f'], [35, '#cc2b62'], [40, '#c03f1d'], [45, '#8f5600']];
  const FAN = [[1, '#c03a7c'], [10, '#c62f5f'], [20, '#bf3535'], [30, '#ad4d12'], [40, '#855c00']];
  const color = (t, n) => t.reduce((c, [d, x]) => n >= d ? x : c, t[0][1]);
  function chapa(cls, c, titulo, ...k) { const e = document.createElement('span'); e.className = 'bd ins ' + cls; e.style.setProperty('--c', c); e.title = titulo; e.append(...k.filter(x => x != null && x !== '')); return e; }
  const n = x => Math.max(0, Math.floor(Number(x) || 0));

  /** Insignias de una persona, en orden. o: { don, fan, club, rol, top (puesto en tu top), yo (texto de quien transmite) }; con false se quitan. */
  function lista(u, o = {}) {
    u = u || {}; const f = u.insignias || {}, r = [], ve = k => o[k] !== false && o[k] !== 0;
    if (ve('rol')) {
      if (u.owner) r.push(chapa('ins-yo', '#a21caf', 'Quien transmite', o.yo || 'CREADOR'));
      else if (u.moderator) r.push(chapa('mod', '#0b7a56', 'Modera el chat', foto(f.mod, () => ico('mod')), 'MOD'));
    }
    const top = n(o.top) || n(u.topRank);
    if (ve('top') && (top || u.topGifter)) r.push(chapa('top', '#96610a', top ? 'Puesto en el top de donadores de este live' : 'De quienes más donan en este live', foto(top && n(u.topRank) && top !== n(u.topRank) ? '' : f.top, () => ico('top')), top ? 'TOP ' + top : 'TOP'));
    if (ve('don') && n(u.gifterLevel)) r.push(chapa('ins-don' + (u.gifterOff ? ' gris' : ''), color(DON, n(u.gifterLevel)), `Nivel de donador ${n(u.gifterLevel)}`, foto(f.don, () => ico('don')), String(n(u.gifterLevel))));
    if (ve('fan') && n(u.fanLevel)) {
      const c = chapa('fan ins-fan' + (u.fanOff ? ' gris' : ''), color(FAN, n(u.fanLevel)), `Club de fans: nivel ${n(u.fanLevel)}${u.fanClub ? ' · ' + u.fanClub : ''}${u.fanOff ? ' (inactivo)' : ''}`, foto(f.fan, () => ico('fan')), String(n(u.fanLevel)));
      if (o.club && u.fanClub) { const i = document.createElement('i'); i.textContent = u.fanClub; c.append(i); }
      r.push(c);
    }
    if (ve('rol')) {
      const sub = () => chapa('sub', '#6d3fd1', 'Está suscrito', ico('sub'), 'SUB' + (n(u.subTier) > 1 ? ' ' + n(u.subTier) : ''));
      if (u.subscriber) { if (url(f.sub)) { const c = chapa('sub ins-foto', '', 'Está suscrito'); const i = foto(f.sub, () => document.createTextNode('')); i.onerror = () => c.replaceWith(sub()); c.append(i); r.push(c); } else r.push(sub()); }
      if (u.vip) r.push(chapa('vip', '#b0307f', 'VIP del canal', 'VIP'));
      if (u.og) r.push(chapa('og', '#8a5a00', 'De los primeros suscriptores', 'OG'));
      if (u.founder) r.push(chapa('fun', '#8a5a00', 'Fundador del canal', 'FUNDADOR'));
      if (u.friend) r.push(chapa('ami', '#1d6fa5', 'Se siguen mutuamente', 'AMIGO'));
      if (u.newGifter) r.push(chapa('nue', '#a8420f', 'Acaba de mandar su primer regalo', 'NUEVO DONADOR'));
      for (const x of (Array.isArray(u.otras) ? u.otras : []).slice(0, 3)) {
        const t = String(x?.t || ''); if (!t && !url(x?.img)) continue;
        const c = chapa('otra' + (t ? '' : ' ins-foto'), '#4b5563', t || 'Insignia de TikTok'); if (url(x.img)) c.append(foto(x.img, () => document.createTextNode(''))); if (t) c.append(t); r.push(c);
      }
    }
    if (u.verified && ve('rol')) r.push(chapa('ins-ver', '', 'Cuenta verificada', ico('ver')));
    return r;
  }

  const limpia = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  /** Texto de un mensaje con sus stickers en su sitio y las menciones marcadas. */
  function texto(e) {
    const f = document.createDocumentFragment(), s = String(e?.comment || ''), l = Array.isArray(e?.emotes) ? e.emotes.filter(x => url(x?.img)) : [];
    const re = new RegExp((e?.para ? limpia('@' + e.para) + '|' : '') + '@[\\p{L}\\p{N}_.]+', 'gu');
    const pon = t => { let p = 0; for (const m of t.matchAll(re)) { if (m.index && !/[\s(¡¿]/.test(t[m.index - 1])) continue; if (m.index > p) f.append(t.slice(p, m.index)); const a = document.createElement('span'); a.className = 'ins-at'; a.textContent = m[0]; f.append(a); p = m.index + m[0].length; } if (p < t.length) f.append(t.slice(p)); };
    let p = 0;
    for (const x of [...l].sort((a, b) => n(a.i) - n(b.i))) {
      let i = Math.min(Math.max(n(x.i), p), s.length); if (/[\uDC00-\uDFFF]/.test(s[i] || '')) i++;
      if (i > p) pon(s.slice(p, i)); p = i + n(x.n); const nombre = s.slice(i, p); // en Kick y Twitch el emote ocupa el sitio de su nombre
      f.append(foto(x.img, () => document.createTextNode(nombre), 'ins-st'));
    }
    if (p < s.length) pon(s.slice(p));
    return f;
  }
  const solo = e => Array.isArray(e?.emotes) && e.emotes.length > 0 && !e.emotes.reduceRight((s, x) => n(x.n) ? s.slice(0, n(x.i)) + s.slice(n(x.i) + n(x.n)) : s, String(e?.comment || '')).trim();
  /** «subió a nivel 20 de donador» · «entró en tu club de fans». */
  const sube = e => e.que === 'fan' ? (n(e.nivel) <= 1 ? 'se unió a tu club de fans' : `subió al nivel ${n(e.nivel)} de tu club de fans`) : `subió al nivel ${n(e.nivel)} de donador`;
  /** Color del nivel de una persona: el de donador o, si no tiene, el del club de fans. */
  const tono = u => n(u?.gifterLevel) ? color(DON, n(u.gifterLevel)) : n(u?.fanLevel) ? color(FAN, n(u.fanLevel)) : '';
  // Como en TikTok, el nivel y el club van delante del nombre; el puesto y lo demás, detrás.
  const DETRAS = /(^| )(top|ami|nue|otra|ins-ver)( |$)/;
  const parte = l => [l.filter(x => !DETRAS.test(x.className)), l.filter(x => DETRAS.test(x.className))];
  const nivel = u => n(u?.gifterLevel) > 0 || n(u?.fanLevel) > 0;
  /** Quien entra, por turnos: dos segundos cada persona. Con mucha gente a la vez, pasan antes quienes tienen nivel. a: cuántos sitios hay; espera(): si dice que sí, no se cambia todavía. */
  function turnos(pinta, a = 1, espera) {
    const cola = []; let t = 0;
    const pasa = () => {
      if (cola.length && espera?.()) { t = setTimeout(pasa, 400); return; }
      const e = cola.shift(); if (!e) { t = 0; return; }
      pinta(e); t = setTimeout(pasa, 2000 / a);
    };
    return e => {
      if (cola.some(x => x.user?.id === e.user?.id)) return;
      const i = nivel(e.user) ? cola.findIndex(x => !nivel(x.user)) : -1; if (i >= 0) cola.splice(i, 0, e); else cola.push(e);
      if (cola.length > 5) cola.pop(); if (!t) pasa();
    };
  }
  /** De todas sus insignias, las que se enseñan al entrar: su nivel (con la palabra), su club, su puesto y si está verificada. */
  function entrada(l) { const c = k => l.find(x => x.classList.contains(k)), don = c('ins-don'); don?.lastChild.before('Nivel '); return [don, c('ins-fan'), c('top'), c('ins-ver')].filter(Boolean); }
  /** Lo que se sabe de quien entra: «donó 3450 monedas», «12 lives contigo», «11 h viéndote», «te sigue». */
  function sabe(e) {
    const u = e.user || {}, c = e.canal || {}, f = x => Number(x).toLocaleString('es'), r = [];
    if (c.monedas > 0) r.push(`donó ${f(c.monedas)} ${c.monedas === 1 ? 'moneda' : 'monedas'}`); if (c.lives > 1) r.push(`${f(c.lives)} lives contigo`); if (c.tiempo >= 3600) r.push(`${f(Math.floor(c.tiempo / 3600))} h viéndote`);
    if (u.friend) r.push('se siguen'); else if (u.follower) r.push('te sigue'); return r;
  }
  return { lista, texto, solo, sube, ico, foto, tono, parte, nivel, turnos, entrada, sabe };
})();