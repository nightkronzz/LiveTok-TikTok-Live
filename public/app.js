// LiveTok — interfaz. Todo texto que viene de TikTok o de archivos se pinta con textContent.
'use strict';
// Los huecos vacíos (cond ? x : null) no se pintan como «null» o «undefined».
for (const m of ['replaceChildren', 'append', 'prepend']) { const o = Element.prototype[m]; Element.prototype[m] = function (...a) { return o.apply(this, a.filter(x => x != null && x !== false)); }; }
const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];
let S = { rules: [], goals: [], gifts: [], settings: {}, presets: [], profiles: [], wheels: [], media: [], mc: {} };
// Ganchos para features.js: al abrir una vista y al recibir mensajes del servidor.
const LTX = { onView: {}, onMsg: [], onState: [] };

// ---------- utilidades ----------
const SIGNOS = { '✕': 'Quitar', '⟲': 'Reiniciar', '▶': 'Probar', '↑': 'Subir', '↓': 'Bajar' };
function el(tag, attrs = {}, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k === 'class') e.className = v;
    else if (k === 'style') e.style.cssText = v;
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (k === 'value') e.value = v;
    else e.setAttribute(k, v === true ? '' : v);
  }
  for (const k of kids.flat(Infinity)) if (k != null && k !== false) e.append(k instanceof Node ? k : document.createTextNode(String(k)));
  // Los botones de un solo signo dicen qué hacen al pasar el ratón.
  if (tag === 'button' && !e.title && SIGNOS[e.textContent]) e.title = SIGNOS[e.textContent];
  return e;
}
function toast(msg, type = '') {
  const t = el('div', { class: 'toast ' + type }, msg);
  $('#toasts').append(t);
  setTimeout(() => { t.classList.add('out'); setTimeout(() => t.remove(), 300); }, 4000);
}
window.LT_toast = toast;
async function api(method, url, body) {
  const r = await fetch(url, { method, headers: body !== undefined ? { 'content-type': 'application/json' } : {}, body: body !== undefined ? JSON.stringify(body) : undefined });
  const j = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(j.error || r.statusText);
  return j;
}
const safe = fn => async (...a) => { try { await fn(...a); } catch (e) { toast(e.message, 'err'); } };
const fmt = n => Number(n || 0).toLocaleString('es');
// Dirección para los overlays. Con el modo red, la IP de este PC + la clave (para pegar en OBS en el PC del juego), salvo que
// OBS esté en este mismo PC: entonces es la dirección interna, que no cambia nunca.
const panelLocal = ['localhost', '127.0.0.1'].includes(location.hostname);
const obsHere = () => panelLocal && (!S.lan?.enabled || localStorage.getItem('lt_obs_aqui') === '1');
function overlayBase() {
  const lan = S.lan;
  if (obsHere()) return `http://127.0.0.1:${location.port}`;
  return panelLocal && lan.ips?.length ? `http://${lan.ips[0]}:${lan.port}` : location.origin;
}
function withKey(url) { return S.lan?.enabled && !obsHere() ? url + (url.includes('?') ? '&' : '?') + 'key=' + encodeURIComponent(S.lan.token) : url; }
/** Botones para copiar una URL. La de LIVE Studio lleva un número nuevo cada vez que se copia: al pegarla, LIVE Studio carga el overlay de cero. */
const copiaUrl = (url, para) => navigator.clipboard.writeText(para === 'studio' ? url + (url.includes('?') ? '&' : '?') + 'r=' + Date.now().toString(36) : url)
  .then(() => toast(para === 'studio' ? 'URL copiada. Pégala en la fuente de TikTok LIVE Studio' : 'URL copiada. Pégala en la fuente de navegador de OBS', 'ok'));
const botonesUrl = (url, { obs = true, studio = true } = {}) => [
  obs ? el('button', { type: 'button', class: 'btn tiny soft', title: 'Para OBS, Streamlabs, Meld o Prism', onclick: () => copiaUrl(url, 'obs') }, 'URL para OBS') : null,
  studio ? el('button', { type: 'button', class: 'btn tiny soft', title: 'Si un overlay se queda en blanco, copia esta URL otra vez y pégala: siempre carga de cero', onclick: () => copiaUrl(url, 'studio') }, 'URL para LIVE Studio') : null];
function ask(title, text = '', value = '', { input = true, ok = 'Aceptar' } = {}) {
  const d = $('#promptDialog');
  $('#promptTitle').textContent = title; $('#promptText').textContent = text;
  $('#promptInput').value = value; $('#promptInput').classList.toggle('hidden', !input); $('#promptOk').textContent = ok;
  d.showModal(); if (input) setTimeout(() => $('#promptInput').select(), 50);
  return new Promise(res => d.addEventListener('close', () => res(d.returnValue === 'ok' ? (input ? $('#promptInput').value.trim() : true) : null), { once: true }));
}
const confirmBox = (title, text, ok = 'Confirmar') => ask(title, text, '', { input: false, ok });
// Efecto ripple en todos los botones.
document.addEventListener('pointerdown', e => {
  const b = e.target.closest('.btn'); if (!b) return;
  const r = b.getBoundingClientRect(), s = Math.max(r.width, r.height);
  const rip = el('span', { class: 'ripple', style: `width:${s}px;height:${s}px;left:${e.clientX - r.left - s / 2}px;top:${e.clientY - r.top - s / 2}px` });
  b.append(rip); setTimeout(() => rip.remove(), 600);
});
// Contadores animados.
const tweens = new WeakMap();
function tween(node, to) {
  const from = Number(node.dataset.v || 0); node.dataset.v = to;
  if (from === to) { node.textContent = fmt(to); return; }
  cancelAnimationFrame(tweens.get(node));
  const t0 = performance.now(), d = 600;
  const step = t => { const k = Math.min(1, (t - t0) / d), e = 1 - (1 - k) ** 3; node.textContent = fmt(Math.round(from + (to - from) * e)); if (k < 1) tweens.set(node, requestAnimationFrame(step)); };
  tweens.set(node, requestAnimationFrame(step));
  const card = node.closest('.stat'); if (card && to > from) { card.classList.remove('bump'); void card.offsetWidth; card.classList.add('bump'); }
}
// Busca un regalo por nombre (español o inglés) y, si se indica, por su precio (hay "Rosa" de 1 y de 10 monedas).
const giftByName = (name, coins) => {
  const n = String(name || '').toLowerCase();
  const m = g => g.name.toLowerCase() === n || (g.en || '').toLowerCase() === n || String(g.id) === n;
  return S.gifts.find(g => m(g) && (!coins || g.coins === coins)) || S.gifts.find(m);
};
function giftIcon(g, size = 34) {
  return g?.image ? el('img', { src: g.image, alt: '', loading: 'lazy', style: `width:${size}px;height:${size}px`, onerror: e => e.target.replaceWith(el('span', { class: 'gi' }, '🎁')) }) : el('span', { class: 'gi' }, '🎁');
}
// Regalos agrupados por nombre + precio (TikTok repite algunos con varios ids).
let groupCache = { src: null, list: [] };
function giftGroups() {
  if (groupCache.src === S.gifts) return groupCache.list;
  const m = new Map();
  for (const g of S.gifts) {
    const k = g.name.toLowerCase() + '|' + g.coins;
    if (!m.has(k)) m.set(k, { ...g, ids: [g.id] }); else m.get(k).ids.push(g.id);
  }
  const names = {};
  for (const g of m.values()) names[g.name.toLowerCase()] = (names[g.name.toLowerCase()] || 0) + 1;
  for (const g of m.values()) g.ambiguous = names[g.name.toLowerCase()] > 1;
  groupCache = { src: S.gifts, list: [...m.values()] };
  return groupCache.list;
}
const PRICE = [['all', 'Todos', () => true], ['1', '1 💰', c => c === 1], ['2-99', '2 – 99', c => c >= 2 && c < 100], ['100-999', '100 – 999', c => c >= 100 && c < 1000], ['1k-9k', '1.000 – 9.999', c => c >= 1000 && c < 10000], ['10k', '10.000+', c => c >= 10000]];
// Explorador de regalos reutilizable: buscador, filtro de precio, orden y rejilla.
function giftBrowser(host, { selected = () => null, onPick, anyOption = false }) {
  const st = { q: '', price: 'all', sort: 'asc' };
  const grid = el('div', { class: 'gift-grid' }), cnt = el('span', { class: 'cnt' });
  const search = el('input', { placeholder: 'Buscar regalo (español o inglés)…', oninput: e => { st.q = e.target.value.trim().toLowerCase(); draw(); } });
  const sort = el('select', { 'aria-label': 'Ordenar los regalos', onchange: e => { st.sort = e.target.value; draw(); } }, ['asc|Más baratos primero', 'desc|Más caros primero', 'name|Nombre A-Z'].map(o => { const [v, t] = o.split('|'); return el('option', { value: v }, t); }));
  const chips = el('div', { class: 'chips' }, PRICE.map(([k, t]) => el('button', { type: 'button', class: k === st.price ? 'on' : '', onclick: e => { st.price = k; chips.querySelectorAll('button').forEach(b => b.classList.toggle('on', b === e.currentTarget)); draw(); } }, t)));
  host.replaceChildren(el('div', { class: 'gift-tools' }, search, sort, cnt), chips, grid);
  function draw() {
    const f = PRICE.find(p => p[0] === st.price)[2], sel = selected();
    let list = giftGroups().filter(g => f(g.coins) && (!st.q || g.name.toLowerCase().includes(st.q) || (g.en || '').toLowerCase().includes(st.q)));
    list = [...list].sort(st.sort === 'name' ? (a, b) => a.name.localeCompare(b.name, 'es') : st.sort === 'desc' ? (a, b) => b.coins - a.coins : (a, b) => a.coins - b.coins);
    cnt.textContent = `${fmt(list.length)} de ${fmt(giftGroups().length)} regalos`;
    const isSel = g => sel && g.name.toLowerCase() === String(sel.gift || '').toLowerCase() && (!sel.coins || sel.coins === g.coins);
    grid.replaceChildren(
      ...(anyOption && !st.q ? [el('div', { class: 'gift-chip' + (sel && !sel.gift ? ' on' : ''), onclick: e => onPick(null, e) }, el('span', { class: 'gi' }, '✨'), el('span', {}, 'Cualquier regalo'))] : []),
      ...list.map((g, i) => el('div', { class: 'gift-chip' + (isSel(g) ? ' on' : '') + (g.coins >= 1000 ? ' big' : ''), style: i < 60 ? `animation-delay:${i * 8}ms` : 'animation:none', title: g.en && g.en !== g.name ? `${g.name} · ${g.en}` : g.name, onclick: e => onPick(g, e) },
        giftIcon(g, 46), el('span', {}, g.name), el('em', {}, '💰 ' + fmt(g.coins)), g.en && g.en.toLowerCase() !== g.name.toLowerCase() ? el('small', {}, g.en) : null)));
    if (!list.length) grid.append(el('p', { class: 'muted' }, 'No hay regalos con ese filtro.'));
  }
  draw();
  return { draw, focus: () => search.focus() };
}

