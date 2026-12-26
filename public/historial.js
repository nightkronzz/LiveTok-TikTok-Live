// LiveTok 2.5 · Mis lives: resumen de cada directo, comparación con los anteriores, imagen para compartir y aviso en Discord.
'use strict';
(() => {
  const durTxt = ms => { const m = Math.round(Math.max(0, ms) / 60000), h = Math.floor(m / 60); return h ? `${h} h ${m % 60} min` : `${m} min`; };
  const dia = (t, o = { weekday: 'long', day: 'numeric', month: 'long' }) => new Date(t).toLocaleDateString('es', o), hora = t => new Date(t).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' });
  // clave, nombre, icono
  const DATOS = [['coins', 'Monedas', 'moneda'], ['peakViewers', 'Máximo viendo', 'ojo'], ['media', 'Viendo de media', 'gente'], ['likes', 'Likes', 'corazon'], ['follows', 'Seguidores nuevos', 'seguir'], ['gifts', 'Regalos', 'regalo'], ['chats', 'Mensajes', 'chat'], ['shares', 'Compartidos', 'compartir']];
  let lista = [], elegido = null, serie = 'coins';

  // ============ la vista ============
  const valor = (x, k) => k === 'dura' ? x.fin - x.ini : x.stats?.[k] || 0;
  function evolucion() {
    const l = lista.slice(0, 20).reverse(), max = Math.max(...l.map(x => valor(x, serie)), 1), nombre = DATOS.find(d => d[0] === serie)[1];
    const tip = el('div', { class: 'dl-tip hidden' });
    const ver = (x, b) => { tip.textContent = `${dia(x.ini, { day: 'numeric', month: 'short' })}: ${fmt(valor(x, serie))}`; tip.classList.remove('hidden'); const ancho = b.parentElement.clientWidth; tip.style.left = Math.max(60, Math.min(ancho - 60, b.offsetLeft + b.offsetWidth / 2)) + 'px'; };
    return el('div', { class: 'card' }, el('div', { class: 'card-head' }, el('h2', {}, 'Cómo has ido'), el('div', { class: 'seg' }, ['coins', 'peakViewers', 'likes', 'follows'].map(k => el('button', { class: k === serie ? 'on' : '', onclick: () => { serie = k; pinta(); } }, DATOS.find(d => d[0] === k)[1])))),
      l.length < 2 ? el('div', { class: 'empty' }, 'Con dos lives o más verás aquí cómo cambian.')
        : el('div', { class: 'his-barras', role: 'group', 'aria-label': `${nombre} en tus últimos ${l.length} lives`, onmouseleave: () => tip.classList.add('hidden') }, tip,
          l.map((x, i) => el('button', { class: 'his-b' + (x.id === elegido?.live?.id ? ' on' : ''), 'aria-label': `${dia(x.ini)}: ${fmt(valor(x, serie))}`, onclick: () => abre(x.id), onmouseenter: e => ver(x, e.currentTarget), onfocus: e => ver(x, e.currentTarget) },
            el('span', {}, el('i', { style: `height:${Math.max(1, valor(x, serie) / max * 100)}%` })), el('small', {}, l.length <= 12 || i % 2 === (l.length - 1) % 2 ? dia(x.ini, { day: 'numeric', month: 'numeric' }) : '')))));
  }
  /** «+35 % que tu media», sin color de alarma: bajar un día es normal. */
  function contra(v, base) {
    if (!base) return null;
    const p = Math.round((v - base) / base * 100);
    return el('small', { class: 'his-dif ' + (p > 0 ? 'sube' : p < 0 ? 'baja' : '') }, p === 0 ? 'igual que tu media' : `${p > 0 ? '▲' : '▼'} ${fmt(Math.abs(p))} % ${p > 0 ? 'más' : 'menos'} que tu media`);
  }
  const persona = (u, i, pie) => el('div', { class: u.id ? 'tocable' : '', onclick: u.id ? () => LT_ficha(u.id) : null }, el('span', { class: 'n' }, i + 1), LT_cara(u, 'mini'), el('span', { class: 'name' }, u.nick), el('span', { class: 'v' }, pie));
  function detalle() {
    const d = elegido, x = d?.live; if (!x) return el('div', { class: 'card vacio' }, ico('lives'), el('h2', {}, 'Aún no hay ningún live guardado'), el('p', { class: 'muted' }, 'Cuando termines uno, aquí tendrás su resumen: monedas, quién apoyó más, el mejor momento y la gráfica de espectadores.'));
    const s = x.stats, m = d.media, rec = k => d.records?.includes(k) ? el('em', { class: 'his-rec' }, 'Récord') : null, mo = x.momento, graf = el('div', { class: 'dl-graf' });
    setTimeout(() => LT_grafica(graf, x.puntos || [], 'En este live no se supo cuánta gente había.'));
    return el('div', {}, el('div', { class: 'card' }, el('div', { class: 'card-head his-tit' }, el('div', {}, el('h2', {}, d.ahora ? 'Este live, hasta ahora' : dia(x.ini)), el('p', { class: 'muted' }, `${hora(x.ini)} – ${d.ahora ? 'ahora' : hora(x.fin)} · ${durTxt(x.fin - x.ini)}`, rec('dura'))),
      el('div', { class: 'row' }, el('button', { class: 'btn primary', onclick: () => imagen(x) }, 'Crear imagen'), d.ahora ? null : el('button', { class: 'btn ghost', onclick: safe(async () => { if (await confirmBox('¿Borrar este resumen?', dia(x.ini) + '. Los puntos y los tops no cambian.', 'Borrar')) { await api('DELETE', '/api/historial/' + x.id); elegido = null; await trae(); } }) }, 'Borrar'))),
    el('div', { class: 'his-datos' }, DATOS.map(([k, n, i]) => el('div', { class: 'stat k-' + k }, ico(i), el('b', {}, fmt(s[k])), el('span', {}, n), rec(k), contra(s[k] || 0, m?.[k])))),
    m ? el('p', { class: 'muted small' }, d.cuantos === 1 ? 'Comparado con tu live anterior.' : `Comparado con la media de tus ${d.cuantos} lives anteriores.`) : null),
    el('div', { class: 'grid-2 his-dos' },
      el('div', { class: 'card' }, el('h2', {}, 'Quién apoyó más'), x.donadores > 10 ? el('p', { class: 'muted small' }, `${fmt(x.donadores)} personas mandaron regalos`) : null, el('div', { class: 'toplist' }, x.top?.length ? x.top.slice(0, 10).map((u, i) => persona(u, i, fmt(u.v))) : el('div', { class: 'empty' }, 'En este live no hubo regalos.'))),
      el('div', {}, el('div', { class: 'card' }, el('h2', {}, 'Espectadores'), graf),
        mo ? el('div', { class: 'card his-momento' }, giftIcon(giftByName(mo.gift) || { name: mo.gift }, 54), el('div', {}, el('h2', {}, 'El mejor momento'), el('p', {}, `A las ${hora(mo.t)} llegaron ${fmt(mo.c)} monedas en un minuto. `, el('b', {}, mo.nick), ` mandó ${mo.count > 1 ? fmt(mo.count) + ' × ' : ''}${giftByName(mo.gift)?.name || mo.gift}.`))) : null,
        x.clips?.length ? el('div', { class: 'card' }, el('h2', {}, 'Momentos guardados'), x.clips.map(c => el('div', { class: 'his-clip' }, el('time', {}, hora(c.t)), el('span', {}, [c.motivo, c.nick].filter(Boolean).join(' · ')), panelLocal ? el('button', { class: 'btn tiny soft', onclick: safe(() => api('POST', '/api/clip/abre', { ruta: c.ruta })) }, 'Ver archivo') : null))) : null,
        x.fieles?.length ? el('div', { class: 'card' }, el('h2', {}, 'Quién estuvo más tiempo'), el('div', { class: 'toplist' }, x.fieles.map((u, i) => persona(u, i, LT_rato(u.v))))) : null,
        x.likes?.length ? el('div', { class: 'card' }, el('h2', {}, 'Más likes'), el('div', { class: 'toplist' }, x.likes.map((u, i) => persona(u, i, fmt(u.v))))) : null)));
  }
  function pinta() {
    const h = $('#hisBody'); if (!h) return;
    h.replaceChildren(...[lista.length ? evolucion() : null, lista.length > 1 ? el('label', { class: 'his-elige' }, 'Live', el('select', { onchange: e => abre(Number(e.target.value)) }, lista.map(x => el('option', { value: x.id, selected: x.id === elegido?.live?.id }, `${dia(x.ini)} · ${hora(x.ini)} · ${fmt(x.stats.coins)} monedas`)))) : null, detalle()].filter(Boolean));
  }
  const abre = safe(async id => { elegido = await api('GET', '/api/historial/' + id); pinta(); });
  async function trae(id) { lista = await api('GET', '/api/historial'); elegido = await api('GET', '/api/historial/' + (id || lista[0]?.id || 'actual')); if (!elegido.live?.stats) elegido = null; pinta(); }
  LTX.onView.historial = safe(async () => { $('#dlFin').hidden = true; await trae(LTX.live || (elegido?.ahora ? 0 : elegido?.live?.id)); LTX.live = 0; });
  LTX.onMsg.push(m => {
    if (m.kind !== 'resumen') return;
    LTX.live = m.id; elegido = null;
    const h = $('#dlFin'); h.hidden = false; h.replaceChildren(ico('bien'), el('div', {}, el('b', {}, 'Tu live terminó'), el('p', { class: 'muted' }, 'El resumen está listo, con una imagen para compartir.')), el('button', { class: 'btn primary', onclick: () => go('historial') }, 'Ver resumen'), el('button', { class: 'btn ghost', onclick: () => { h.hidden = true; } }, 'Cerrar'));
    if ($('#view-historial').classList.contains('active')) LTX.onView.historial(); else toast('El resumen de tu live está listo en «En directo»', 'ok');
  });
  $('#dlHead')?.before(el('div', { id: 'dlFin', class: 'card dl-animo', hidden: true }));

  // ============ imagen para compartir ============
  const FONDOS = { noche: ['Noche', '#1a0b2e', '#3b0f66', '#c084fc', '#f0abfc'], fuego: ['Fuego', '#2a0a08', '#7c1d0c', '#fb923c', '#fde047'], mar: ['Mar', '#04152b', '#0b4a6f', '#38bdf8', '#a7f3d0'], oro: ['Oro', '#1c1407', '#5c3d0a', '#fbbf24', '#fef3c7'] };
  const foto = src => new Promise(r => { if (!src) return r(null); const i = new Image(); i.onload = () => r(i); i.onerror = () => r(null); i.src = src; setTimeout(() => r(null), 9000); });
  const desde = u => /^https:/.test(u || '') ? '/api/foto?u=' + encodeURIComponent(u) : '';
  /** Dibuja el resumen. 1080×1920: arriba y abajo queda aire porque TikTok pone ahí sus botones. */
  async function dibuja(cv, x, o) {
    const W = cv.width = 1080, H = cv.height = 1920, c = cv.getContext('2d'), [, a, b, k1, k2] = FONDOS[o.fondo], s = x.stats;
    const top = (x.top || []).slice(0, 3), mo = o.momento && x.momento, g = mo && giftByName(mo.gift);
    const [fotos, regalo] = await Promise.all([Promise.all(top.map(u => foto(desde(u.avatar)))), foto(g?.image ? desde(g.image) || g.image : '')]);
    const F = (n, p = 800) => { c.font = `${p} ${n}px Outfit, "Segoe UI", Arial, sans-serif`; };
    const T = (t, X, Y, n, color, p = 800, al = 'center', max = 900) => { F(n, p); t = String(t); let z = n; while (c.measureText(t).width > max && z > n * .8) { z -= 2; F(z, p); } if (c.measureText(t).width > max) { while (t.length > 1 && c.measureText(t + '…').width > max) t = t.slice(0, -1); t = t.trimEnd() + '…'; } c.fillStyle = color; c.textAlign = al; c.fillText(t, X, Y); return c.measureText(t).width; };
    const caja = (X, Y, w, h, r, fill, borde) => { c.beginPath(); c.roundRect(X, Y, w, h, r); c.fillStyle = fill; c.fill(); if (borde) { c.strokeStyle = borde; c.lineWidth = 2; c.stroke(); } };
    const fondo = c.createLinearGradient(0, 0, W * .5, H); fondo.addColorStop(0, a); fondo.addColorStop(.55, b); fondo.addColorStop(1, a); c.fillStyle = fondo; c.fillRect(0, 0, W, H);
    for (const [X, Y, r, q] of [[130, 250, 520, k1], [980, 1180, 620, k2], [90, 1720, 420, k1]]) { const z = c.createRadialGradient(X, Y, 0, X, Y, r); z.addColorStop(0, q + '55'); z.addColorStop(1, q + '00'); c.fillStyle = z; c.fillRect(0, 0, W, H); }
    c.globalAlpha = .1; c.strokeStyle = '#fff'; c.lineWidth = 3; for (let i = -6; i < 16; i++) { c.beginPath(); c.moveTo(i * 140, 0); c.lineTo(i * 140 - 420, H); c.stroke(); } c.globalAlpha = 1;
    // Cabecera.
    T('MI LIVE EN NÚMEROS', W / 2, 215, 40, k2, 800); T('@' + String(x.canal || '').replace(/^@/, ''), W / 2, 300, 78, '#fff', 900);
    T(`${dia(x.ini, { day: 'numeric', month: 'long' })} · ${durTxt(x.fin - x.ini)}`, W / 2, 358, 36, 'rgba(255,255,255,.75)', 600);
    // Cifras.
    let y = 410; const cifras = [o.monedas && ['Monedas', s.coins], ['Máximo viendo', s.peakViewers], ['Likes', s.likes], ['Nuevos seguidores', s.follows], !o.monedas && ['Mensajes', s.chats]].filter(Boolean).filter(z => z[1] > 0).slice(0, 4);
    cifras.forEach(([n, v], i) => { const X = 90 + (i % 2) * 460, Y = y + Math.floor(i / 2) * 206, w = cifras.length % 2 && i === cifras.length - 1 ? 900 : 440; caja(X, Y, w, 186, 32, 'rgba(255,255,255,.09)', 'rgba(255,255,255,.14)'); T(fmt(v), X + w / 2, Y + 104, 84, '#fff', 900, 'center', w - 50); T(n, X + w / 2, Y + 154, 32, 'rgba(255,255,255,.72)', 600, 'center', w - 40); });
    y += Math.ceil(cifras.length / 2) * 206;
    // Podio.
    if (top.length) {
      T('QUIÉNES MÁS APOYARON', W / 2, y + 62, 40, k2, 800); y += 92;
      const sitio = top.length === 1 ? [[540, 0, 1]] : top.length === 2 ? [[350, 0, 1], [730, 40, .84]] : [[540, 0, 1], [220, 62, .8], [860, 62, .8]], puesto = ['#fbbf24', '#d1d5db', '#d97706'];
      top.forEach((u, i) => { const [X, dy, z] = sitio[i], r = 108 * z, Y = y + dy + r + 12, im = fotos[i];
        c.save(); c.beginPath(); c.arc(X, Y, r, 0, 7); c.fillStyle = `hsl(${[...String(u.nick)].reduce((p, q) => (p * 31 + q.charCodeAt(0)) % 360, 7)} 45% 40%)`; c.fill(); c.clip();
        if (im) { const m = Math.min(im.width, im.height); c.drawImage(im, (im.width - m) / 2, (im.height - m) / 2, m, m, X - r, Y - r, r * 2, r * 2); } else T((String(u.nick).replace(/[^\p{L}\p{N}]/gu, '')[0] || '?').toUpperCase(), X, Y + r * .36, r, '#fff', 800);
        c.restore(); c.beginPath(); c.arc(X, Y, r, 0, 7); c.lineWidth = 10 * z; c.strokeStyle = puesto[i]; c.stroke();
        c.beginPath(); c.arc(X, Y + r, 34 * z, 0, 7); c.fillStyle = puesto[i]; c.fill(); T(String(i + 1), X, Y + r + 14 * z, 40 * z, '#1a1206', 900);
        T(u.nick, X, Y + r + 88 * z, 42 * z, '#fff', 800, 'center', 300); if (o.monedas) T(fmt(u.v) + (u.v === 1 ? ' moneda' : ' monedas'), X, Y + r + 88 * z + 40, 30, 'rgba(255,255,255,.75)', 600, 'center', 300); });
      y += 380;
    }
    // Mejor momento.
    if (mo) {
      y += 6; caja(90, y, 900, 214, 32, 'rgba(255,255,255,.12)', k1 + '88'); let X = 140;
      if (regalo) { c.drawImage(regalo, 122, y + 37, 140, 140); X = 296; }
      T('EL MEJOR MOMENTO', X, y + 62, 32, k2, 800, 'left', 660); T(mo.nick, X, y + 118, 50, '#fff', 900, 'left', 990 - X - 40);
      T(`${mo.count > 1 ? fmt(mo.count) + ' × ' : ''}${g?.name || mo.gift}${o.monedas ? ` · ${fmt(mo.c)} monedas en un minuto` : ''}`, X, y + 168, 34, 'rgba(255,255,255,.8)', 600, 'left', 990 - X - 40);
      y += 214;
    }
    // Crédito: va siempre en la imagen (CREDITOS.md).
    const Y = Math.max(y + 74, 1560); T('Hecho con LiveTok', W / 2, Y, 34, 'rgba(255,255,255,.85)', 700); T('Creado por Nightkronz · TikTok @nightkronzz', W / 2, Y + 44, 30, 'rgba(255,255,255,.7)', 600);
  }
  function imagen(x) {
    const o = { fondo: 'noche', monedas: true, momento: true, ...JSON.parse(localStorage.getItem('lt_resumen') || '{}') }; if (!FONDOS[o.fondo]) o.fondo = 'noche';
    const cv = el('canvas', { class: 'his-img', role: 'img', 'aria-label': 'Resumen del live' });
    const hazlo = safe(async () => { localStorage.setItem('lt_resumen', JSON.stringify(o)); await document.fonts?.ready; await dibuja(cv, x, o); });
    const png = () => new Promise((ok, no) => cv.toBlob(b => b ? ok(b) : no(new Error('No se pudo crear la imagen')), 'image/png'));
    const d = el('dialog', { class: 'modal small', onclick: e => { if (e.target === d) d.close(); }, onclose: () => d.remove() },
      el('div', { class: 'modal-head' }, el('h2', {}, 'Imagen de tu live'), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body his-crea' }, cv, el('div', {}, el('p', { class: 'muted small' }, 'Tamaño vertical, lista para subirla a TikTok como foto.'), fld('Color', sel(o, 'fondo', Object.entries(FONDOS).map(([k, v]) => [k, v[0]]), hazlo)), sw(o, 'monedas', 'Enseñar las monedas', hazlo), x.momento ? sw(o, 'momento', 'Enseñar el mejor momento', hazlo) : null,
        el('button', { class: 'btn primary', onclick: safe(async () => { const u = URL.createObjectURL(await png()); el('a', { href: u, download: `resumen-live-${new Date(x.ini).toISOString().slice(0, 10)}.png` }).click(); setTimeout(() => URL.revokeObjectURL(u), 60000); toast('Guardada en Descargas', 'ok'); }) }, 'Guardar imagen'),
        el('button', { class: 'btn soft', onclick: safe(async () => { await navigator.clipboard.write([new ClipboardItem({ 'image/png': png() })]); toast('Imagen copiada', 'ok'); }) }, 'Copiar imagen'))));
    document.body.append(d); d.showModal(); hazlo();
  }

  // ============ Discord ============
  LTX.onState.push(() => {
    const h = $('#setDiscord'); if (!h || h.contains(document.activeElement)) return;
    const c = structuredClone(S.settings.discord || { enabled: false, url: '', texto: '', mencion: false, resumen: false });
    const guarda = async () => { const s = await api('PUT', '/api/settings', { discord: c }); S.settings.discord = s.discord; };
    h.replaceChildren(head('Avisar en Discord', sw(c, 'enabled', 'Activado', safe(guarda))), el('p', { class: 'muted small' }, 'Cuando empieces live, LiveTok lo escribe en tu servidor con el enlace. En Discord: Ajustes del canal → Integraciones → Webhooks → Nuevo webhook → Copiar URL.'),
      fld('URL del webhook', inp(c, 'url', { type: 'password', ph: 'https://discord.com/api/webhooks/…' })), fld('Mensaje', el('textarea', { rows: 3, oninput: e => { c.texto = e.target.value; } }, c.texto), 'Puedes usar {canal} y {enlace}'), sw(c, 'mencion', 'Avisar a todos con @everyone'), sw(c, 'resumen', 'Al terminar, mandar también el resumen del live'),
      row(el('button', { class: 'btn primary', onclick: safe(async () => { if (c.url.trim()) c.enabled = true; await guarda(); h.querySelector('input[type=checkbox]').checked = c.enabled; toast('Guardado', 'ok'); }) }, 'Guardar'), el('button', { class: 'btn soft', onclick: safe(async () => { await api('POST', '/api/discord/prueba', c); toast('Mensaje enviado a Discord', 'ok'); }) }, 'Enviar uno de prueba')));
  });
})();
