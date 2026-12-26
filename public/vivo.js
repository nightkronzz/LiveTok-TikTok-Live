// LiveTok 1.9 · En directo (todo lo que pasa en tu live), LIVES (quién transmite ahora) y panel del creador.
'use strict';
(() => {
  const PFN = { tiktok: 'TikTok', kick: 'Kick', twitch: 'Twitch' };
  const LINK = { tiktok: u => `https://www.tiktok.com/@${u}/live`, kick: u => `https://kick.com/${u}`, twitch: u => `https://www.twitch.tv/${u}` };
  const badge = p => el('span', { class: 'pf-badge pf-' + p, title: PFN[p] || p }, window.LT_PF?.[p]?.icon || '?');
  const dur = ms => { const s = Math.max(0, Math.floor(ms / 1000)), h = Math.floor(s / 3600); return `${h ? h + ':' : ''}${String(Math.floor(s / 60) % 60).padStart(h ? 2 : 1, '0')}:${String(s % 60).padStart(2, '0')}`; };
  const hora = t => new Date(t).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' });
  const open = url => safe(() => api('POST', '/api/open', { url }))();
  const inicial = n => (String(n || '?').replace(/[^\p{L}\p{N}]/gu, '')[0] || '?').toUpperCase();
  const tono = n => [...String(n)].reduce((a, c) => (a * 31 + c.charCodeAt(0)) % 360, 7);
  function cara(u, cls = '') {
    const letra = () => el('span', { class: 'cara ' + cls, style: `--h:${tono(u.nick)}` }, inicial(u.nick));
    return /^https?:\/\//.test(u.avatar || '') ? el('img', { class: 'cara ' + cls, src: u.avatar, alt: '', loading: 'lazy', referrerpolicy: 'no-referrer', onerror: e => e.target.replaceWith(letra()) }) : letra();
  }

  // ============ EN DIRECTO ============
  let L = { pf: {}, points: [], feed: [], joins: [], since: 0 }, on = {};
  const CARDS = [['viewers', 'ojo', 'Viendo ahora'], ['likes', 'corazon', 'Likes'], ['coins', 'moneda', 'Monedas'], ['gifts', 'regalo', 'Regalos'], ['follows', 'seguir', 'Seguidores nuevos'], ['chats', 'chat', 'Mensajes'], ['shares', 'compartir', 'Compartidos'], ['joins', 'entrar', 'Entradas'], ['subs', 'estrella', 'Suscripciones'], ['peakViewers', 'subir', 'Máximo viendo']];
  function cards(st) {
    const box = $('#stats'); if (!box || !st) return;
    if (!box.children.length) box.replaceChildren(...CARDS.map(([k, i, t]) => el('div', { class: 'stat k-' + k }, ico(i), el('b', { 'data-k': k }, '0'), el('span', {}, t))));
    // Con varias plataformas a la vez, «viendo ahora» es la suma.
    const sum = Object.values(L.pf).reduce((a, x) => a + (x.v || 0), 0);
    for (const [k] of CARDS) tween($(`#stats b[data-k="${k}"]`), k === 'viewers' ? Math.max(sum, Object.keys(L.pf).length > 1 ? 0 : st.viewers || 0) : k === 'peakViewers' ? Math.max(st.peakViewers || 0, ...L.points.map(p => p[1]), 0) : st[k] || 0);
  }
  LTX.stats = cards;

  const TXT = {
    like: e => [ 'dio ', el('b', {}, fmt(e.likes)), e.likes === 1 ? ' like' : ' likes'], follow: () => ['te empezó a seguir'], share: () => ['compartió tu live'],
    subscribe: e => [e.gifted ? `regaló ${e.count > 1 ? e.count + ' suscripciones' : 'una suscripción'}` : 'se suscribió' + (e.months > 1 ? ` (${e.months} meses)` : '')], raid: e => [`llegó con ${fmt(e.viewers)} espectadores`], sube: e => [INS.sube(e)], redeem: e => ['canjeó ', el('b', {}, e.reward?.title || 'una recompensa')],
  };
  const TI = { like: 'corazon', follow: 'seguir', share: 'compartir', subscribe: 'estrella', raid: 'gente', redeem: 'estrella', sube: 'subir' };
  const nombre = e => el('b', { class: 'quien' }, e.user?.nick || 'Alguien');
  const cuando = e => el('time', {}, hora(e.t || Date.now()));
  function fila(e) {
    const pf = e.platform && e.platform !== 'tiktok' ? badge(e.platform) : null;
    if (e.type === 'resp') return el('div', { class: 'dl-msg dl-resp' }, el('span', { class: 'dl-ic' }, ico('chat')), el('div', {}, el('p', {}, INS.texto(e))), pf, cuando(e));
    if (CHAT.has(e.type)) return el('div', { class: 'dl-msg' }, cara(e.user), el('div', {}, el('div', { class: 'dl-top' }, nombre(e), INS.lista(e.user, { yo: 'TÚ' }), e.type === 'pregunta' ? el('em', {}, 'pregunta') : null, pf, cuando(e)), el('p', { class: INS.solo(e) ? 'ins-solo' : null }, INS.texto(e))),
      e.comment ? el('button', { type: 'button', class: 'dl-pon', title: 'Mostrar en pantalla', 'aria-label': 'Mostrar en pantalla', onclick: () => LT_destaca(e) }, ico('overlays')) : null);
    if (e.type === 'gift') { const c = (e.gift.coins || 0) * (e.gift.count || 1); return el('div', { class: 'dl-gift' + (c >= 1000 ? ' grande' : c >= 100 ? ' medio' : '') }, giftIcon(e.gift, 44), el('div', {}, el('div', { class: 'dl-top' }, nombre(e), INS.lista(e.user, { rol: false }), pf, cuando(e)), el('p', {}, `${e.gift.name} × ${fmt(e.gift.count)}`)), el('strong', {}, fmt(c), el('small', {}, e.gift.currency === 'bits' ? 'bits' : e.gift.currency === 'kicks' ? 'kicks' : c === 1 ? 'moneda' : 'monedas'))); }
    return el('div', { class: 'dl-act a-' + e.type }, el('span', { class: 'dl-ic' }, ico(TI[e.type] || 'estrella')), el('div', {}, nombre(e), ' ', TXT[e.type]?.(e) || ''), pf, cuando(e));
  }
  const CHAT = new Set(['chat', 'sticker', 'pregunta', 'resp']);
  const LISTA = { chat: ['dlChat', 200], gift: ['dlGifts', 100], act: ['dlActs', 120] };
  let ultLike = null;
  function push(e, lento) {
    if (e.type === 'join') {
      const box = $('#dlJoins'); if (!box) return;
      box.querySelector('.empty')?.remove();
      box.prepend(el('span', { class: 'dl-join', title: e.user?.nick }, cara(e.user || {}, 'mini'), e.user?.nick || ''));
      while (box.children.length > 40) box.lastChild.remove();
      return;
    }
    const k = CHAT.has(e.type) ? 'chat' : e.type === 'gift' ? 'gift' : TXT[e.type] ? 'act' : null; if (!k) return;
    const [id, max] = LISTA[k], box = $('#' + id); if (!box) return;
    box.querySelector('.empty')?.remove();
    if (e.type === 'like' && ultLike?.id === e.user?.id && ultLike.row === box.firstChild) { ultLike.ev.likes += e.likes; const r = fila(ultLike.ev); r.style.animation = 'none'; box.replaceChild(r, ultLike.row); ultLike.row = r; return; }
    const r = fila(e); r.ev = e; if (lento) r.style.animation = 'none';
    // El chat crece hacia abajo como en una app de mensajes; si subiste a leer, no te mueve.
    if (k === 'chat') { const abajo = box.scrollHeight - box.scrollTop - box.clientHeight < 60; box.append(r); while (box.children.length > max) box.firstChild.remove(); if (abajo || lento) box.scrollTop = box.scrollHeight; }
    else { box.prepend(r); while (box.children.length > max) box.lastChild.remove(); }
    if (e.type === 'like') ultLike = { id: e.user?.id, row: r, ev: { ...e, t: e.t || Date.now() } };
  }
  const vacio = t => el('div', { class: 'empty' }, t);
  // Lo que llega mientras se pide la lista se guarda y se añade después, sin perderlo ni repetirlo.
  let cola = null, ya = [], enCurso = null;
  const clave = e => JSON.stringify([e.type, e.user?.id || e.user?.nick, e.comment, e.gift?.name, e.type === 'gift' ? e.gift?.count : null]);
  function llega(e) {
    if (cola) { cola.push(e); return; }
    const i = ya.indexOf(clave(e)); if (i >= 0) { ya.splice(i, 1); return; }
    push(e);
  }
  const cargar = () => enCurso ||= cargarYa().finally(() => { enCurso = null; });
  async function cargarYa() {
    const ini = Date.now(), espera = cola = [];
    try { L = await api('GET', '/api/live'); cola = null; } catch (e) { cola = null; espera.forEach(x => push(x)); throw e; }
    ultLike = null;
    $('#dlChat').replaceChildren(vacio('Aquí verás los mensajes del chat.')); $('#dlGifts').replaceChildren(vacio('Aquí verás cada donación con su valor.'));
    $('#dlActs').replaceChildren(vacio('Likes, seguidores nuevos y compartidos.')); $('#dlJoins').replaceChildren(vacio('Quien entre a tu live aparece aquí.'));
    L.feed.forEach(e => push(e, true)); L.joins.forEach(e => push(e, true));
    const vistos = ya = [...L.feed, ...L.joins].filter(e => e.t >= ini - 150).map(clave);
    espera.forEach(llega); setTimeout(() => { if (ya === vistos) ya = []; }, 1500);
    cards(S.stats); cabecera(); grafica();
  }
  const conectadas = () => Object.keys(PFN).filter(p => on[p]);
  function cabecera() {
    const act = conectadas(), t = Math.min(...Object.values(L.pf).map(x => x.t).filter(Boolean), Infinity);
    const box = $('#dlHead'); if (!box) return;
    $('#navLiveDot').className = 'dot-mini ' + (act.length ? 'on' : '');
    box.classList.toggle('on', !!act.length);
    $('#dlClock').dataset.t = act.length ? (t < Infinity ? t : L.since || '') : '';
    $('#dlClockLabel').textContent = !act.length ? 'Sin conexión' : t < Infinity ? 'en directo' : 'desde que conectaste';
    $('#dlPf').replaceChildren(...(act.length ? act.map(p => el('div', { class: 'dl-pf' }, badge(p), el('div', {}, el('b', {}, L.pf[p]?.v != null ? fmt(L.pf[p].v) : '—'), el('small', {}, L.pf[p]?.v != null ? 'viendo en ' + PFN[p] : PFN[p] + (p === 'twitch' ? ': vincula tu cuenta para ver cuántos miran' : ' no dice cuántos miran')))))
      : [el('p', { class: 'muted' }, 'Conecta tu live en Inicio y todo aparece aquí en tiempo real.'), el('button', { class: 'btn primary', onclick: () => go('home') }, 'Conectar mi live')]));
    reloj();
  }
  function reloj() { const c = $('#dlClock'); if (c) c.textContent = c.dataset.t ? dur(Date.now() - Number(c.dataset.t)) : '0:00'; }
  setInterval(() => { if ($('#view-directo')?.classList.contains('active')) reloj(); }, 1000);
  // Gráfica de espectadores: una sola serie, sin adornos.
  const grafica = () => { const b = $('#dlGraf'); if (b) pintaGraf(b, L.points || [], 'La gráfica empieza cuando haya unos minutos de live.'); };
  window.LT_grafica = pintaGraf; window.LT_cara = cara;
  function pintaGraf(box, pts, nada) {
    if (pts.length < 2) { box.replaceChildren(vacio(nada)); return; }
    const W = 600, H = 150, m = 8, x0 = pts[0][0], x1 = pts.at(-1)[0], max = Math.max(...pts.map(p => p[1]), 1);
    const X = t => m + (t - x0) / Math.max(1, x1 - x0) * (W - 2 * m), Y = v => H - 18 - v / max * (H - 36);
    const d = pts.map((p, i) => (i ? 'L' : 'M') + X(p[0]).toFixed(1) + ' ' + Y(p[1]).toFixed(1)).join('');
    const NS = 'http://www.w3.org/2000/svg', svg = document.createElementNS(NS, 'svg'); svg.setAttribute('viewBox', `0 0 ${W} ${H}`); svg.setAttribute('role', 'img'); svg.setAttribute('aria-label', `Espectadores: máximo ${fmt(max)}, ahora ${fmt(pts.at(-1)[1])}`);
    const add = (n, a, t) => { const e = document.createElementNS(NS, n); for (const k in a) e.setAttribute(k, a[k]); if (t != null) e.textContent = t; svg.append(e); return e; };
    for (const f of [0, .5, 1]) add('line', { x1: m, x2: W - m, y1: Y(max * f), y2: Y(max * f), class: 'gl' });
    add('text', { x: m, y: Y(max) - 5, class: 'gt' }, fmt(max)); add('text', { x: m, y: H - 3, class: 'gt' }, hora(x0)); add('text', { x: W - m, y: H - 3, class: 'gt', 'text-anchor': 'end' }, hora(x1));
    add('path', { d: d + `L${X(x1).toFixed(1)} ${Y(0)}L${X(x0).toFixed(1)} ${Y(0)}Z`, class: 'ga' }); add('path', { d, class: 'gp' });
    const dot = add('circle', { r: 4, class: 'gd', cx: X(x1), cy: Y(pts.at(-1)[1]) });
    const tip = el('div', { class: 'dl-tip hidden' });
    const hover = ev => { const r = svg.getBoundingClientRect(), t = x0 + ((ev.clientX - r.left) / r.width * W - m) / (W - 2 * m) * (x1 - x0); const p = pts.reduce((a, b) => Math.abs(b[0] - t) < Math.abs(a[0] - t) ? b : a); dot.setAttribute('cx', X(p[0])); dot.setAttribute('cy', Y(p[1])); tip.textContent = `${fmt(p[1])} viendo · ${hora(p[0])}`; tip.style.left = X(p[0]) / W * 100 + '%'; tip.classList.remove('hidden'); };
    svg.addEventListener('pointermove', hover); svg.addEventListener('pointerleave', () => { tip.classList.add('hidden'); dot.setAttribute('cx', X(x1)); dot.setAttribute('cy', Y(pts.at(-1)[1])); });
    box.replaceChildren(svg, tip);
  }
  const estado = async () => { const r = await api('GET', '/api/platforms'); for (const p in PFN) on[p] = r[p]?.status === 'conectado'; };
  LTX.onView.directo = safe(async () => { await estado(); await cargar(); });
  LTX.onState.push(async () => { await estado().catch(() => {}); L = await api('GET', '/api/live').catch(() => L); cards(S.stats); cabecera(); });
  LTX.onMsg.push(m => {
    if (m.kind === 'event') llega({ ...m.event, t: Date.now() });
    if (m.kind === 'chatx' && m.e.type !== 'fija') llega({ ...m.e, t: Date.now() });
    if (m.kind === 'borra') $$('#dlChat .dl-msg').forEach(r => { if (r.ev && ((m.mid && r.ev.mid === m.mid) || (m.id && String(r.ev.user?.id).toLowerCase() === m.id))) r.remove(); });
    if (m.kind === 'live') { L = { ...L, ...m.live }; cards(S.stats); cabecera(); if ($('#view-directo').classList.contains('active')) grafica(); }
    if (m.kind === 'status') { on.tiktok = m.status === 'conectado'; cabecera(); }
    if (m.kind === 'pstatus') { on[m.platform] = m.status?.status === 'conectado'; cabecera(); }
    if (m.kind === 'stats' && !m.stats?.chats && !m.stats?.gifts && !m.stats?.likes && $('#view-directo').classList.contains('active') && $('#dlChat .dl-msg')) cargar().catch(() => {});
  });

  // ============ CHAT FLOTANTE ============
  let FLO = null;
  const flotante = safe(async (op, x = {}) => { FLO = await api('POST', '/api/flotante', { op, ...x }); });
  function tarjeta() {
    const c = $('#floCard'), b2 = $('#btnFlotante'), si = !!FLO?.abierto, abrir = () => flotante(si ? 'cerrar' : 'abrir'); if (!c || !FLO) return;
    b2.textContent = si ? 'Cerrar chat flotante' : 'Abrir chat flotante'; b2.onclick = abrir;
    if (!panelLocal) return c.replaceChildren(el('div', { class: 'flo-top' }, el('div', {}, el('h2', {}, 'Chat para moderar'), el('p', { class: 'muted' }, 'Ábrelo en una ventana aparte para silenciar, bloquear y borrar mensajes desde este equipo.')), el('a', { class: 'btn primary', href: withKey(location.origin + '/flotante.html'), target: '_blank' }, 'Abrir chat')));
    const a = FLO.ajustes, pon = x => flotante('ajustes', { ajustes: x }), abierta = c.querySelector('details')?.open;
    const tecla = (k, t) => { const o = { [k]: a[k] || '' }, i = hotkeyInput(o, k); i.addEventListener('change', () => pon({ [k]: o[k] })); return el('label', { class: 'field' }, t, i); };
    const solo = (p, t) => el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: a.oficial?.[p] === true, onchange: e => pon({ oficial: { [p]: e.target.checked } }) }), el('i'), t);
    const oficial = (p, nom, ...k) => el('div', { class: 'flo-ofi' }, el('div', { class: 'flo-top' }, el('div', {}, el('b', {}, `Chat oficial de ${nom}`), p === 'tiktok' && FLO.sesion ? el('span', { class: 'tag' }, 'Sesión iniciada') : null, k[0]), k[1]), k[2]);
    const abrirOfi = (p, t, cl = 'soft') => el('button', { class: 'btn ' + cl, onclick: () => flotante('oficial', { p }) }, t);
    const chats = [oficial('tiktok', 'TikTok', el('p', { class: 'muted' }, FLO.sesion ? 'Lo que silencies o bloquees ahí vale en TikTok.' : 'Inicia sesión una sola vez y, cuando empieces live, tu chat aparece solo con las opciones de moderar de TikTok.'),
      FLO.sesion ? el('div', { class: 'row' }, el('button', { class: 'btn ghost', onclick: () => flotante('salir') }, 'Cerrar sesión'), abrirOfi('tiktok', 'Abrir')) : abrirOfi('tiktok', 'Iniciar sesión en TikTok', 'primary'),
      FLO.sesion ? solo('tiktok', 'Que aparezca solo al empezar mi live') : el('p', { class: 'muted small' }, 'Lo más rápido es «Usar código QR» y escanearlo con la app de TikTok. La contraseña la escribes en la página de TikTok: LiveTok no la ve, y la sesión se queda en este PC.')),
      ...[['kick', 'Kick'], ['twitch', 'Twitch']].filter(([p]) => FLO.oficiales?.[p]).map(([p, n]) => oficial(p, n, null, abrirOfi(p, 'Abrir'), solo(p, 'Que aparezca solo al conectar')))];
    c.replaceChildren(...[el('div', { class: 'flo-top' }, el('div', {}, el('h2', {}, 'Chat flotante'), el('p', { class: 'muted' }, 'Tu chat y tus regalos encima de todo, también del juego. Toca un mensaje para silenciar, bloquear o borrar. No se ve en tu live.')), el('button', { class: 'btn ' + (si ? 'soft' : 'primary'), onclick: abrir }, si ? 'Cerrar' : 'Abrir chat flotante')),
      FLO.fantasma ? el('p', { class: 'flo-aviso' }, 'Ahora los clics lo atraviesan. ', el('button', { class: 'btn tiny soft', onclick: () => flotante('fantasma', { on: false }) }, 'Volver a tocarlo')) : null,
      ...chats,
      el('details', { open: abierta || null }, el('summary', {}, 'Opciones y atajos'),
        el('div', { class: 'row wrap' }, tecla('keyVer', 'Enseñar o esconder'), tecla('keyFantasma', 'Dejar pasar los clics al juego')),
        el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: a.auto === true, onchange: e => pon({ auto: e.target.checked }) }), el('i'), 'Abrir el chat flotante solo al empezar mi live'),
        el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: a.privado !== false, onchange: e => pon({ privado: e.target.checked }) }), el('i'), 'Que no se vea en mi live ni en las capturas'),
        el('p', { class: 'muted small' }, 'Si no lo ves encima de un juego, pon ese juego en «ventana sin bordes»: en pantalla completa exclusiva Windows no deja poner nada delante. El fondo, el tamaño del texto y qué se muestra se cambian en el propio chat, con el botón de ajustes.'))].filter(Boolean));
  }
  const mirarFlo = async () => { FLO = await api('GET', '/api/flotante'); tarjeta(); };
  LTX.onState.push(() => mirarFlo().catch(() => {}));
  LTX.onMsg.push(m => { if (m.kind === 'sesionTiktok') toast('Sesión de TikTok iniciada. Tu chat aparecerá solo cuando empieces live.', 'ok'); });
  LTX.onMsg.push(m => { if (m.kind === 'flotante') { FLO = m; if (!document.activeElement?.classList.contains('hotkey')) tarjeta(); } });

  // ============ LIVES ============
  let vivos = null, falla = '', tmr = null;
  const juego = j => { const m = /^Roblox: (.+)$/.exec(j || ''); return m ? 'Roblox · ' + ((typeof LTRoblox === 'object' && LTRoblox.name(m[1])) || m[1]) : j || ''; };
  const total = v => v.redes.reduce((a, r) => a + (r.v || 0), 0);
  const limpio = v => ({ ...v, redes: (Array.isArray(v.redes) ? v.redes : []).filter(r => LINK[r.p] && /^[\w.\-]{2,40}$/.test(r.u || '')) });
  function verLive(v) {
    const d = el('dialog', { class: 'modal small', onclick: e => { if (e.target === d) d.close(); }, onclose: () => d.remove() },
      el('div', { class: 'modal-head' }, el('div', { class: 'lv-quien' }, cara({ nick: v.nombre }, 'grande'), el('div', {}, el('h2', {}, v.nombre), el('span', { class: 'muted' }, juego(v.juego) || 'En directo'))), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body' }, el('p', { class: 'muted' }, 'Elige dónde quieres verlo. Se abre en tu navegador.'),
        v.redes.map(r => el('button', { class: 'lv-red', onclick: () => open(LINK[r.p](r.u)) }, badge(r.p), el('div', {}, el('b', {}, PFN[r.p]), el('small', {}, '@' + r.u)),
          el('span', { class: 'lv-num' }, ico('ojo'), r.v != null ? fmt(r.v) : 'sin dato'), el('span', { class: 'lv-num' }, ico('reloj'), r.t ? dur(Date.now() - r.t) : '—'), el('span', { class: 'btn primary' }, 'Ver live', ico('fuera'))))));
    document.body.append(d); d.showModal();
  }
  function pintarLives() {
    const host = $('#livesGrid'); if (!host) return;
    const n = vivos?.length || 0; const c = $('#navLives'); c.textContent = n; c.classList.toggle('hidden', !n);
    if (falla) return host.replaceChildren(el('div', { class: 'card vacio' }, ico('lives'), el('h2', {}, 'No se pudo cargar la lista'), el('p', { class: 'muted' }, falla), el('button', { class: 'btn soft', onclick: traer }, 'Reintentar')));
    if (!vivos) return host.replaceChildren(el('p', { class: 'muted' }, 'Cargando…'));
    if (!n) return host.replaceChildren(el('div', { class: 'card vacio' }, ico('lives'), el('h2', {}, 'Ahora mismo no hay nadie transmitiendo'), el('p', { class: 'muted' }, 'Cuando alguien que usa LiveTok esté en directo, aparece aquí con el enlace a su live.')));
    host.replaceChildren(...vivos.map(v => { const t = Math.min(...v.redes.map(r => r.t).filter(Boolean), Infinity);
      return el('button', { class: 'lv-card', onclick: () => verLive(v) }, el('div', { class: 'lv-top' }, cara({ nick: v.nombre }, 'grande'), el('span', { class: 'lv-vivo' }, 'EN VIVO')),
        el('b', { class: 'lv-nombre' }, v.nombre), el('span', { class: 'lv-juego' }, juego(v.juego) || 'Charlando con su comunidad'),
        el('div', { class: 'lv-pie' }, el('span', { class: 'lv-num' }, ico('ojo'), fmt(total(v))), t < Infinity ? el('span', { class: 'lv-num' }, ico('reloj'), dur(Date.now() - t)) : null, el('span', { class: 'lv-pfs' }, v.redes.map(r => badge(r.p))))); }));
  }
  async function traer() { try { const r = await api('GET', '/api/lives'); vivos = (Array.isArray(r) ? r : []).map(limpio).filter(v => v.redes.length); falla = ''; } catch (e) { falla = navigator.onLine ? 'El servidor de LIVES no respondió. Prueba en un minuto.' : 'No hay conexión a internet.'; vivos = null; } pintarLives(); }
  // Tu permiso para aparecer.
  async function permiso() {
    const box = $('#livesYo'); if (!box) return;
    const a = await api('GET', '/api/account').catch(() => ({})), si = S.settings.privacidad?.lives === true;
    box.replaceChildren(el('div', {}, el('b', {}, si ? 'Apareces en LIVES cuando transmites' : 'No apareces en LIVES'), el('p', { class: 'muted small' }, si && !a.loggedIn ? 'Falta iniciar sesión: así nadie puede hacerse pasar por ti.' : 'Se muestra tu nombre de canal, tus enlaces, cuántos te ven y a qué juegas. Solo mientras estás en directo.')),
      si && !a.loggedIn ? el('button', { class: 'btn primary', onclick: () => go('account') }, 'Iniciar sesión') : null,
      el('button', { class: 'btn ' + (si ? 'ghost' : 'primary'), onclick: safe(async () => { S.settings.privacidad = await api('POST', '/api/privacidad', { lives: !si }); await permiso(); toast(si ? 'Ya no apareces en LIVES' : 'Listo: aparecerás cuando estés en directo', 'ok'); setTimeout(traer, 1500); }) }, si ? 'Dejar de aparecer' : 'Quiero aparecer'));
  }
  LTX.onView.lives = () => { pintarLives(); traer(); permiso(); clearInterval(tmr); tmr = setInterval(() => { if (!$('#view-lives').classList.contains('active')) return clearInterval(tmr); if (!document.hidden) traer(); }, 30000); };
  setTimeout(traer, 6000); setInterval(() => { if (!document.hidden) traer(); }, 300000);

  // ============ PANEL DEL CREADOR ============
  const haceTxt = s => s < 180 ? 'ahora' : s < 3600 ? `hace ${Math.round(s / 60)} min` : s < 86400 ? `hace ${Math.round(s / 3600)} h` : `hace ${Math.round(s / 86400)} d`;
  const reparto = (titulo, lista, f) => { const m = {}; for (const x of lista) { const k = f(x) || 'Nada en especial'; m[k] = (m[k] || 0) + 1; } const o = Object.entries(m).sort((a, b) => b[1] - a[1]).slice(0, 8), max = o[0]?.[1] || 1;
    return el('div', { class: 'card' }, el('h2', {}, titulo), o.length ? o.map(([k, n]) => el('div', { class: 'pn-bar' }, el('span', {}, k), el('i', { style: `--w:${n / max * 100}%` }), el('b', {}, n))) : el('p', { class: 'muted' }, 'Sin datos todavía.')); };
  let filtro = 'ahora', datos = null;
  function pintarPanel() {
    const d = datos, host = $('#panelBody'); if (!d) return;
    const lista = filtro === 'ahora' ? d.lista.filter(x => x.hace < 180) : filtro === 'hoy' ? d.lista.filter(x => x.hace < 86400) : d.lista;
    host.replaceChildren(
      el('div', { class: 'stats' }, [['ahora', 'Usándola ahora'], ['hoy', 'Hoy'], ['semana', 'Últimos 7 días'], ['mes', 'Últimos 30 días'], ['nuevos', 'Instalaciones nuevas (7 días)']].map(([k, t]) => el('div', { class: 'stat' }, el('b', {}, fmt(d[k])), el('span', {}, t)))),
      el('div', { class: 'grid-2' }, reparto('Qué están jugando', lista, x => juego(x.juego)), reparto('Qué preset usan', lista, x => x.preset)),
      el('div', { class: 'card' }, el('div', { class: 'card-head' }, el('h2', {}, 'Personas'), el('div', { class: 'seg' }, [['ahora', 'Ahora'], ['hoy', 'Hoy'], ['semana', '7 días']].map(([k, t]) => el('button', { class: k === filtro ? 'on' : '', onclick: () => { filtro = k; pintarPanel(); } }, t)))),
        lista.length ? el('div', { class: 'pn-tabla', role: 'table' }, el('div', { class: 'pn-h', role: 'row' }, ['Nombre', 'Preset', 'Jugando', 'En vivo en', 'Versión', 'Visto'].map(t => el('span', { role: 'columnheader' }, t))),
          lista.map(x => el('div', { role: 'row' }, el('b', {}, el('i', { class: 'dot-mini ' + (x.hace < 180 ? 'on' : '') }), x.nombre || 'Sin nombre'), el('span', {}, x.preset || '—'), el('span', {}, juego(x.juego) || '—'), el('span', {}, (Array.isArray(x.redes) ? x.redes : []).filter(p => PFN[p]).map(badge)), el('span', {}, x.version || '—'), el('span', { class: 'muted' }, haceTxt(x.hace))))) : el('p', { class: 'muted' }, 'Nadie en este rango.')));
  }
  LTX.onView.panel = safe(async () => { datos = await api('GET', '/api/panel'); if (!datos.ok) return go('home'); pintarPanel(); });
  // El apartado solo existe para la cuenta del creador: lo decide el servidor.
  const mirarPanel = () => api('GET', '/api/panel').then(d => { $('#nav [data-group="panel"]').classList.toggle('hidden', !d.ok); movePill(); }).catch(() => {});
  setTimeout(mirarPanel, 4000);
  LTX.onMsg.push(m => { if (m.kind === 'account') mirarPanel(); });
  setInterval(() => { if ($('#view-panel').classList.contains('active') && !document.hidden) LTX.onView.panel(); }, 30000);
})();