// ---------- navegación ----------
function go(view) {
  $$('#nav button').forEach(b => b.classList.toggle('active', b.dataset.view === view));
  $$('.view').forEach(v => v.classList.toggle('active', v.id === 'view-' + view));
  movePill();
  $('#main').scrollTop = 0;
  if (view === 'community') loadPoints();
  if (view === 'minecraft') loadMc();
  if (view === 'overlays') renderOverlays();
  LTX.onView[view]?.();
  location.hash = view;
}
function movePill() {
  const a = $('#nav button.active'); if (!a) return;
  $('#navPill').style.transform = `translateY(${a.offsetTop}px)`;
  $('#navPill').style.height = a.offsetHeight + 'px';
}
$('#sideProfile').onclick = () => go('rules');
let pillT; window.addEventListener('resize', () => { movePill(); clearTimeout(pillT); pillT = setTimeout(movePill, 400); }); // otra vez cuando los botones ya tienen su tamaño nuevo
window.addEventListener('hashchange', () => { const v = location.hash.slice(1); if ($('#view-' + v) && !$('#view-' + v).classList.contains('active')) go(v); });

// ---------- estado ----------
async function loadState() {
  S = await api('GET', '/api/state');
  $('#appVersion').textContent = 'v' + S.version; $('#aboutVersion').textContent = 'v' + S.version;
  $('#username').value = S.settings.username || '';
  $('#conservar').value = S.settings.conservar || 'directo';
  setStatus(S.status);
  renderGifts(); renderStats(S.stats); renderProfiles(); renderRules(); renderPresets(); renderSettings();
  renderGoals(); renderWheels(); renderMedia(); renderMc(S.mc); setBedrock(S.bedrock); renderMcMode();
  $('#logs').replaceChildren(); S.logs.forEach(addLog);
  for (const fn of LTX.onState) await fn();
  go(location.hash.slice(1) || 'home');
}

const ESTADO = { conectando: 'Conectando…', reconectando: 'Se cortó. Volviendo a conectar…', esperando: 'Esperando a que empieces', error: 'Error de conexión', 'live terminado': 'Live terminado' };
function setStatus(st, extra = {}) {
  const on = st === 'conectado', wait = st === 'conectando' || st === 'reconectando', espera = st === 'esperando';
  $('#liveDot').className = 'pulse ' + (on ? 'on' : wait || espera ? 'wait' : st === 'error' ? 'err' : '');
  $('#liveText').textContent = on ? `En vivo · @${S.settings.username || ''}` : ESTADO[st] || 'Desconectado';
  $('#liveOrb').className = 'live-orb ' + (on ? 'on' : wait || espera ? 'wait' : '');
  $('#orbText').textContent = on ? 'EN VIVO' : espera ? 'EN ESPERA' : wait ? '· · ·' : 'OFFLINE';
  $('#heroTxt').textContent = espera ? 'Ahora no estás en directo. LiveTok se conecta solo en cuanto empieces.' : 'Inicia tu directo en TikTok, escribe tu usuario y pulsa Conectar.';
  $('#btnConnect').disabled = on || wait;
  if (extra.error) falloTikTok(extra.error);
}
// El mismo fallo llega por dos caminos (la respuesta y el aviso en vivo): se enseña una vez.
function falloTikTok(m) { if (falloTikTok.m === m && Date.now() - falloTikTok.t < 4000) return; falloTikTok.m = m; falloTikTok.t = Date.now(); toast('TikTok: ' + m, 'err'); }

// ---------- WebSocket ----------
function connectWS() {
  const ws = new WebSocket(`ws://${location.host}/ws`);
  ws.onmessage = m => {
    const d = JSON.parse(m.data);
    for (const fn of LTX.onMsg) try { fn(d); } catch (e) { console.error(e); }
    switch (d.kind) {
      case 'status': setStatus(d.status, d); break;
      case 'stats': renderStats(d.stats); renderTop(d.top); break;
      case 'log': addLog(d.entry); break;
      case 'gifts': S.gifts = d.gifts; if (d.updated) S.giftsUpdated = d.updated; renderGifts(); break;
      case 'fired': { const r = document.querySelector(`.rule[data-id="${CSS.escape(d.rule)}"]`); if (r) { r.classList.remove('flash'); void r.offsetWidth; r.classList.add('flash'); } (S.disparos ||= {})[d.rule] = d.total; const n = r?.querySelector('.salta'); if (n) n.textContent = saltos(d.rule); break; }
      case 'mcline': addMcLine(d.line); break;
      case 'mcstatus': renderMc(d.status); break;
      case 'mcprogress': renderProgress(d.progress); break;
      case 'bedrock': setBedrock(d.connected); break;
      case 'saltos': S.disparos = {}; $$('.rule .salta').forEach(n => { n.textContent = ''; }); break;
      case 'perfil': S.activeProfile = d.activeProfile; S.rules = d.rules; renderProfiles(); renderRules();
        // La regla que se estaba editando es del perfil anterior: al guardar se añade como nueva.
        if ($('#ruleDialog').open && editing >= 0) { editing = -1; toast('Cambió el perfil activo. Si guardas, la regla se añade a este.'); } break;
    }
  };
  ws.onclose = () => setTimeout(connectWS, 1500);
}

// ---------- inicio ----------
// Regalos más usados para el simulador (por nombre en inglés, que no cambia con el idioma); el resto está en "Más…".
const POPULAR = [['Rose', 1], ['TikTok', 1], ['GG', 1], ['Ice Cream Cone', 1], ['Finger Heart', 5], ['Rosa', 10], ['Perfume', 20], ['Doughnut', 30], ['Cap', 99], ['Hand Heart', 100], ['Corgi', 299], ['Money Gun', 500], ['Galaxy', 1000], ['Interstellar', 10000], ['Lion', 29999], ['TikTok Universe', 44999]];
let simGift = null;
function renderGifts() {
  const groups = giftGroups();
  const pop = POPULAR.map(([n, c]) => groups.find(g => (g.en.toLowerCase() === n.toLowerCase() || g.name.toLowerCase() === n.toLowerCase()) && g.coins === c)).filter(Boolean);
  const strip = pop.length >= 6 ? pop : groups.filter((g, i, a) => i === 0 || g.coins !== a[i - 1].coins).slice(0, 16);
  if (simGift) simGift = groups.find(g => g.name === simGift.name && g.coins === simGift.coins) || null;
  simGift ||= strip[0] || groups[0];
  if (simGift && !strip.includes(simGift)) strip.unshift(simGift);
  const chip = g => el('div', { class: 'gift-chip' + (g === simGift ? ' on' : ''), title: g.name, onclick: e => { simGift = g; $$('#simGifts .gift-chip').forEach(c => c.classList.remove('on')); e.currentTarget.classList.add('on'); } },
    giftIcon(g), el('span', {}, g.name.length > 11 ? g.name.slice(0, 10) + '…' : g.name), el('em', {}, '💰 ' + fmt(g.coins)));
  $('#simGifts').replaceChildren(...strip.map(chip), el('div', { class: 'gift-chip', title: 'Ver los ' + groups.length + ' regalos', onclick: () => go('gifts') }, el('span', { class: 'gi' }, '➕'), el('span', {}, 'Más…'), el('em', {}, fmt(groups.length))));
  renderGiftCatalog();
}
// Las estadísticas y los eventos se pintan en vivo.js (En directo).
function renderStats(st) { if (st) { S.stats = st; LTX.stats?.(st); } }
function renderTop(top = []) {
  $('#homeTop').replaceChildren(...(top.length ? top.slice(0, 10).map((t, i) => el('div', { style: `animation-delay:${i * 40}ms` }, el('span', { class: 'n' }, i + 1), el('span', { class: 'name' }, t.nick), el('span', { class: 'v' }, '💰 ' + fmt(t.coins))))
    : [el('div', { class: 'empty' }, el('span', { class: 'big' }, '💎'), 'Aún no hay regalos en esta sesión')]));
}
function addLog(entry) {
  $('#logs').prepend(el('div', {}, el('span', { class: 'time' }, new Date(entry.t).toLocaleTimeString()), el('span', {}, entry.text)));
  while ($('#logs').children.length > 200) $('#logs').lastChild.remove();
}
$('#btnConnect').onclick = async () => {
  setStatus('conectando');
  try {
    const r = await api('POST', '/api/connect', { username: $('#username').value }); S.settings.username = $('#username').value.trim().replace(/^@/, '');
    if (r?.esperando) return setStatus('esperando');
    setStatus('conectado'); toast('¡Conectado al live! 🎉', 'ok');
  } catch (e) { setStatus('error'); falloTikTok(e.message); }
};
$('#username').addEventListener('keydown', e => { if (e.key === 'Enter') $('#btnConnect').click(); });
$('#btnDisconnect').onclick = safe(() => api('POST', '/api/disconnect'));
$('#btnResetSession').onclick = safe(async () => { if ($('#conservar').value !== 'siempre' || await confirmBox('Empezar de cero', 'Los tops y los contadores guardados se ponen a cero.', 'Empezar de cero')) await api('POST', '/api/session/reset'); });
const AYUDA_GUARDA = { directo: 'Puedes cerrar LiveTok: los tops siguen y se reinician en tu próximo directo.', siempre: 'Los tops siguen de un directo a otro hasta que pulses «Empezar de cero».', nunca: 'Los tops se reinician al cerrar LiveTok o al conectar.' };
$('#conservar').onchange = safe(async e => { S.settings = await api('PUT', '/api/settings', { conservar: e.target.value }); toast(AYUDA_GUARDA[e.target.value], 'ok'); });
$('#btnClearQueue').onclick = safe(async () => { const r = await api('POST', '/api/queue/clear'); toast(`Cola vaciada (${r.cleared} acciones)`); });
$$('[data-step]').forEach(b => b.onclick = () => { const i = $('#simCount'); i.value = Math.max(1, Number(i.value) + Number(b.dataset.step)); });
const sim = body => api('POST', '/api/simulate', { nick: $('#simNick').value || undefined, ...body });
$('#btnSimGift').onclick = safe(() => sim({ type: 'gift', gift: simGift?.ids[0], count: $('#simCount').value }));
$$('[data-sim]').forEach(b => b.onclick = safe(() => sim({ type: b.dataset.sim, likes: 100, viewers: 50 + Math.floor(Math.random() * 400), comment: $('#simComment').value })));
$('#simComment').addEventListener('keydown', e => { if (e.key === 'Enter') $('[data-sim="chat"]').click(); });

// ---------- perfiles ----------
function renderProfiles() {
  $('#profileChips').replaceChildren(...S.profiles.map(p => el('button', { class: 'pchip' + (p.id === S.activeProfile ? ' on' : ''), onclick: safe(async () => {
    const r = await api('POST', `/api/profiles/${p.id}/activate`); S.activeProfile = r.activeProfile; S.rules = r.rules; renderProfiles(); renderRules(); toast(`Perfil activo: ${p.name}`);
  }) }, el('i', { style: `background:${p.color}` }), p.name, el('small', {}, p.count))));
  const a = S.profiles.find(p => p.id === S.activeProfile);
  $('#sideProfile').replaceChildren(el('i', { style: `background:${a?.color}` }), el('span', {}, 'Perfil'), el('b', {}, a?.name || ''));
}
const applyProfiles = r => { if (r.profiles) S.profiles = r.profiles; if (r.activeProfile) S.activeProfile = r.activeProfile; if (r.rules) S.rules = r.rules; renderProfiles(); renderRules(); };
$('#btnNewProfile').onclick = safe(async () => { const n = await ask('Nuevo perfil', 'Un perfil es un conjunto de reglas. Puedes tener uno por juego.', 'Mi perfil'); if (n) applyProfiles(await api('POST', '/api/profiles', { name: n })); });
$('#btnDupProfile').onclick = safe(async () => { const a = S.profiles.find(p => p.id === S.activeProfile); const n = await ask('Duplicar perfil', '', a.name + ' (copia)'); if (n) applyProfiles(await api('POST', '/api/profiles', { name: n, copyFrom: a.id, color: a.color })); });
$('#btnRenameProfile').onclick = safe(async () => { const a = S.profiles.find(p => p.id === S.activeProfile); const n = await ask('Renombrar perfil', '', a.name); if (n) { S.profiles = await api('PUT', `/api/profiles/${a.id}`, { name: n }); renderProfiles(); } });
$('#btnDeleteProfile').onclick = safe(async () => { const a = S.profiles.find(p => p.id === S.activeProfile); if (await confirmBox('¿Eliminar el perfil?', `Se borrarán «${a.name}» y sus ${a.count} reglas.`, 'Eliminar')) applyProfiles(await api('DELETE', `/api/profiles/${a.id}`)); });

// ---------- reglas ----------
const TRIG = { gift: ['🎁', 'Regalo'], like: ['❤', 'Likes'], follow: ['💜', 'Seguidor'], share: ['🔁', 'Compartir'], chat: ['💬', 'Comando'], join: ['👋', 'Entrada'], subscribe: ['⭐', 'Suscripción'], hito: ['🎯', 'Al llegar a una cifra'], suma: ['💰', 'Suma de regalos'], live: ['🎬', 'Empieza o termina el live'], tecla: ['⌨', 'Una tecla'] };
const METRICA = { likes: 'likes', coins: 'monedas', gifts: 'regalos', follows: 'seguidores nuevos', shares: 'compartidos', chats: 'mensajes', subs: 'suscripciones', viewers: 'espectadores a la vez', minutos: 'minutos de live' };
const ACT = {
  alert: ['🔔', 'Alerta'], effect: ['🎉', 'Efecto'], sound: ['🔊', 'Sonido'], media: ['🖼', 'Imagen / video / jumpscare'], tts: ['🗣', 'Texto a voz'],
  minecraft: ['⛏', 'Minecraft'], roblox: ['🟥', 'Roblox'], keys: ['⌨', 'Teclas'], wheel: ['🎡', 'Girar ruleta'], obs: ['🎬', 'OBS'], points: ['🏆', 'Puntos'], webhook: ['🌐', 'Webhook'], wait: ['⏱', 'Esperar'],
  goal: ['🎯', 'Controlar meta'], timer: ['⏳', 'Temporizador'], drop: ['🪂', 'Lluvia de puntos'], chat: ['💬', 'Mensaje del bot'], streamerbot: ['🤖', 'Streamer.bot'], rule: ['🔗', 'Ejecutar otra regla'], battle: ['⚔', 'Batalla de regalos']
};
let ruleFilter = 'all';
function describeTrigger(t, r) {
  const bits = [];
  if (t.type === 'gift') bits.push(t.gift ? (giftByName(t.gift, t.giftCoins)?.name || t.gift) + (t.giftCoins ? ` (${fmt(t.giftCoins)} 💰)` : '') : 'Cualquier regalo', t.minCoins ? `≥ ${fmt(t.minCoins)} 💰` : '', t.maxCoins ? `≤ ${fmt(t.maxCoins)} 💰` : '', r.minQuantity > 1 ? `×${r.minQuantity}+` : '');
  else if (t.type === 'like') bits.push(`cada ${fmt(t.likes || 1)} likes`);
  else if (t.type === 'chat') bits.push(t.command || 'cualquier mensaje');
  else if (t.type === 'redeem') bits.push('🎟 ' + (t.reward || 'cualquier recompensa'));
  else if (t.type === 'raid') bits.push('🚀 raid' + (t.minViewers ? ` ≥ ${t.minViewers}` : ''));
  else if (t.type === 'hito') bits.push(`${t.repite ? 'cada' : 'al llegar a'} ${fmt(t.valor)} ${METRICA[t.metrica] || ''}`);
  else if (t.type === 'suma') bits.push(`${t.repite === false ? 'cuando alguien suma' : 'cada vez que alguien suma'} ${fmt(t.monedas)} monedas`);
  else if (t.type === 'tecla') bits.push(t.tecla ? 'al pulsar ' + t.tecla : 'falta elegir la tecla');
  else if (t.type === 'live') bits.push(t.momento === 'acaba' ? 'al terminar el live' : 'al empezar el live');
  else bits.push(TRIG[t.type]?.[1] || t.type);
  if (t.platform) bits.unshift({ tiktok: 'Solo TikTok', kick: 'Solo Kick', twitch: 'Solo Twitch' }[t.platform] || t.platform);
  if (r.cooldown) bits.push(`⏳${r.cooldown}s`); if (r.userCooldown) bits.push(`👤${r.userCooldown}s`); if (r.oncePerUser) bits.push('1×/usuario'); if (r.chance) bits.push(r.chance + ' % de las veces'); if (r.fallback) bits.push('comodín');
  return bits.filter(Boolean).join(' · ');
}
const NOMBRE_EFECTO = { confetti: 'Confeti', rain: 'Lluvia del regalo', hearts: 'Corazones', fireworks: 'Fuegos artificiales', shake: 'Temblor de pantalla' };
function describeAction(a) {
  const d = { alert: a.text, minecraft: (a.command || '').split('\n')[0], keys: a.keys, tts: a.text, sound: a.file, effect: NOMBRE_EFECTO[a.effect] || a.effect, points: a.amount, webhook: a.url, wait: (a.ms || 500) + ' ms',
    roblox: typeof LTRoblox === 'object' ? LTRoblox.describe(a) : a.accion, media: a.url, wheel: (S.wheels.find(w => w.id === a.wheel) || {}).name, obs: a.op === 'scene' ? 'escena ' + a.scene : `fuente ${a.source}` }[a.type] ?? LTX.describe?.[a.type]?.(a);
  return el('span', { class: 'achip', title: d || '' }, (ACT[a.type]?.[0] || '') + ' ', el('b', {}, ACT[a.type]?.[1] || a.type), d ? ': ' + d : '', a.repeat > 1 ? ` ×${a.repeat}` : '');
}
const saltos = id => { const n = S.disparos?.[id]; return n ? `${fmt(n)} ${n === 1 ? 'vez' : 'veces'} en este live` : ''; };
function renderRules() {
  $('#navRuleCount').textContent = S.rules.length;
  const q = $('#ruleSearch').value.toLowerCase();
  const list = S.rules.map((r, i) => [r, i]).filter(([r]) => (ruleFilter === 'all' || (ruleFilter === 'otras' ? !['gift', 'like', 'follow', 'chat'].includes(r.trigger?.type) : r.trigger?.type === ruleFilter)) && (!q || r.name.toLowerCase().includes(q)));
  if (!list.length) return $('#rulesList').replaceChildren(el('div', { class: 'card empty' }, el('span', { class: 'big' }, '⚡'), S.rules.length ? 'Ninguna regla coincide' : 'No hay reglas. Crea una o elige un preset en Juegos → Listos para usar.'));
  $('#rulesList').replaceChildren(...list.map(([r, i], n) => {
    const g = r.trigger?.type === 'gift' && giftByName(r.trigger.gift, r.trigger.giftCoins);
    const toggle = el('label', { class: 'switch', title: 'Activar/desactivar' }, el('input', { type: 'checkbox', checked: r.enabled, onchange: safe(async e => { r.enabled = e.target.checked; await saveRules(); }) }), el('i'));
    return el('div', { class: 'rule' + (r.enabled ? '' : ' off'), 'data-id': r.id, style: `animation-delay:${Math.min(n, 12) * 25}ms` },
      toggle,
      el('div', { class: 'ico' }, g?.image ? el('img', { src: g.image }) : (TRIG[r.trigger?.type]?.[0] || '⚡')),
      el('div', { class: 'when' }, el('b', {}, r.name), el('small', {}, describeTrigger(r.trigger || {}, r)), el('small', { class: 'salta' }, saltos(r.id))),
      el('div', { class: 'what' }, (r.actions || []).map(describeAction)),
      el('div', { class: 'acts' },
        el('button', { class: 'btn tiny soft', onclick: safe(() => testRule(r)) }, '▶ Probar'),
        el('button', { class: 'btn tiny ghost', onclick: () => openRule(i) }, 'Editar')));
  }));
}
$('#ruleSearch').oninput = renderRules;
$$('#ruleFilter button').forEach(b => b.onclick = () => { ruleFilter = b.dataset.f; $$('#ruleFilter button').forEach(x => x.classList.toggle('on', x === b)); renderRules(); });
async function saveRules() { S.rules = await api('PUT', '/api/rules', S.rules); const p = S.profiles.find(x => x.id === S.activeProfile); if (p) p.count = S.rules.length; renderRules(); renderProfiles(); }
async function testRule(r) {
  const t = r.trigger || {};
  if (['hito', 'suma', 'live', 'tecla'].includes(t.type)) { await api('POST', `/api/regla/${r.id}/prueba`); return toast('Regla probada'); }
  const g = t.gift ? giftByName(t.gift, t.giftCoins) : S.gifts.find(x => x.coins >= (t.minCoins || 0));
  await api('POST', '/api/simulate', { type: t.type, nick: 'Tester', gift: g?.id ?? t.gift, count: Math.max(1, r.minQuantity || 1), likes: t.likes || 1, comment: (t.command || 'hola') + ' prueba' });
  toast('Evento de prueba enviado');
}
$('#btnNewRule').onclick = () => openRule(-1);

// --- editor ---
let editing = -1, draft = null;
// La alerta con la que empieza una regla nueva dice lo que pasó: [título, texto, imagen, estilo].
const ALERTA_DE = { gift: ['{nick}', 'envió {count}× {gift}', 'gift', 'gift'], like: ['{nick}', 'dio {likes} likes', '', 'default'], follow: ['{nick}', 'te empezó a seguir', '', 'follow'], share: ['{nick}', 'compartió el live', '', 'share'], chat: ['{nick}', '{comment}', '', 'default'],
  join: ['{nick}', 'entró al live', '', 'info'], subscribe: ['{nick}', 'se suscribió', '', 'follow'], redeem: ['{nick}', 'canjeó {reward}', '', 'default'], raid: ['{nick}', 'llegó con {viewers} personas', '', 'share'], hito: ['¡{valor}!', 'Gracias a todos', '', 'default'],
  suma: ['{nick}', 'ya lleva {total} monedas', '', 'gift'], live: ['¡Empezamos!', 'Gracias por venir', '', 'info'], tecla: ['¡Atención!', '', '', 'info'] };
const alertaDe = t => { const [title, text, image, style] = ALERTA_DE[t] || ALERTA_DE.gift; return { type: 'alert', title, text, image, duration: 4, style }; };
const F = () => $('#ruleForm').elements;
function openRule(i) {
  editing = i;
  draft = i >= 0 ? structuredClone(S.rules[i]) : { name: 'Nueva regla', enabled: true, cooldown: 0, perUnit: true, trigger: { type: 'gift', gift: 'Rose' }, actions: [alertaDe('gift')] };
  const f = F(), t = draft.trigger;
  $('#ruleDialogTitle').textContent = i >= 0 ? 'Editar regla' : 'Nueva regla';
  f.name.value = draft.name; f.minCoins.value = t.minCoins || ''; f.minQuantity.value = draft.minQuantity || ''; f.likes.value = t.likes || 100; f.command.value = t.command || '';
  f.maxCoins.value = t.maxCoins || ''; f.metrica.value = t.metrica || 'likes'; f.valor.value = t.valor || 1000; f.repite.checked = t.repite !== false; f.monedas.value = t.monedas || 100; f.sumaRepite.checked = t.repite !== false; f.momento.value = t.momento || 'empieza'; $('#reglaTecla').replaceChildren(hotkeyInput(draft.trigger, 'tecla'));
  const w = draft.who || { mode: 'all' };
  f.whoMode.value = w.mode || 'all'; f.whoLevel.value = w.minLevel || ''; f.whoTop.value = w.topGifters || ''; f.whoList.value = (w.list || []).join(', '); f.cost.value = draft.cost || '';
  syncWho();
  f.chance.value = draft.chance || ''; f.cooldown.value = draft.cooldown || 0; f.userCooldown.value = draft.userCooldown || 0; f.perUnit.checked = !!draft.perUnit; f.oncePerUser.checked = !!draft.oncePerUser; f.fallback.checked = !!draft.fallback;f.enabled.checked = draft.enabled !== false;
  setTrigger(t.type); renderGiftSelect(); renderActions(); renderActionAdd();
  $('#btnDeleteRule').style.visibility = i >= 0 ? 'visible' : 'hidden'; $('#btnDupRule').hidden = i < 0;
  $('#ruleDialog').showModal();
}
function syncWho() { const m = F().whoMode.value; $$('#ruleForm [data-who]').forEach(d => d.style.display = d.dataset.who === m ? '' : 'none'); }
$('#ruleForm').elements.whoMode.addEventListener('change', syncWho);
function setTrigger(t) {
  F().ttype.value = t; draft.trigger.type = t;
  $$('#triggerPick button').forEach(b => b.classList.toggle('on', b.dataset.t === t));
  $$('#ruleForm [data-for]').forEach(d => d.style.display = d.dataset.for === t ? '' : 'none');
}
$('#triggerPick').onclick = e => {
  const b = e.target.closest('button'); if (!b) return;
  const a = draft.actions[0], b0 = alertaDe(draft.trigger.type), igual = editing < 0 && draft.actions.length === 1 && a.type === 'alert' && !a.sound && ['title', 'text', 'image', 'style', 'duration'].every(k => a[k] === b0[k]);
  setTrigger(b.dataset.t); if (igual) { draft.actions = [alertaDe(b.dataset.t)]; renderActions(); }
};
function renderGiftSelect() {
  const t = draft.trigger, g = giftByName(t.gift, t.giftCoins);
  $('#giftSelect').replaceChildren(t.gift ? giftIcon(g, 26) : el('span', {}, '✨'), el('span', {}, g?.name || t.gift || 'Cualquier regalo'), g ? el('span', { class: 'muted' }, ` · 💰 ${fmt(g.coins)}`) : null);
}
let picker = null;
$('#giftSelect').onclick = () => {
  picker = giftBrowser($('#giftPicker'), {
    anyOption: true,
    selected: () => ({ gift: draft.trigger.gift, coins: draft.trigger.giftCoins }),
    onPick: g => {
      draft.trigger.gift = g ? g.name : '';
      // Si existe otro regalo con el mismo nombre y distinto precio (p. ej. Rosa 1 y Rosa 10), se fija el precio.
      if (g?.ambiguous) draft.trigger.giftCoins = g.coins; else delete draft.trigger.giftCoins;
      renderGiftSelect(); $('#giftDialog').close();
    }
  });
  $('#giftDialog').showModal(); picker.focus();
};
$('#giftDialogClose').onclick = () => $('#giftDialog').close();

// ---------- catálogo de regalos ----------
let catalogView = null;
function closeGiftPop() { document.querySelector('.gift-pop')?.remove(); }
document.addEventListener('pointerdown', e => { if (!e.target.closest('.gift-pop, #giftCatalog .gift-chip')) closeGiftPop(); });
function renderGiftCatalog() {
  $('#navGiftCount').textContent = fmt(giftGroups().length);
  if (S.giftsUpdated) $('#giftCatalogInfo').textContent = `Catálogo completo de TikTok LIVE · ${fmt(giftGroups().length)} regalos · actualizado ${new Date(S.giftsUpdated).toLocaleDateString()}. Toca uno para crear una regla o simularlo.`;
  if (!catalogView) catalogView = giftBrowser($('#giftCatalog'), { onPick: (g, e) => giftPop(g, e.currentTarget) });
  else catalogView.draw();
}
function giftPop(g, anchor) {
  closeGiftPop();
  const r = anchor.getBoundingClientRect();
  const pop = el('div', { class: 'gift-pop' },
    el('div', { class: 'row', style: 'margin:0;gap:10px' }, giftIcon(g, 40), el('div', {}, el('b', {}, g.name), el('div', { class: 'muted' }, `💰 ${fmt(g.coins)} monedas${g.en && g.en !== g.name ? ' · ' + g.en : ''}`), g.combo ? el('div', { class: 'muted' }, 'Se puede enviar en racha') : null)),
    el('button', { class: 'btn primary', onclick: () => { closeGiftPop(); newRuleForGift(g); } }, '⚡ Crear regla con este regalo'),
    el('button', { class: 'btn soft', onclick: async () => { closeGiftPop(); await api('POST', '/api/simulate', { type: 'gift', gift: g.ids[0], count: 1 }); toast(`🎁 Simulado: ${g.name}`); } }, '🎁 Simular este regalo'),
    el('button', { class: 'btn ghost', onclick: () => { closeGiftPop(); simGift = g; renderGifts(); go('home'); } }, '🧪 Usar en el simulador'));
  document.body.append(pop);
  const w = pop.offsetWidth, h = pop.offsetHeight;
  pop.style.left = Math.max(8, Math.min(innerWidth - w - 8, r.left + r.width / 2 - w / 2)) + 'px';
  pop.style.top = (r.bottom + h + 8 < innerHeight ? r.bottom + 6 : Math.max(8, r.top - h - 6)) + 'px';
}
function newRuleForGift(g) {
  go('rules'); openRule(-1);
  draft.name = `${g.name} (${fmt(g.coins)} 💰)`; F().name.value = draft.name;
  draft.trigger.gift = g.name;
  if (g.ambiguous) draft.trigger.giftCoins = g.coins; else delete draft.trigger.giftCoins;
  renderGiftSelect();
}
$('#btnGiftRefresh').onclick = async e => {
  const b = e.currentTarget; b.disabled = true; b.textContent = '⟳ Actualizando…';
  try { const r = await api('POST', '/api/gifts/refresh'); toast(`🎁 Catálogo actualizado: ${fmt(r.count)} regalos`); }
  catch (err) { toast('No se pudo actualizar: ' + err.message, 'err'); }
  finally { b.disabled = false; b.textContent = '⟳ Actualizar desde TikTok'; }
};

const opts = list => list.map(o => Array.isArray(o) ? o : [o, o]);
const CAMPOS = {}; // campos con su propio control: { tipo: (acción, clave, etiqueta, clase) => elemento }
const FIELDS = {
  alert: [['title', 'Título', 'text'], ['text', 'Texto', 'text'], ['image', 'Imagen', 'select', () => opts([['gift', 'Imagen del regalo'], ['', 'Avatar del usuario'], ...S.media.filter(m => /\.(png|jpe?g|gif|webp)$/i.test(m)).map(m => ['/media/' + m, m])])],
    ['sound', 'Sonido', 'select', () => opts([['', '(ninguno)'], ...S.media.filter(m => /\.(mp3|wav|ogg)$/i.test(m)).map(m => [m, m])])], ['duration', 'Duración (s)', 'number'],
    ['style', 'Estilo', 'select', () => opts([['default', 'Morado'], ['gift', 'Regalo'], ['follow', 'Seguidor'], ['share', 'Compartir'], ['danger', 'Peligro'], ['info', 'Info']])], ['wait', 'Esperar a que termine', 'checkbox']],
  effect: [['effect', 'Efecto', 'select', () => opts([['confetti', 'Confeti'], ['rain', 'Lluvia del regalo'], ['hearts', 'Corazones'], ['fireworks', 'Fuegos artificiales'], ['shake', 'Temblor de pantalla']])], ['amount', 'Intensidad (1-10)', 'number']],
  sound: [['file', 'Sonido', 'select', () => opts([['', '(elige un archivo)'], ...S.media.filter(m => /\.(mp3|wav|ogg)$/i.test(m)).map(m => [m, m])])], ['volume', 'Volumen (0-1)', 'number']],
  media: [['url', 'Archivo', 'select', () => opts([['jumpscare', '💀 Jumpscare (calavera; elige un sonido abajo)'], ...S.media.filter(m => !/\.(mp3|wav|ogg)$/i.test(m)).map(m => ['/media/' + m, m])])], ['sound', 'Sonido (opcional)', 'select', () => opts([['', '(ninguno)'], ...S.media.filter(m => /\.(mp3|wav|ogg)$/i.test(m)).map(m => [m, m])])], ['duration', 'Duración (s)', 'number'], ['volume', 'Volumen (0-1)', 'number'], ['fullscreen', 'Pantalla completa', 'checkbox'], ['wait', 'Esperar a que termine', 'checkbox']],
  tts: [['text', 'Texto a leer', 'text', null, 'wide'], ['voice', 'Voz (vacío = la del chat)', 'voice']],
  minecraft: [['command', 'Comandos (uno por línea, sin /)', 'textarea', null, 'wide'], ['repeat', 'Repetir', 'number'], ['delayMs', 'Pausa entre repeticiones (ms)', 'number']],
  keys: [['keys', 'Teclas (space, w, ctrl+s, f5…)', 'text'], ['holdMs', 'Mantener (ms)', 'number'], ['delayMs', 'Pausa después (ms)', 'number']],
  wheel: [['wheel', 'Ruleta', 'select', () => S.wheels.map(w => [w.id, w.name])], ['spinSeconds', 'Segundos de giro', 'number']],
  obs: [['op', 'Acción', 'select', () => opts([['scene', 'Cambiar de escena'], ['source', 'Mostrar/ocultar fuente']])], ['scene', 'Escena', 'text'], ['source', 'Fuente (solo para mostrar/ocultar)', 'text'], ['visible', 'Visibilidad', 'select', () => opts([['toggle', 'Alternar'], ['true', 'Mostrar'], ['false', 'Ocultar']])]],
  points: [['amount', 'Puntos (pueden ser negativos)', 'number']],
  webhook: [['url', 'URL', 'text', null, 'wide'], ['tag', 'Etiqueta', 'text']],
  wait: [['ms', 'Milisegundos', 'number']],
  goal: [['goal', 'Meta', 'select', () => [...(FX?.customGoals || []).map(g => [g.id, g.label]), ...(FX?.counters || []).map(g => [g.id, '🎁 ' + g.label])]], ['op', 'Operación', 'select', () => opts([['add', 'Sumar'], ['sub', 'Restar'], ['set', 'Fijar valor'], ['reset', 'Reiniciar']])], ['amount', 'Cantidad', 'number'], ['useCount', 'Multiplicar por la cantidad del regalo', 'checkbox']],
  timer: [['op', 'Operación', 'select', () => opts([['add', 'Sumar segundos (negativo resta)'], ['start', 'Iniciar'], ['pause', 'Pausar'], ['toggle', 'Iniciar/pausar'], ['reset', 'Reiniciar'], ['set', 'Fijar segundos']])], ['seconds', 'Segundos (3600 = 1 hora)', 'number'], ['per', 'Multiplicar', 'select', () => opts([['', 'No: siempre esos segundos'], ['coin', 'Por cada moneda del regalo'], ['viewer', 'Por cada espectador de la raid'], ['count', 'Por cada sub regalada']])]],
  drop: [['count', 'Cuántos premios', 'number'], ['value', 'Puntos de cada uno', 'number'], ['timeout', 'Duración (s)', 'number']],
  chat: [['text', 'Mensaje (sale en los overlays «Chat» y «Respuestas a comandos», y en el chat de la plataforma si vinculaste tu cuenta en Comandos)', 'text', null, 'wide']],
  streamerbot: [['action', 'Nombre o id de la acción de Streamer.bot', 'text', null, 'wide']],
  rule: [['rule', 'Regla', 'select', () => (FX_RULES || []).map(r => [r.id, (r.profile ? r.profile + ' › ' : '') + r.name])]],
  battle: [['op', 'Operación', 'select', () => opts([['start', 'Empezar batalla'], ['stop', 'Terminar batalla'], ['reset', 'Reiniciar']])], ['seconds', 'Duración (s)', 'number']]
};
// Pantalla del overlay (1-8) para las acciones visuales.
for (const k of ['alert', 'effect', 'media', 'wheel', 'sound']) FIELDS[k].push(['screen', 'Pantalla del overlay', 'select', () => [1, 2, 3, 4, 5, 6, 7, 8].map(n => [String(n), 'Pantalla ' + n])]);
const DEFAULTS = {
  alert: { title: '{nick}', text: 'envió {gift}', image: 'gift', duration: 4, style: 'default' }, effect: { effect: 'confetti', amount: 3 }, sound: { file: '', volume: 1 },
  media: { url: 'jumpscare', duration: 2, fullscreen: true }, tts: { text: '{nick} dice {args}' }, minecraft: { command: 'execute at {player} run summon zombie ~2 ~ ~', repeat: 1 },
  keys: { keys: 'space', holdMs: 80 }, wheel: { wheel: 'ruleta', spinSeconds: 5 }, obs: { op: 'scene', scene: '' }, points: { amount: 10 }, webhook: { url: 'http://localhost:8080/' }, wait: { ms: 1000 },
  goal: { goal: 'c1', op: 'add', amount: 1 }, timer: { op: 'add', seconds: 30 }, drop: { count: 10, value: 10, timeout: 60 }, chat: { text: '¡Gracias {nick} por {gift}!' }, streamerbot: { action: '' }, rule: { rule: '' }, battle: { op: 'start', seconds: 180 }
};
function renderActionAdd() {
  // Las más usadas a la vista; el resto, con un botón.
  const box = $('#actionAdd'), usual = ['alert', 'sound', 'tts', 'media', 'effect', 'minecraft', 'roblox', 'keys', 'keypress', 'wheel'], n = k => { const i = usual.indexOf(k); return i < 0 ? 99 : i; };
  box.classList.remove('todas');
  box.replaceChildren(...Object.entries(ACT).sort((a, b) => n(a[0]) - n(b[0])).map(([k, [ic, l]]) => el('button', { type: 'button', class: 'btn tiny soft' + (n(k) === 99 ? ' otra' : ''), onclick: () => { draft.actions.push({ type: k, ...structuredClone(DEFAULTS[k]) }); renderActions(); } }, ic + ' ' + l)), el('button', { type: 'button', class: 'btn tiny ghost ver-todas', onclick: () => box.classList.add('todas') }, 'Ver todas'));
}
function renderActions() {
  $('#actionsList').replaceChildren(...draft.actions.map((a, i) => {
    const fields = (FIELDS[a.type] || []).map(([k, label, type, list, cls]) => {
      const set = v => { a[k] = type === 'number' ? (v === '' ? undefined : Number(v)) : v; };
      if (type === 'voice') { if (typeof loadAllVoices === 'function' && !ALLV) loadAllVoices().then(() => renderActions()); return el('label', { class: 'field ' + (cls || '') }, label, typeof voicePicker === 'function' ? voicePicker(a, k, { blank: '(la del chat)' }) : el('input', { value: a[k] ?? '', oninput: e => set(e.target.value) })); }
      if (CAMPOS[type]) return CAMPOS[type](a, k, label, cls);
      if (type === 'checkbox') return el('label', { class: 'switch ' + (cls || '') }, el('input', { type: 'checkbox', checked: !!a[k], onchange: e => { a[k] = e.target.checked; } }), el('i'), label);
      let input;
      if (type === 'select') { const l = list(); if (a[k] === undefined && l[0]) a[k] = l[0][0]; input = el('select', { onchange: e => set(e.target.value) }, l.map(([v, t]) => el('option', { value: v, selected: String(a[k] ?? '') === String(v) }, t))); }
      else if (type === 'textarea') input = el('textarea', { oninput: e => set(e.target.value), value: a[k] ?? '' });
      else input = el('input', { type, oninput: e => set(e.target.value), value: a[k] ?? '' });
      if ((k === 'file' && a.type === 'sound') || (k === 'sound' && a.type === 'media')) return el('label', { class: 'field ' + (cls || '') }, label, el('div', { class: 'row', style: 'margin:0;flex-wrap:nowrap' }, input, el('button', { type: 'button', class: 'btn tiny soft', title: 'Buscar en internet', onclick: () => openSoundSearch(file => { a[k] = file; renderActions(); }, a.type === 'media' ? 'grito' : '') }, '🔍')));
      return el('label', { class: 'field ' + (cls || '') }, label, input);
    });
    const move = d => { const j = i + d; if (j < 0 || j >= draft.actions.length) return; [draft.actions[i], draft.actions[j]] = [draft.actions[j], draft.actions[i]]; renderActions(); };
    return el('div', { class: 'action' },
      el('div', { class: 'head' }, el('b', {}, el('span', { class: 'num' }, i + 1), (ACT[a.type]?.[0] || '') + ' ' + (ACT[a.type]?.[1] || a.type)),
        el('div', { class: 'row' },
          el('button', { type: 'button', class: 'btn tiny soft', onclick: safe(async () => { await api('POST', '/api/test-action', a); toast('Acción ejecutada', 'ok'); }) }, '▶'),
          el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => move(-1) }, '↑'),
          el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => move(1) }, '↓'),
          el('button', { type: 'button', class: 'btn tiny danger', onclick: () => { draft.actions.splice(i, 1); renderActions(); } }, '✕'))),
      el('div', { class: 'fields' }, fields));
  }));
  if (!draft.actions.length) $('#actionsList').append(el('div', { class: 'empty' }, 'Añade al menos una acción'));
}
function collectRule() {
  const f = F(), t = f.ttype.value, trigger = { type: t };
  if (t === 'gift') {
    trigger.gift = draft.trigger.gift || '';
    if (trigger.gift && draft.trigger.giftCoins) trigger.giftCoins = draft.trigger.giftCoins;
    if (f.minCoins.value) trigger.minCoins = Number(f.minCoins.value);
    if (Number(f.maxCoins.value) > 0) trigger.maxCoins = Number(f.maxCoins.value);
  }
  if (t === 'hito') Object.assign(trigger, { metrica: f.metrica.value, valor: Math.max(1, Number(f.valor.value) || 1000), repite: f.repite.checked });
  if (t === 'suma') Object.assign(trigger, { monedas: Math.max(1, Number(f.monedas.value) || 100), repite: f.sumaRepite.checked });
  if (t === 'live') trigger.momento = f.momento.value;
  if (t === 'tecla') trigger.tecla = draft.trigger.tecla || '';
  if (t === 'like') trigger.likes = Number(f.likes.value) || 1;
  if (t === 'chat') trigger.command = f.command.value.trim();
  return {
    id: editing >= 0 ? S.rules[editing].id : 'r-' + Date.now().toString(36), name: f.name.value.trim() || 'Regla', enabled: f.enabled.checked,
    cooldown: Number(f.cooldown.value) || 0, userCooldown: Number(f.userCooldown.value) || 0, oncePerUser: f.oncePerUser.checked, fallback: f.fallback.checked || undefined,
    minQuantity: t === 'gift' && Number(f.minQuantity.value) > 1 ? Number(f.minQuantity.value) : undefined,
    perUnit: f.perUnit.checked, trigger, actions: draft.actions,
    who: f.whoMode.value === 'all' ? undefined : { mode: f.whoMode.value, minLevel: Number(f.whoLevel.value) || 1, topGifters: Number(f.whoTop.value) || 3, list: f.whoList.value.split(',').map(s => s.trim().replace(/^@/, '')).filter(Boolean) },
    cost: Number(f.cost.value) > 0 ? Number(f.cost.value) : undefined, chance: +f.chance.value > 0 && +f.chance.value < 100 ? +f.chance.value : undefined
  };
}
$('#btnSaveRule').onclick = safe(async () => {
  const rule = collectRule();
  if (!rule.actions.length) throw new Error('La regla necesita al menos una acción');
  if (rule.trigger.type === 'tecla' && !rule.trigger.tecla) throw new Error('Elige la tecla que lanza la regla');
  if (editing >= 0) S.rules[editing] = rule; else S.rules.push(rule);
  await saveRules(); $('#ruleDialog').close(); toast('Regla guardada', 'ok');
});
$('#btnTestRuleDialog').onclick = safe(() => testRuleDraft());
async function testRuleDraft() {
  for (const a of draft.actions) await api('POST', '/api/test-action', a);
  toast('Acciones ejecutadas', 'ok');
}
// Una copia que se abre para cambiarla; no se guarda hasta pulsar «Guardar regla».
$('#btnDupRule').onclick = () => { const r = structuredClone(collectRule()); r.name = r.name + ' (copia)'; S.rules.push(r); const i = S.rules.length - 1; $('#ruleDialog').close(); openRule(i); S.rules.pop(); editing = -1; $('#ruleDialogTitle').textContent = 'Nueva regla'; $('#btnDupRule').hidden = true; $('#btnDeleteRule').style.visibility = 'hidden'; };
$('#btnDeleteRule').onclick = safe(async () => {
  if (!await confirmBox('¿Eliminar esta regla?', S.rules[editing].name, 'Eliminar')) return;
  S.rules.splice(editing, 1); await saveRules(); $('#ruleDialog').close();
});

// ---------- presets ----------
let gameFilter = 'Todos';
function renderPresets() {
  // Los modos de Minecraft tienen su propia pestaña con imágenes: aquí solo se enlaza.
  const MODOS = 'Minecraft · Modos', games = ['Todos', ...new Set(S.presets.map(p => p.game).filter(g => g !== MODOS))], nm = S.presets.filter(p => p.game === MODOS).length;
  $('#gameFilter').replaceChildren(...games.map(g => el('button', { class: g === gameFilter ? 'on' : '', onclick: () => { gameFilter = g; renderPresets(); } }, g)));
  const list = S.presets.filter(p => p.game !== MODOS && (gameFilter === 'Todos' || p.game === gameFilter));
  const modos = nm && (gameFilter === 'Todos' || /minecraft/i.test(gameFilter)) ? [el('div', { class: 'preset preset-modos' }, el('div', { class: 'tira' }, ['caja', 'parkour', 'colores', 'rey'].map(m => el('img', { src: `/img/modos/${m}.webp`, alt: '' }))),
    el('h3', {}, `${nm} modos de juego de Minecraft`), el('p', {}, 'Arenas que se construyen solas, efectos en 3D y textos que puedes cambiar. Cada uno trae sus regalos preparados.'), el('div', { class: 'btns' }, el('button', { class: 'btn primary', onclick: () => go('minecraft') }, 'Ver los modos')))] : [];
  $('#presetGrid').replaceChildren(...modos, ...list.map((p, i) => el('div', { class: 'preset', style: `animation-delay:${i * 50}ms` },
    el('div', { class: 'top' }, el('div', { class: 'pic' }, p.icon), el('div', {}, el('h3', {}, p.name), el('span', { class: 'tag' }, p.game))),
    el('p', {}, p.description),
    p.requirements ? el('div', { class: 'req' }, el('b', {}, 'Necesitas: '), p.requirements) : null,
    el('div', { class: 'tags' }, p.tags.map(t => el('span', { class: 'achip' }, '#' + t))),
    el('details', {}, el('summary', {}, `Ver las ${p.count} reglas`), el('ul', {}, p.rules.map(r => el('li', {}, r.name)))),
    el('div', { class: 'btns' },
      el('button', { class: 'btn primary', onclick: safe(async e => { e.currentTarget.disabled = true; if (p.sounds) toast('Descargando los sonidos del preset…'); const r = await api('POST', `/api/presets/${p.id}/apply`, { mode: 'new' }); applyProfiles(r); if (r.media) { S.media = r.media; renderMedia(); } e.currentTarget.disabled = false; toast(`Perfil «${p.name}» creado y activado` + (r.sounds?.added.length ? ` · ${r.sounds.added.length} sonidos descargados` : '') + (r.sounds?.failed.length ? ` · ${r.sounds.failed.length} sin descargar (sin internet)` : ''), 'ok'); }) }, 'Usar'),
      el('button', { class: 'btn soft', onclick: safe(async () => { const r = await api('POST', `/api/presets/${p.id}/apply`, { mode: 'append' }); applyProfiles(r); if (r.media) { S.media = r.media; renderMedia(); } toast('Reglas añadidas al perfil actual' + (r.sounds?.added.length ? ` · ${r.sounds.added.length} sonidos descargados` : ''), 'ok'); }) }, 'Añadir a mi perfil actual'),
    p.sounds ? el('span', { class: 'tag' }, `🔊 ${p.sounds} sonidos incluidos`) : null,
      p.hasSetup ? el('button', { class: 'btn soft', onclick: safe(async () => { if (await confirmBox('¿Construir la arena?', 'Se construirá alrededor de tu jugador en el servidor (usa el nombre de jugador de la pestaña Minecraft). Esto modifica el mundo.', 'Construir')) { await api('POST', `/api/presets/${p.id}/setup`); toast('Arena construida 🏗', 'ok'); } }) }, 'Construir arena') : null))));
}

// ---------- minecraft ----------
function renderMcMode() {
  const m = S.settings.mcMode || 'java';
  $$('#mcMode button').forEach(b => b.classList.toggle('on', b.dataset.m === m));
  $('#mcJava').classList.toggle('hidden', m !== 'java'); $('#mcBedrock').classList.toggle('hidden', m !== 'bedrock');
  $('#mcTarget').textContent = m === 'bedrock' ? 'Bedrock' : S.settings.mcDonde !== 'fuera' ? 'Servidor de este PC' : S.settings.fuera?.via === 'rcon' ? 'Tu servidor, por RCON' : 'Por tu Minecraft';
  const ip = S.lan?.enabled && S.lan.ips?.[0] ? S.lan.ips[0] : 'localhost';
  $('#mcAddr').textContent = ip;
  $('#bedrockPort').value = S.settings.bedrockPort; $('#bedrockPlayer').value = S.settings.minecraftPlayer;
  $('#bedrockCmd').textContent = `/connect ${ip}:${S.settings.bedrockPort}`;
}
$$('#mcMode button').forEach(b => b.onclick = safe(async () => { S.settings = await api('PUT', '/api/settings', { mcMode: b.dataset.m }); renderMcMode(); }));
async function loadMc() {
  const st = await api('GET', '/api/mc/status').catch(() => null);
  if (st) { renderMc(st); $('#mcConsole').replaceChildren(); st.log.forEach(addMcLine); }
  const s = S.settings.server;
  $('#mcRam').value = s.ram; $('#mcRam2').value = s.ram; $('#mcMotd').value = s.motd; $('#mcGamemode').value = s.gamemode; $('#mcDifficulty').value = s.difficulty;
  $('#mcPlayerName').value = /^@/.test(S.settings.minecraftPlayer) ? '' : S.settings.minecraftPlayer;
}
const STATE_TXT = { stopped: 'Detenido', installing: 'Instalando…', starting: 'Iniciando…', running: 'En marcha', stopping: 'Deteniendo…' };
function renderMc(st) {
  if (!st) return;
  S.mc = st;
  $('#mcState').textContent = STATE_TXT[st.state] || st.state; $('#mcState').className = 'state-badge ' + st.state;
  const f = S.settings?.mcDonde === 'fuera', e = st.enlace || {}, van = f && S.settings.fuera?.via !== 'rcon';
  $('#navMcDot').className = 'dot-mini ' + (f ? van && e.conectado ? e.falta === '' ? 'on' : 'wait' : '' : st.state === 'running' ? 'on' : st.state === 'stopped' ? '' : 'wait');
  $('#mcNotInstalled').classList.toggle('hidden', st.installed || st.state === 'installing');
  $('#mcInstalled').classList.toggle('hidden', !st.installed || st.state === 'installing');
  $('#mcVer').textContent = st.tipo === 'mod' ? `${st.version} con el mod` : `Paper ${st.version}`; $('#mcCuentas').checked = st.cuentas !== false; $('#mcPlayers').textContent = st.players.length ? st.players.join(', ') : '0';
  $('#mcEula').checked = st.eula; $('#mcEula').disabled = st.eula; $('#mcEulaBox').classList.toggle('ok', st.eula);
  $('#btnMcStart').disabled = st.state !== 'stopped' || !st.eula; $('#btnMcStop').disabled = !['running', 'starting'].includes(st.state);
  $('#btnMcInstall').disabled = st.state === 'installing';
  $('#mcProgress').classList.toggle('hidden', st.state !== 'installing'); if (st.state === 'installing' && !$('#mcProgText').textContent) $('#mcProgText').textContent = 'Preparando el servidor…';
  $('#pluginInstalled').replaceChildren(...(st.plugins.length ? st.plugins.map(p => el('span', { class: 'pl-chip' }, p, el('button', { title: 'Quitar', 'aria-label': 'Quitar ' + p, onclick: safe(async () => { if (await confirmBox('¿Quitarlo del servidor?', p, 'Quitar')) await api('DELETE', '/api/mc/plugins/' + encodeURIComponent(p)); }) }, '✕'))) : [el('span', { class: 'muted small' }, 'Solo el mod de LiveTok')]));
}
function renderProgress(p) {
  if (!p) return;
  $('#mcProgress').classList.remove('hidden');
  const pct = p.total ? Math.round((p.done / p.total) * 100) : 0;
  $('#mcBar').style.width = (p.total ? pct : 100) + '%';
  $('#mcProgText').textContent = p.total ? `${p.label}: ${pct}% (${(p.done / 1048576).toFixed(1)} / ${(p.total / 1048576).toFixed(1)} MB)` : p.label;
}
function addMcLine(line) {
  const c = $('#mcConsole');
  const atBottom = c.scrollHeight - c.scrollTop - c.clientHeight < 40;
  const cls = /\bWARN\b/.test(line) ? 'w' : /\bERROR\b|✖/.test(line) ? 'e' : /^\[LiveTok\]|^>/.test(line) ? 'l' : /joined the game|Done \(/.test(line) ? 'j' : '';
  c.append(el('div', { class: cls }, line));
  while (c.children.length > 800) c.firstChild.remove();
  if (atBottom) c.scrollTop = c.scrollHeight;
}
$('#btnMcInstall').onclick = safe(async () => {
  await api('PUT', '/api/mc/config', { ram: $('#mcRam').value });
  await api('POST', '/api/mc/install');
  renderMc({ ...S.mc, state: 'installing' }); renderProgress({ label: 'Preparando…', done: 0, total: 0 });
  toast('Creando el servidor… puede tardar unos minutos');
});
$('#mcEula').onchange = safe(async e => { if (e.target.checked) { await api('POST', '/api/mc/eula', { accept: true }); toast('EULA aceptado', 'ok'); } });
$('#btnMcStart').onclick = safe(async () => { await api('POST', '/api/mc/start'); toast('Iniciando servidor…'); });
$('#btnMcStop').onclick = safe(() => api('POST', '/api/mc/stop'));
$('#btnMcFolder').onclick = safe(() => api('POST', '/api/mc/open-folder'));
const mcSend = safe(async cmd => { if (!cmd) return; await api('POST', '/api/mc/command', { command: cmd }); });
$('#btnMcCmd').onclick = () => { mcSend($('#mcCmd').value); $('#mcCmd').value = ''; };
$('#mcCmd').addEventListener('keydown', e => { if (e.key === 'Enter') $('#btnMcCmd').click(); });
$$('[data-mccmd]').forEach(b => b.onclick = () => mcSend(b.dataset.mccmd));
$('#btnMcOp').onclick = safe(async () => { await api('POST', '/api/mc/op', { name: $('#mcPlayerName').value }); S.settings.minecraftPlayer = $('#mcPlayerName').value; toast('Ahora eres operador y objetivo de los comandos', 'ok'); });
$('#btnMcSaveCfg').onclick = safe(async () => {
  S.settings.server = await api('PUT', '/api/mc/config', { ram: $('#mcRam2').value, motd: $('#mcMotd').value, gamemode: $('#mcGamemode').value, difficulty: $('#mcDifficulty').value, cuentas: $('#mcCuentas').checked });
  if ($('#mcPlayerName').value) S.settings = await api('PUT', '/api/settings', { minecraftPlayer: $('#mcPlayerName').value });
  toast('Configuración guardada', 'ok');
});
$('#btnPluginSearch').onclick = safe(async () => {
  $('#pluginResults').replaceChildren(el('div', { class: 'muted' }, 'Buscando…'));
  const r = await api('GET', '/api/mc/plugins/search?q=' + encodeURIComponent($('#pluginQuery').value));
  $('#pluginResults').replaceChildren(...r.map((p, i) => el('div', { class: 'plugin', style: `animation-delay:${i * 30}ms` }, p.icon ? el('img', { src: p.icon }) : el('img'),
    el('div', {}, el('b', {}, p.title), el('p', {}, p.description), el('div', { class: 'row' }, el('span', { class: 'muted small' }, '⬇ ' + fmt(p.downloads)),
      el('button', { class: 'btn tiny soft', onclick: safe(async e => { e.target.disabled = true; e.target.textContent = 'Instalando…'; try { await api('POST', '/api/mc/plugins/install', { id: p.id }); e.target.textContent = '✔ Instalado'; toast(`${p.title} instalado. Reinicia el servidor.`, 'ok'); } catch (er) { e.target.disabled = false; e.target.textContent = 'Instalar'; throw er; } }) }, 'Instalar'))))));
  if (!r.length) $('#pluginResults').replaceChildren(el('div', { class: 'muted' }, 'Sin resultados'));
});
$('#pluginQuery').addEventListener('keydown', e => { if (e.key === 'Enter') $('#btnPluginSearch').click(); });
function setBedrock(c) { $('#bedrockState').textContent = c ? '✔ Conectado' : 'Esperando /connect…'; $('#bedrockState').className = 'state-badge ' + (c ? 'running' : ''); }
$('#btnBedrockSave').onclick = safe(async () => { S.settings = await api('PUT', '/api/settings', { bedrockPort: Number($('#bedrockPort').value) || 19131, minecraftPlayer: $('#bedrockPlayer').value || '@s' }); renderMcMode(); toast('Guardado', 'ok'); });
$('#btnCopyBedrock').onclick = () => navigator.clipboard.writeText($('#bedrockCmd').textContent).then(() => toast('Copiado'));
$('#btnMcTest').onclick = safe(async () => { const r = await api('POST', '/api/minecraft/command', { command: $('#mcTestCmd').value || 'list' }); $('#mcTestOut').textContent = r.result || '✔ enviado (sin respuesta)'; });

// ---------- personalización de overlays: formato, tamaño, fondo, estilo ----------
// Tamaño recomendado de la fuente de navegador de OBS para cada overlay (formato «Automático»).
const OV_SIZE = { 'alerts.html': [1920, 1080], 'fx.html': [1920, 1080], 'drop.html': [1920, 1080], 'buddies.html': [1920, 1080], 'frame.html': [1920, 1080], 'jar.html': [800, 800],
  'chat.html': [480, 700], 'feed.html': [480, 600], 'info.html': [520, 400], 'menu.html': [1080, 620], 'top.html': [420, 620], 'goal.html': [640, 130], 'card.html': [480, 120],
  'interactions.html': [580, 120], 'timer.html': [360, 160], 'viewers.html': [360, 140], 'match.html': [400, 480], 'battle.html': [660, 230], 'songs.html': [420, 240],
  'social.html': [460, 100], 'dock.html': [360, 600] };
const OV_FORMATS = [['auto', 'Automático (tamaño del widget)'], ['16:9', '16:9 horizontal · 1920×1080'], ['9:16', '9:16 vertical (TikTok) · 1080×1920'], ['1:1', '1:1 cuadrado · 1080×1080'],
  ['4:5', '4:5 vertical · 1080×1350'], ['wide', 'Banda ancha · 1920×400'], ['tall', 'Columna alta · 500×1920'], ['custom', 'Personalizado']];
const FMT_SIZE = { '16:9': [1920, 1080], '9:16': [1080, 1920], '1:1': [1080, 1080], '4:5': [1080, 1350], wide: [1920, 400], tall: [500, 1920] };
const OV_BG = [['none', 'Sin fondo (transparente)'], ['dark', 'Oscuro'], ['black', 'Negro'], ['gray', 'Gris'], ['light', 'Claro'], ['white', 'Blanco'], ['gradient', 'Degradado morado animado'], ['green', 'Verde croma'], ['blue', 'Azul croma'], ['magenta', 'Magenta croma'], ['custom', 'Color propio…']];
const OV_SKIN = [['glass', 'Cristal morado (por defecto)'], ['dark', 'Oscuro sólido'], ['black', 'Negro'], ['gray', 'Gris suave'], ['light', 'Claro'], ['white', 'Blanco'], ['clear', 'Sin tarjeta (solo texto)'], ['neon', 'Neón'], ['candy', 'Caramelo (rosa-violeta)']];
const OV_ALIGN = [['', 'Normal'], ['center', 'Centrado'], ['left', 'Izquierda'], ['right', 'Derecha'], ['top', 'Arriba'], ['bottom', 'Abajo']];
// ---------- ruletas ----------
function wheelGradient(w) {
  const n = w.segments.length || 1;
  return `conic-gradient(${w.segments.map((s, i) => `${s.color} ${(i / n) * 360}deg ${((i + 1) / n) * 360}deg`).join(',')})`;
}
function renderWheels() {
  $('#wheelList').replaceChildren(...S.wheels.map((w, wi) => {
    const prev = el('div', { class: 'wheel-prev', style: `background:${wheelGradient(w)}` });
    let rot = 0;
    return el('div', { class: 'card' },
      el('div', { class: 'card-head' }, el('input', { value: w.name, 'aria-label': 'Nombre de la ruleta', style: 'max-width:320px;font-weight:700', oninput: e => { w.name = e.target.value; } }),
        el('div', { class: 'row' }, el('span', { class: 'tag' }, 'id: ' + w.id),
          el('button', { class: 'btn tiny soft', onclick: safe(async () => { rot += 1440 + Math.random() * 360; prev.style.transform = `rotate(${rot}deg)`; await api('POST', '/api/test-action', { type: 'wheel', wheel: w.id }); }) }, '🎡 Probar'),
          el('button', { class: 'btn tiny danger', onclick: () => { S.wheels.splice(wi, 1); renderWheels(); } }, 'Eliminar'))),
      el('div', { class: 'wheel-card' }, prev,
        el('div', {},
          ...w.segments.map((s, si) => el('div', { class: 'seg-row' },
            el('input', { type: 'color', value: s.color, 'aria-label': 'Color de ' + (s.label || 'este premio'), oninput: e => { s.color = e.target.value; prev.style.background = wheelGradient(w); } }),
            el('input', { value: s.label, placeholder: 'Premio', oninput: e => { s.label = e.target.value; } }),
            el('input', { value: s.command || '', placeholder: 'Comando de Minecraft (opcional)', oninput: e => { s.command = e.target.value; } }),
            el('input', { value: s.keys || '', placeholder: 'Teclas (opcional)', oninput: e => { s.keys = e.target.value; } }),
            el('button', { class: 'btn tiny ghost', onclick: () => { w.segments.splice(si, 1); renderWheels(); } }, '✕'))),
          el('div', { class: 'row' },
            el('button', { class: 'btn tiny soft', onclick: () => { w.segments.push({ label: 'Premio', color: '#' + Math.floor(Math.random() * 0xffffff).toString(16).padStart(6, '0'), command: '' }); renderWheels(); } }, '＋ Premio'),
            el('button', { class: 'btn tiny primary', onclick: safe(saveWheels) }, 'Guardar ruletas')))));
  }));
}
async function saveWheels() { S.wheels = await api('PUT', '/api/wheels', S.wheels); toast('Ruletas guardadas', 'ok'); }
$('#btnAddWheel').onclick = () => { S.wheels.push({ id: 'ruleta' + (S.wheels.length + 1), name: 'Nueva ruleta', segments: [{ label: 'Premio 1', color: '#8b5cf6' }, { label: 'Premio 2', color: '#ec4899' }] }); renderWheels(); };

// ---------- buscador de sonidos de internet ----------
let soundPick = null, soundAudio = null;
const SOUND_IDEAS = ['explosión', 'aplausos', 'bruh', 'wow', 'sirena', 'risa', 'airhorn', 'boing', 'oof', 'tambores', 'victoria', 'trueno', 'grito', 'moneda', 'notificación'];
function openSoundSearch(onPick, query = '') {
  soundPick = onPick;
  $('#soundQuery').value = query;
  $('#soundChips').replaceChildren(...SOUND_IDEAS.map(q => el('button', { type: 'button', onclick: () => { $('#soundQuery').value = q; searchSoundsUI(); } }, q)));
  $('#soundDialog').showModal(); $('#soundQuery').focus();
  if (query) searchSoundsUI(); else searchSoundsUI('trending');
}
window.openSoundSearch = openSoundSearch;
function stopPreview() { if (soundAudio) { soundAudio.pause(); soundAudio = null; } $$('.snd.playing').forEach(x => x.classList.remove('playing')); }
async function searchSoundsUI(listKind) {
  const q = $('#soundQuery').value.trim(); if (!q && !listKind) return;
  stopPreview();
  $$('#soundTabs button').forEach(b => b.classList.toggle('on', b.dataset.list === listKind));
  $('#soundResults').replaceChildren(el('div', { class: 'sound-loading' }, el('i'), el('i'), el('i'), ' Buscando…'));
  try {
    const list = await api('GET', listKind ? '/api/sounds/list/' + listKind : '/api/sounds/search?q=' + encodeURIComponent(q));
    $('#soundResults').replaceChildren(...(list.length ? list.map((s, i) => {
      const card = el('div', { class: 'snd', style: `--c:${s.color};animation-delay:${Math.min(i, 20) * 25}ms` });
      const play = el('button', { class: 'snd-play', title: 'Escuchar', onclick: () => {
        const was = card.classList.contains('playing'); stopPreview(); if (was) return;
        soundAudio = new Audio(s.url); soundAudio.volume = .8; soundAudio.play().catch(() => toast('No se pudo reproducir', 'err'));
        card.classList.add('playing'); soundAudio.onended = stopPreview;
      } }, el('span', {}));
      const add = el('button', { class: 'btn tiny primary', onclick: safe(async e => {
        e.currentTarget.disabled = true; e.currentTarget.textContent = 'Añadiendo…';
        const r = await api('POST', '/api/sounds/add', { url: s.url, name: s.name });
        S.media = r.media; renderMedia(); e.currentTarget.textContent = '✔ Añadido';
        toast(`🔊 «${s.name}» añadido a Medios`, 'ok');
        if (soundPick) { soundPick(r.file); soundPick = null; stopPreview(); $('#soundDialog').close(); }
      }) }, soundPick ? '＋ Usar este' : '＋ Añadir');
      card.append(play, el('span', { class: 'snd-name', title: s.name }, s.name), add);
      return card;
    }) : [el('p', { class: 'muted' }, 'Sin resultados. Prueba con otra palabra (en inglés suele haber más).')]));
  } catch (e) { $('#soundResults').replaceChildren(el('p', { class: 'muted' }, '✖ ' + e.message + ' · ¿Hay conexión a internet?')); }
}
$('#soundSearchBtn').onclick = () => searchSoundsUI();
$$('#soundTabs button').forEach(b => b.onclick = () => searchSoundsUI(b.dataset.list));
$('#soundQuery').addEventListener('keydown', e => { if (e.key === 'Enter') searchSoundsUI(); });
$('#soundDialogClose').onclick = () => { stopPreview(); $('#soundDialog').close(); };
$('#soundDialog').addEventListener('close', stopPreview);
$('#btnSoundSearch').onclick = () => openSoundSearch(null);

// ---------- medios ----------
function renderMedia() {
  $('#mediaGrid').replaceChildren(...(S.media.length ? S.media.map((m, i) => {
    const url = '/media/' + encodeURIComponent(m);
    const thumb = /\.(mp4|webm)$/i.test(m) ? el('video', { src: url, muted: true, loop: true, onmouseenter: e => e.target.play(), onmouseleave: e => e.target.pause() })
      : /\.(mp3|wav|ogg)$/i.test(m) ? el('span', { style: 'cursor:pointer', onclick: () => new Audio(url).play() }, '🔊') : el('img', { src: url, loading: 'lazy' });
    return el('div', { class: 'media', style: `animation-delay:${i * 30}ms` }, el('div', { class: 'thumb' }, thumb),
      el('div', { class: 'meta' }, el('span', { title: m }, m), el('button', { class: 'btn tiny ghost', onclick: safe(async () => { S.media = await api('DELETE', '/api/media/' + encodeURIComponent(m)); renderMedia(); }) }, '✕')));
  }) : [el('div', { class: 'empty' }, el('span', { class: 'big' }, '🖼'), 'Aún no hay archivos')]));
}
async function uploadFiles(files) {
  for (const f of files) {
    const r = await fetch('/api/media?name=' + encodeURIComponent(f.name), { method: 'POST', headers: { 'content-type': 'application/octet-stream' }, body: f });
    const j = await r.json(); if (!r.ok) { toast(`${f.name}: ${j.error}`, 'err'); continue; }
    S.media = j;
  }
  renderMedia(); toast('Archivos subidos', 'ok');
}
$('#mediaInput').onchange = e => uploadFiles(e.target.files);
const dz = $('#dropzone');
dz.ondragover = e => { e.preventDefault(); dz.classList.add('over'); };
dz.ondragleave = () => dz.classList.remove('over');
dz.ondrop = e => { e.preventDefault(); dz.classList.remove('over'); uploadFiles(e.dataTransfer.files); };
$('#btnMediaFolder').onclick = safe(() => api('POST', '/api/media/open-folder'));

// ---------- metas y puntos: ver features.js (renderGoals, loadPoints) ----------

// ---------- ajustes ----------
const NUMS = ['pointsPerCoin', 'pointsPerFollow', 'pointsPerShare', 'pointsPerLikes', 'pointsPerSub', 'maxRepeat'];
function renderSettings() {
  const s = S.settings;
  $('#apiKey').value = s.apiKey || '';
  NUMS.forEach(k => { $('#' + k).value = s[k] ?? (k === 'pointsPerSub' ? 100 : 0); });
  const mcc = s.mcChat || {}; $('#mcChatOn').checked = !!mcc.enabled; $('#mcChatGifts').checked = mcc.gifts !== false; $('#mcChatFollows').checked = mcc.follows !== false;
  $('#obsEnabled').checked = s.obs.enabled; $('#obsHost').value = s.obs.host; $('#obsPort').value = s.obs.port; $('#obsPassword').value = s.obs.password;
  renderBlocked();
}
let MODERA = null; // silenciados y demás, para enseñarlos junto a los bloqueados
const moderar = safe(async b => { const r = await api('POST', '/api/moderar', b); toast(r.texto + (r.aviso ? '. ' + r.aviso : ''), 'ok'); });
LTX.onView.settings = safe(async () => { MODERA = await api('GET', '/api/moderar'); renderBlocked(); });
LTX.onMsg.push(m => {
  if (m.kind !== 'moderados') return;
  // Se puede moderar desde el chat flotante: lo que hay en pantalla tiene que ser lo último, o al guardar se perdería.
  MODERA = m; S.settings.blocked = m.blocked; if (typeof FX === 'object' && FX?.tts) { FX.tts.special = m.special; if ($('#view-voz').classList.contains('active')) LTX.onView.voz?.(); }
  renderBlocked();
});
function renderBlocked() {
  $('#mutedList').replaceChildren(...(MODERA?.silenciados || []).map(x => el('span', { class: 'block-chip mudo' }, (x.nick || x.id) + (x.hasta ? ' · hasta las ' + new Date(x.hasta).toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' }) : ' · silenciado'), el('button', { 'aria-label': 'Dejar hablar a ' + (x.nick || x.id), onclick: () => moderar({ op: 'hablar', user: { id: x.id, nick: x.nick } }) }, '✕'))));
  $('#blockedList').replaceChildren(...(S.settings.blocked || []).map(u => el('span', { class: 'block-chip' }, '@' + u, el('button', { onclick: safe(async () => { S.settings = await api('PUT', '/api/settings', { blocked: S.settings.blocked.filter(x => x !== u) }); renderBlocked(); }) }, '✕'))));
}
$('#btnBlock').onclick = safe(async () => {
  const u = $('#blockInput').value.trim().replace(/^@/, '').toLowerCase(); if (!u) return;
  S.settings = await api('PUT', '/api/settings', { blocked: [...new Set([...(S.settings.blocked || []), u])] }); $('#blockInput').value = ''; renderBlocked(); toast('@' + u + ' bloqueado');
});
['#mcChatOn', '#mcChatGifts', '#mcChatFollows'].forEach(id => $(id).onchange = safe(async () => {
  S.settings = await api('PUT', '/api/settings', { mcChat: { enabled: $('#mcChatOn').checked, gifts: $('#mcChatGifts').checked, follows: $('#mcChatFollows').checked } });
  toast($('#mcChatOn').checked ? 'El chat del live se escribirá en Minecraft' : 'Chat en Minecraft desactivado', 'ok');
}));
$('#btnSaveSettings').onclick = safe(async () => {
  const b = { apiKey: $('#apiKey').value,
    obs: { enabled: $('#obsEnabled').checked, host: $('#obsHost').value, port: Number($('#obsPort').value), password: $('#obsPassword').value } };
  NUMS.forEach(k => { b[k] = Number($('#' + k).value) || 0; });
  S.settings = await api('PUT', '/api/settings', b); toast('Ajustes guardados', 'ok');
});
$('#btnObsTest').onclick = safe(async () => { await $('#btnSaveSettings').onclick(); const sc = await api('GET', '/api/obs/scenes'); $('#obsOut').textContent = '✔ Conectado. Escenas: ' + sc.join(', '); });
$('#importInput').onchange = safe(async e => { const f = e.target.files[0]; if (!f) return; const r = await api('POST', '/api/import', JSON.parse(await f.text())); S.profiles = r.profiles; renderProfiles(); toast('Configuración importada', 'ok'); e.target.value = ''; });

// ---------- arranque ----------
document.addEventListener('keydown', e => { if (e.ctrlKey && e.key.toLowerCase() === 'n' && $('#view-rules').classList.contains('active')) { e.preventDefault(); openRule(-1); } });
loadState().catch(e => toast(e.message, 'err'));
connectWS();
