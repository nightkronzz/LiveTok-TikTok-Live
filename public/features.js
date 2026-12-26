// LiveTok — secciones de Voz del chat, Sonidos, Comandos, Usuarios, Herramientas, Canciones, Metas e integraciones.
// Usa las utilidades globales de app.js ($, $$, el, api, toast, safe, fmt, ask, confirmBox, giftBrowser, giftIcon, giftByName, go).
'use strict';
let FX = null;          // configuración de funciones (cfg.features)
let FXS = {};           // estado en vivo (temporizador, lluvia, subasta…)
let FX_RULES = [];      // todas las reglas de todos los perfiles (para selectores)
let VOICES = [];

// ---------- formularios enlazados ----------
const num = v => (v === '' || v === null ? 0 : Number(v));
function inp(obj, key, { type = 'text', ph = '', min, max, step, cls = '', on, nombre } = {}) {
  return el('input', { type, class: cls, placeholder: ph, 'aria-label': nombre, min, max, step, value: obj[key] ?? '', oninput: e => { obj[key] = type === 'number' || type === 'range' ? num(e.target.value) : e.target.value; on?.(e); } });
}
function sel(obj, key, options, on, nombre) {
  const list = typeof options === 'function' ? options() : options;
  return el('select', { 'aria-label': nombre, onchange: e => { obj[key] = e.target.value; on?.(e); } }, list.map(([v, t]) => el('option', { value: v, selected: String(obj[key] ?? '') === String(v) }, t)));
}
function sw(obj, key, label, on) {
  return el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: !!obj[key], onchange: e => { obj[key] = e.target.checked; on?.(e); } }), el('i'), label);
}
// Selector de voz (1.7): voces de Windows, de TikTok y un efecto de personaje. Guarda «voz#efecto» en obj[key].
let ALLV = null;
async function loadAllVoices() { if (!ALLV) ALLV = await api('GET', '/api/voices/all').catch(() => ({ windows: VOICES, tiktok: [], effects: [] })); return ALLV; }
function voicePicker(obj, key, { blank = '(predeterminada de Windows)' } = {}) {
  const A = ALLV || { windows: VOICES, tiktok: [], effects: [] };
  const [v0, fx0] = String(obj[key] || '').split('#');
  const vs = el('select', { title: 'Voz' }), fs = el('select', { title: 'Efecto de personaje' });
  vs.append(el('option', { value: '' }, blank));
  const g = (label, items) => { if (!items.length) return; const og = el('optgroup', { label }); og.append(...items.map(([v, t]) => el('option', { value: v }, t))); vs.append(og); };
  g('Voces de Windows (en este PC)', A.windows.map(v => [v, v]));
  for (const grp of [...new Set(A.tiktok.map(x => x.group))]) g('Voces de TikTok · ' + grp, A.tiktok.filter(x => x.group === grp).map(x => [x.id, x.name]));
  if (v0 && ![...vs.options].some(o => o.value === v0)) vs.append(el('option', { value: v0 }, v0));
  vs.value = v0 || '';
  fs.append(...(A.effects.length ? A.effects : [{ id: '', name: 'Sin efecto' }]).map(e => el('option', { value: e.id }, e.name))); fs.value = fx0 || '';
  const put = () => { obj[key] = vs.value + (fs.value ? '#' + fs.value : ''); };
  vs.onchange = put; fs.onchange = put;
  return el('span', { class: 'voice-pick' }, vs, fs);
}
const fld = (label, input, hint) => el('label', { class: 'field' }, label, input, hint ? el('small', { class: 'muted' }, hint) : null);
const row = (...k) => el('div', { class: 'row wrap' }, ...k);
const head = (title, ...right) => el('div', { class: 'card-head' }, el('h2', {}, title), right.length ? el('div', { class: 'row' }, ...right) : null);
const saveBtn = (...keys) => el('button', { class: 'btn primary', onclick: safe(async () => { await saveFX(...keys); toast('Guardado', 'ok'); }) }, 'Guardar');
// Los campos en pantalla siguen unidos a estos mismos objetos: si se cambiaran por la copia del servidor, lo que se edite después de guardar se perdería.
async function saveFX(...keys) { const mine = Object.fromEntries(keys.map(k => [k, FX[k]])); FX = { ...await api('PUT', '/api/features', mine), ...mine }; }
const ruleOpts = (none = '(ninguna)') => [['', none], ...FX_RULES.map(r => [r.id, (r.profile ? r.profile + ' › ' : '') + r.name])];
const audioFiles = () => S.media.filter(m => /\.(mp3|wav|ogg)$/i.test(m));
const ovUrl = p => withKey(overlayBase() + '/overlay/' + p);
function urlBox(path, label = 'Overlay') {
  const url = ovUrl(path);
  return el('div', { class: 'row url-row' }, el('span', { class: 'tag' }, label), el('input', { value: url, readonly: true, 'aria-label': 'Dirección de: ' + label }),
    ...botonesUrl(url));
}
const ago = t => { if (!t) return '—'; const s = (Date.now() - t) / 1000; return s < 60 ? 'ahora' : s < 3600 ? Math.floor(s / 60) + ' min' : s < 86400 ? Math.floor(s / 3600) + ' h' : Math.floor(s / 86400) + ' d'; };
const hms = s => { s = Math.max(0, Math.round(s)); const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60; return (h ? h + ':' + String(m).padStart(2, '0') : m) + ':' + String(s % 60).padStart(2, '0'); };

// Selector de regalo genérico (reutiliza el diálogo del editor de reglas).
function pickGift(cb) {
  giftBrowser($('#giftPicker'), { onPick: g => { cb(g); $('#giftDialog').close(); } });
  $('#giftDialog').showModal();
}
function giftField(obj, keyName = 'gift', keyCoins = 'giftCoins', on) {
  const b = el('button', { type: 'button', class: 'gift-select' });
  const draw = () => { const g = obj[keyName] && giftByName(obj[keyName], obj[keyCoins]); b.replaceChildren(obj[keyName] ? giftIcon(g, 22) : el('span', {}, '🎁'), el('span', {}, g?.name || obj[keyName] || 'Elegir regalo'), g ? el('span', { class: 'muted' }, ' · 💰 ' + fmt(g.coins)) : null); };
  b.onclick = () => pickGift(g => { obj[keyName] = g.name; if (g.ambiguous) obj[keyCoins] = g.coins; else delete obj[keyCoins]; draw(); on?.(); });
  draw(); return b;
}
// Captura de atajo de teclado (Ctrl+Shift+F1…).
function hotkeyInput(obj, key) {
  const i = el('input', { class: 'hotkey', readonly: true, placeholder: 'Pulsa una tecla', value: obj[key] || '' });
  i.onkeydown = e => {
    e.preventDefault();
    const done = v => { obj[key] = v; i.value = v; i.dispatchEvent(new Event('change', { bubbles: true })); };
    if (['Backspace', 'Delete', 'Escape'].includes(e.key)) return done('');
    if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
    const k = /^F\d{1,2}$/.test(e.key) ? e.key : e.code.startsWith('Numpad') ? 'num' + e.code.slice(6).toLowerCase().replace('add', 'add').replace('subtract', 'sub') : e.code.startsWith('Key') ? e.code.slice(3) : e.code.startsWith('Digit') ? e.code.slice(5) : e.key.length === 1 ? e.key.toUpperCase() : e.key;
    done([e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', k].filter(Boolean).join('+'));
  };
  return i;
}
const WHO = [['all', 'Todos'], ['followers', 'Seguidores'], ['subscribers', 'Suscriptores'], ['moderators', 'Moderadores'], ['level', 'Nivel mínimo'], ['top', 'Top donadores'], ['list', 'Lista de usuarios']];
const TRIGS = [['gift', '🎁 Regalo'], ['follow', '💜 Seguidor'], ['share', '🔁 Compartir'], ['subscribe', '⭐ Suscripción'], ['like', '❤ Likes'], ['chat', '💬 Comando'], ['join', '👋 Entrada'], ['redeem', '🎟 Puntos del canal'], ['raid', '🚀 Raid']];

// ---------- carga ----------
async function loadFX() {
  const r = await api('GET', '/api/features');
  FX = r.config; FXS = r.state; FXS.spotify = r.spotify; FXS.users = r.users; FXS.eventApiClients = r.eventApiClients; FXS.canChat = r.canChat;
  FX_RULES = r.rules || [];
}
LTX.onState.push(async () => { await loadFX(); renderSettingsExtra(); renderGoals(); });

// =====================================================================
// VOZ DEL CHAT, SONIDOS (se guardan solos)
// =====================================================================
/** Guarda «key» cada vez que cambia algo dentro de host. Devuelve la función para guardar a mano (botones). */
function autoSave(host, key, obj) {
  const put = safe(async () => { await api('PUT', '/api/features', { [key]: obj }); FX[key] = obj; const n = host.querySelector('.guardado'); if (n) { n.classList.remove('on'); void n.offsetWidth; n.classList.add('on'); } });
  host.onchange = put; return put;
}
const guardado = () => el('span', { class: 'guardado', 'aria-live': 'polite' }, 'Guardado');
/** Bloque plegado: lo que casi nadie necesita cambiar. Recuerda si estaba abierto. */
const masAbierto = new Set();
const mas = (id, title, hint, ...kids) => el('details', { class: 'mas', open: masAbierto.has(id), ontoggle: e => { e.target.open ? masAbierto.add(id) : masAbierto.delete(id); } }, el('summary', {}, el('b', {}, title), hint ? el('span', { class: 'muted small' }, hint) : null), el('div', { class: 'mas-c' }, ...kids));

// Quién puede hablar en cada plataforma: se lee a quien cumpla cualquiera de las opciones marcadas.
const VOZ_QUIEN = {
  tiktok: [['all', 'Todos'], ['followers', 'Seguidores'], ['friend', 'Amigos'], ['fans', 'Club de fans (Quiéreme)'], ['subscribers', 'Suscriptores'], ['gifters', 'Mandaron regalos'], ['moderators', 'Moderadores']],
  kick: [['all', 'Todos'], ['followers', 'Seguidores'], ['subscribers', 'Suscriptores'], ['gifters', 'Regalan subs'], ['vip', 'VIP'], ['og', 'OG'], ['founder', 'Fundadores'], ['moderators', 'Moderadores']],
  twitch: [['all', 'Todos'], ['followers', 'Seguidores'], ['subscribers', 'Suscriptores'], ['gifters', 'Regalan subs'], ['vip', 'VIP'], ['moderators', 'Moderadores']],
};
function vozPlataforma(p, t, put) {
  const c = ((t.platforms ||= {})[p] ||= { on: true, who: ['all'] }), box = el('div', { class: 'voz-pf' });
  const draw = () => {
    if (!c.who?.length) c.who = ['all'];
    const has = k => c.who.includes(k);
    const pick = k => { c.who = k === 'all' ? ['all'] : has(k) ? c.who.filter(x => x !== k) : [...c.who.filter(x => x !== 'all'), k]; draw(); put(); };
    const nivel = (key, label, list) => el('label', { class: 'voz-nivel' }, label, el('select', { onchange: e => { c[key] = Number(e.target.value); } }, list.map(([v, n]) => el('option', { value: v, selected: Number(c[key] || 1) === v }, n))));
    box.classList.toggle('off', c.on === false);
    box.replaceChildren(
      el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: c.on !== false, onchange: e => { c.on = e.target.checked; draw(); } }), el('i'), el('span', { class: 'pf-badge pf-' + p }, LT_PF[p].icon), el('b', {}, LT_PF[p].name)),
      c.on === false ? el('span', { class: 'muted small' }, 'No se lee nada de aquí') : el('div', {},
        el('div', { class: 'chips' }, VOZ_QUIEN[p].map(([k, n]) => el('button', { type: 'button', class: has(k) ? 'on' : '', 'aria-pressed': String(has(k)), onclick: () => pick(k) }, n))),
        p === 'tiktok' && has('fans') ? nivel('fanLevel', 'Club de fans desde el', [1, 2, 3, 4, 5, 6, 8, 10, 15, 20, 25, 30, 40, 50].map(n => [n, 'nivel ' + n])) : null,
        p === 'twitch' && has('subscribers') ? nivel('subTier', 'Suscriptores desde el', [1, 2, 3].map(n => [n, 'nivel ' + n])) : null,
        p === 'twitch' && has('followers') && !window.LT_PS?.twitch?.account ? el('p', { class: 'muted small' }, 'Para saber quién te sigue en Twitch, vincula tu cuenta en Ajustes → General.') : null));
  };
  draw(); return box;
}
/** La misma voz da las gracias a quien manda regalos (aunque no se lea el chat). */
function vozGracias(t) {
  const g = t.thanks ||= { on: false, minCoins: 1, text: '¡Gracias {nick} por {regalo}!' }, box = el('div', { hidden: !g.on });
  const probar = safe(async () => {
    if (String(t.voice).startsWith('tiktok:') && !t.tiktokVoices) throw new Error('Activa primero las voces de TikTok');
    const l = String(g.text).split('\n').map(x => x.trim()).filter(Boolean); if (!l.length) throw new Error('Escribe una frase');
    const v = { nick: 'Ana', regalo: '5 Rosas', gift: 'Rosa', count: 5, coins: 5 }, text = l[Math.random() * l.length | 0].replace(/\{(nick|regalo|gift|count|coins)\}/g, (_, k) => v[k]);
    await api('POST', '/api/voices/preview', { text, voice: t.voice, rate: t.rate, pitch: t.pitch, volume: t.volume }); toast('Sonando en este PC');
  });
  box.append(row(fld('A partir de (monedas)', inp(g, 'minCoins', { type: 'number', min: 1 })), el('button', { type: 'button', class: 'btn soft', onclick: probar }, 'Probar')),
    fld('Frases, una por línea', el('textarea', { rows: 3, oninput: e => { g.text = e.target.value; } }, g.text), 'Se elige una al azar. Puedes usar {nick}, {regalo} (por ejemplo «5 Rosas») y {coins}'));
  return el('div', {}, el('h3', { class: 'mt' }, 'Agradecer los regalos'), sw(g, 'on', 'Dar las gracias en voz alta a quien mande un regalo, con esta misma voz', () => { box.hidden = !g.on; }), box);
}
function renderVoz() {
  const t = FX.tts, host = $('#ttsCard'), put = autoSave(host, 'tts', t);
  // Voz y prueba.
  const aviso = el('div');
  const vp = voicePicker(t, 'voice');
  const drawAviso = () => aviso.replaceChildren(String(t.voice || '').startsWith('tiktok:') && !t.tiktokVoices ? el('div', { class: 'tt-box' }, el('p', { class: 'small', style: 'margin:0 0 8px' }, 'Las voces de TikTok las genera un servicio público gratuito que no es de LiveTok ni de TikTok: el texto que se lee se envía a ese servicio, y puede dejar de funcionar.'),
    el('button', { type: 'button', class: 'btn soft', onclick: () => { t.tiktokVoices = true; put(); drawAviso(); tkSwitch.querySelector('input').checked = true; } }, 'Usar voces de TikTok')) : '');
  vp.addEventListener('change', drawAviso);
  const tkSwitch = sw(t, 'tiktokVoices', 'Usar voces de TikTok', drawAviso);
  const probar = el('button', { type: 'button', class: 'btn soft', onclick: safe(async () => { if (String(t.voice).startsWith('tiktok:') && !t.tiktokVoices) throw new Error('Activa primero las voces de TikTok'); await put(); await api('POST', '/api/voices/preview', { text: 'Hola, así suena mi voz en el live', voice: t.voice, rate: t.rate, pitch: t.pitch, volume: t.volume }); toast('Sonando en este PC'); }) }, 'Probar');
  drawAviso();
  // Qué comentarios.
  const cmd = el('span'); const drawCmd = () => cmd.replaceChildren(t.mode === 'command' ? fld('Comando', inp(t, 'command', { ph: '!tts' })) : ''); drawCmd();
  // Condición extra.
  const extra = el('span');
  const drawWho = () => extra.replaceChildren(t.who === 'level' ? fld('Nivel de puntos', inp(t, 'minLevel', { type: 'number', min: 1 })) : t.who === 'top' ? fld('Cuántos', inp(t, 'topGifters', { type: 'number', min: 1 })) : t.who === 'list' ? fld('Usuarios, separados por comas', el('input', { value: (t.list || []).join(', '), oninput: e => { t.list = e.target.value.split(',').map(s => s.trim().replace(/^@/, '')).filter(Boolean); } })) : '');
  drawWho();
  // Personas concretas.
  const sp = el('div');
  const drawSp = () => sp.replaceChildren(...t.special.map((u, i) => el('div', { class: 'row wrap special-row' }, inp(u, 'user', { ph: '@usuario' }), sw(u, 'allowed', 'Se le lee'), voicePicker(u, 'voice', { blank: '(la general)' }), el('button', { type: 'button', class: 'btn tiny ghost', 'aria-label': 'Quitar', onclick: () => { t.special.splice(i, 1); drawSp(); put(); } }, '✕'))),
    el('button', { type: 'button', class: 'btn tiny soft', onclick: () => { t.special.push({ user: '', allowed: true, voice: '', rate: 0 }); drawSp(); } }, '＋ Añadir persona'));
  drawSp();
  host.replaceChildren(
    head('Leer el chat en voz alta', guardado(), sw(t, 'enabled', 'Activada')),
    el('h3', {}, 'Voz'),
    el('div', { class: 'voz-voz' }, vp, el('label', { class: 'voz-vol' }, 'Volumen', inp(t, 'volume', { type: 'range', min: 0, max: 100 })), probar), aviso,
    el('h3', { class: 'mt' }, 'A quién se lee'),
    el('p', { class: 'muted small' }, 'Marca una o varias opciones en cada plataforma. A ti se te lee siempre.'),
    ...['tiktok', 'kick', 'twitch'].map(p => vozPlataforma(p, t, put)),
    el('h3', { class: 'mt' }, 'Qué se lee'),
    row(el('div', { class: 'voz-que' }, sel(t, 'mode', [['all', 'Todos los comentarios'], ['command', 'Solo los que empiecen por un comando'], ['dot', 'Solo los que empiecen por un punto (.)'], ['slash', 'Solo los que empiecen por una barra (/)']], drawCmd, 'Qué comentarios se leen')), cmd),
    vozGracias(t),
    el('div', { class: 'mas-lista' },
      mas('voz-suena', 'Cómo suena', 'velocidad, tono y frase',
        row(fld('Velocidad', inp(t, 'rate', { type: 'range', min: -10, max: 10 })), fld('Tono', sel(t, 'pitch', [['x-low', 'Muy grave'], ['low', 'Grave'], ['medium', 'Normal'], ['high', 'Agudo'], ['x-high', 'Muy agudo']]))),
        fld('Frase que dice', inp(t, 'template'), 'Puedes usar {nick}, {user} y {comment}'),
        row(sw(t, 'randomVoice', 'Una voz distinta cada vez (Windows)'), tkSwitch)),
      mas('voz-limites', 'Límites y filtros', 'esperas, spam y coste',
        row(fld('Espera por persona (s)', inp(t, 'userCooldown', { type: 'number', min: 0 })), fld('Máximo de letras', inp(t, 'maxLength', { type: 'number', min: 10 })), fld('Mensajes que pueden esperar', inp(t, 'cola', { type: 'number', min: 1 }), 'Si se acumulan, habla más rápido'), fld('Coste en ' + FX.currency, inp(t, 'cost', { type: 'number', min: 0 }), '0 = gratis')),
        row(sw(t, 'filterSpam', 'Quitar letras repetidas'), sw(t, 'filterMentions', 'Quitar @menciones'), sw(t, 'filterCommands', 'No leer los !comandos'), sw(t, 'emojis', 'Leer los mensajes que solo traen emojis')),
        row(fld('Además, solo a', sel(t, 'who', [['all', 'Sin otra condición'], ['level', 'Quien tenga cierto nivel de puntos'], ['top', 'Quienes más han donado'], ['list', 'Una lista de usuarios']], drawWho)), extra)),
      mas('voz-personas', 'Personas concretas', 'su propia voz, o que no se les lea', sp),
      mas('voz-nombres', 'Corregir cómo se dice un nombre', 'cuando la voz lo lee mal', LT_pronuncia(t, put)),
      mas('voz-log', 'Lo último que se leyó', 'y por qué no se leyó algo', el('div', { class: 'feed mono corto', id: 'ttsLog' }, ...(FXS.ttsLog || []).slice().reverse().map(ttsLine)))));
}
const ttsLine = e => el('div', { class: e.no ? 'no-leido' : '' }, el('span', { class: 'time' }, new Date(e.t).toLocaleTimeString()), el('b', {}, e.user + ': '), el('span', {}, e.text), e.no ? el('em', {}, ' · No se leyó: ' + e.no) : null);
// Buscar las voces de Windows puede tardar unos segundos: la pantalla se ve ya y la lista de voces se completa después.
LTX.onView.voz = safe(async () => {
  await loadFX(); if (ALLV) return renderVoz(); renderVoz();
  const [v] = await Promise.all([VOICES.length ? VOICES : api('GET', '/api/voices').catch(() => []), loadAllVoices()]); VOICES = v;
  const quieto = () => !document.activeElement?.closest('#view-voz'); for (let i = 0; i < 40 && !quieto(); i++) await new Promise(r => setTimeout(r, 500)); renderVoz();
});

function renderAudio() {
  const s = FX.sounds, host = $('#soundsCard'), put = autoSave(host, 'sounds', s);
  const list = el('div', { class: 'sound-list' });
  const draw = () => list.replaceChildren(...(s.list.length ? s.list.map((x, i) => soundRow(x, i, draw, put)) : [el('div', { class: 'empty' }, 'Aún no hay sonidos. Pulsa «Añadir sonido» y elige qué lo hace sonar.')]));
  draw();
  host.replaceChildren(
    head('Sonidos', guardado(), sw(s, 'enabled', 'Activados')),
    el('p', { class: 'muted small' }, 'Se oyen en el overlay de alertas. Si pones varios archivos, suena uno al azar.'),
    list,
    el('button', { type: 'button', class: 'btn primary', onclick: () => { s.list.push({ id: 's' + Date.now().toString(36), enabled: true, name: 'Nuevo sonido', trigger: { type: 'gift', gift: 'Rose' }, files: [], volume: 1, hotkey: '', screen: 1 }); draw(); put(); } }, '＋ Añadir sonido'),
    el('div', { class: 'mas-lista' }, mas('son-cola', 'Cuando coinciden varios', 'uno detrás de otro o a la vez', row(sw(s, 'simultaneous', 'Que suenen a la vez'), fld('Máximo en espera', inp(s, 'maxQueue', { type: 'number', min: 1 }))))));
}
function soundRow(x, i, redraw, put) {
  const t = x.trigger ||= { type: 'gift' };
  const extra = el('span', { class: 'son-extra' });
  const drawExtra = () => extra.replaceChildren(
    t.type === 'gift' ? giftField(t, 'gift', 'giftCoins', put) : t.type === 'chat' ? inp(t, 'command', { ph: '!sonido' }) : t.type === 'like' ? inp(t, 'likes', { type: 'number', ph: 'cada N likes' }) : '');
  drawExtra();
  const libres = audioFiles();
  const files = el('div', { class: 'chips-inline' }, ...x.files.map((f, fi) => el('span', { class: 'pl-chip' }, f, el('button', { type: 'button', 'aria-label': 'Quitar ' + f, onclick: () => { x.files.splice(fi, 1); redraw(); put(); } }, '✕'))),
    libres.length ? el('select', { 'aria-label': 'Elegir archivo', onchange: e => { if (e.target.value) { x.files.push(e.target.value); redraw(); } } }, el('option', { value: '' }, x.files.length ? 'Añadir otro…' : 'Elegir archivo…'), ...libres.map(f => el('option', { value: f }, f))) : el('button', { type: 'button', class: 'btn tiny soft', onclick: () => go('media') }, 'Subir un archivo'),
    el('button', { type: 'button', class: 'btn tiny soft', onclick: () => openSoundSearch(file => { x.files.push(file); redraw(); put(); }, x.name !== 'Nuevo sonido' ? x.name : '') }, 'Buscar en internet'));
  const mas = el('div', { class: 'son-mas' + (x._mas ? '' : ' hidden') },
    fld('Nombre', inp(x, 'name')), fld('Volumen', inp(x, 'volume', { type: 'range', min: 0, max: 1, step: 0.05 })), fld('Atajo de teclado', hotkeyInput(x, 'hotkey'), 'Funciona aunque LiveTok esté minimizado'),
    el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => { FX.sounds.list.splice(i, 1); redraw(); put(); } }, 'Eliminar sonido'));
  return el('div', { class: 'sound-row' + (x.enabled ? '' : ' off') },
    el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: x.enabled, 'aria-label': 'Activo', onchange: e => { x.enabled = e.target.checked; e.target.closest('.sound-row').classList.toggle('off', !x.enabled); } }), el('i')),
    el('span', { class: 'muted' }, 'Con'), sel(t, 'type', TRIGS.map(([v, n]) => [v, sinEmoji(n)]), () => drawExtra()), extra, el('span', { class: 'muted' }, 'suena'), files,
    el('span', { class: 'grow' }),
    el('button', { type: 'button', class: 'btn tiny soft', onclick: safe(async () => { if (!x.files.length) throw new Error('Elige primero un archivo'); await put(); await api('POST', '/api/sound/play', { id: x.id }); }) }, 'Probar'),
    el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => { mas.classList.toggle('hidden'); } }, 'Más'), mas);
}
LTX.onView.audio = safe(async () => { await loadFX(); renderAudio(); });

// =====================================================================
// COMANDOS Y RESPUESTAS
// =====================================================================
const CMD_DEF = [['help', 'Ayuda', 'lista los comandos'], ['score', 'Puntos', 'muestra los puntos y el nivel'], ['send', 'Regalar puntos', 'por ejemplo !dar 50 @amigo'], ['spin', 'Ruleta de puntos', 'gira la ruleta (Comunidad → Dinámicas)'], ['drop', 'Coger lluvia', 'atrapa la lluvia de puntos'], ['list', 'Lista de comandos', 'enseña los que creaste tú'], ['shop', 'Tienda', 'enseña los premios y cuánto cuestan'], ['buy', 'Canjear', 'por ejemplo !comprar 2'], ['clan', 'Clan', 'entra en un clan'], ['streak', 'Racha', 'cuántos lives seguidos lleva'], ['time', 'Tiempo', 'cuánto tiempo lleva en tus lives']];
const TPL_DEF = [['help', 'Ayuda'], ['list', 'Lista de comandos'], ['scoreTop', 'Puntos (top 100)'], ['score', 'Puntos (resto)'], ['sendOk', 'Envío correcto'], ['sendFail', 'Envío fallido'], ['spinNoPoints', 'Ruleta: sin puntos'], ['spinWait', 'Ruleta: esperar'], ['spinWin', 'Ruleta: premio'], ['dropGot', 'Lluvia: atrapado'], ['song', 'Canciones'], ['levelUp', 'Subida de nivel'], ['shop', 'Tienda: lista'], ['shopOk', 'Tienda: canjeado'], ['shopNo', 'Tienda: no se pudo'], ['clan', 'Clan'], ['clanNo', 'Clan: no se pudo'], ['streak', 'Racha'], ['time', 'Tiempo'], ['logro', 'Logro'], ['juegoGana', 'Juego: quién acertó'], ['ruleNoPoints', 'Sin puntos para una acción']];
let RV = null; // dónde se ven las respuestas ahora mismo
const loadRV = async () => { RV = await api('GET', '/api/respuestas'); };
function renderChat() {
  const c = FX.commands, cmdHost = $('#cmdCard'); autoSave(cmdHost, 'commands', c);
  cmdHost.replaceChildren(head('Comandos listos para usar', guardado()),
    el('p', { class: 'muted small' }, 'Apaga los que no quieras o cambia la palabra. Si TikTok esconde alguna, prueba con otra.'),
    ...CMD_DEF.map(([k, l, d]) => el('div', { class: 'cmd-row' }, el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: c[k + 'On'] !== false, 'aria-label': l, onchange: e => { c[k + 'On'] = e.target.checked; } }), el('i')), el('div', {}, el('b', {}, l), el('small', { class: 'muted' }, d)), inp(c, k, { nombre: 'Palabra de: ' + l }))),
    el('div', { class: 'mas-lista' }, mas('cmd-canciones', 'Canciones', 'si usas Spotify o YouTube',
      ...[['songPlay', 'Pedir canción'], ['songRevoke', 'Quitar mi canción'], ['songSkip', 'Saltar canción']].map(([k, l]) => el('div', { class: 'cmd-row dos' }, el('b', {}, l), inp(c, k, { nombre: l }))))));
  const PARA = { all: 'todos', followers: 'seguidores', subscribers: 'suscriptores', moderators: 'moderadores' };
  const mios = S.rules.map((r, i) => [r, i]).filter(([r]) => r.enabled && r.trigger?.type === 'chat' && r.trigger.command);
  $('#customCmdCard').replaceChildren(head('Tus comandos', el('button', { class: 'btn primary', onclick: () => { go('rules'); openRule(-1); setTrigger('chat'); } }, '＋ Nuevo comando')),
    el('p', { class: 'muted small' }, 'Haz que una palabra del chat lance lo que quieras: un sonido, una alerta, algo en el juego…'),
    mios.length ? el('div', { class: 'cmd-mios' }, ...mios.map(([r, i]) => el('button', { type: 'button', title: 'Editar', onclick: () => { go('rules'); openRule(i); } }, el('b', {}, r.trigger.command), el('span', {}, sinEmoji(r.name)), el('small', { class: 'muted' }, 'Para ' + (PARA[r.who?.mode || 'all'] || 'algunos') + (r.cost ? ` · ${r.cost} ${FX.currency}` : ''))))) : el('div', { class: 'empty' }, 'Todavía no has creado ninguno.'));
  const b = FX.chatbot, bot = $('#botCard'), putBot = autoSave(bot, 'chatbot', b);
  bot.replaceChildren(head('Dónde se ven las respuestas', guardado(), el('button', { type: 'button', class: 'btn soft', onclick: safe(async () => {
    await putBot(); const r = await api('POST', '/api/respuestas/prueba', { fuera: true }); await loadRV(); pintaDonde(b);
    toast(r.nadie ? 'La respuesta no se ve en ningún sitio: elige uno de esta lista' : 'Prueba enviada', r.nadie ? 'err' : 'ok');
  }) }, 'Probar')),
    el('p', { class: 'muted small' }, 'Cuando alguien escribe un comando, como !puntos, LiveTok le contesta aquí.'),
    el('div', { id: 'donde' }),
    el('div', { class: 'mas-lista' },
      mas('bot-textos', 'Cambiar lo que contesta', 'el texto de cada respuesta',
        el('p', { class: 'muted small' }, 'Puedes usar {user} {nick} {points} {currency} {level} {rank} {amount} {target} {reason} {cost} {minutes} {commands} {result} y los comandos {score} {send} {spin} {list}.'),
        ...TPL_DEF.map(([k, l]) => el('div', { class: 'tpl-row' }, el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: !b.off.includes(k), 'aria-label': l, onchange: e => { b.off = e.target.checked ? b.off.filter(x => x !== k) : [...b.off, k]; } }), el('i')), el('b', {}, l), inp(b.templates, k, { cls: 'grow', nombre: 'Respuesta: ' + l })))),
      mas('bot-log', 'Últimas respuestas', '', el('div', { class: 'feed mono corto', id: 'botLog' }, ...(FXS.botLog || []).slice().reverse().map(botLine)))));
  pintaDonde(b);
}
/** Cada sitio donde puede salir una respuesta, con su estado de ahora. */
const donAbierto = new Set();
function pintaDonde(b) {
  const box = $('#donde'); if (!box || !RV) return;
  const estado = (si, t) => el('span', { class: 'don-e' + (si ? ' si' : '') }, t);
  const fila = (titulo, est, nota, botones, abre) => el('div', { class: 'don-f' }, el('div', {}, el('b', {}, titulo, est), el('small', {}, nota)), el('div', { class: 'don-b' }, botones), abre || null);
  const interruptor = (k, n) => el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: !!b[k], 'aria-label': n, onchange: e => { b[k] = e.target.checked; setTimeout(() => pintaDonde(b)); } }), el('i'));
  const abrir = (k, t) => el('button', { type: 'button', class: 'btn tiny soft', onclick: () => { donAbierto.has(k) ? donAbierto.delete(k) : donAbierto.add(k); pintaDonde(b); } }, donAbierto.has(k) ? 'Cerrar' : t);
  const ov = (abierto, oculto) => abierto ? estado(true, 'Abierto') : estado(false, oculto ? 'Respuestas ocultas en «Editar»' : 'Sin abrir');
  const tw = RV.twitch || {}, kk = RV.kick || {}, fuera = (b.twitch && tw.account) || (b.kick && kk.account) || b.enabled;
  box.replaceChildren(...[
    RV.chat || RV.info || b.voz || fuera ? null : el('div', { class: 'don-no' }, ico('ojo'), 'Ahora mismo nadie ve las respuestas. Pon uno de estos dos overlays en tu directo o activa la voz.'),
    el('div', { class: 'don' },
      fila('Overlay «Chat»', ov(RV.chat, RV.chatPuesto), 'Sale debajo del mensaje de quien preguntó.', botonesUrl(ovUrl('chat.html'))),
      fila('Overlay «Respuestas a comandos»', ov(RV.info), 'Solo las respuestas, unos segundos en pantalla.', botonesUrl(ovUrl('info.html?mode=commands'))),
      fila('En voz alta', null, 'Lo dice la voz de tu chat. Las listas largas no se leen.', interruptor('voz', 'En voz alta')),
      fila('Chat de Twitch', tw.account ? estado(true, tw.account) : null, tw.account ? 'Lo escribe tu cuenta en tu chat.' : 'Gratis. Primero vincula tu cuenta de Twitch.', tw.account ? interruptor('twitch', 'Chat de Twitch')
        : el('button', { type: 'button', class: 'btn tiny soft', onclick: () => { go(tw.hasClientId ? 'home' : 'settings'); setTimeout(() => $(tw.hasClientId ? '#pfCard' : '#twClientId')?.scrollIntoView({ block: 'center' }), 150); } }, 'Vincular')),
      fila('Chat de Kick', kk.account ? estado(true, kk.account) : null, kk.account ? 'Lo escribe tu cuenta en tu chat.' : 'Gratis. Necesita una aplicación tuya de Kick: se hace una sola vez.', kk.account
        ? [interruptor('kick', 'Chat de Kick'), panelLocal ? el('button', { type: 'button', class: 'btn tiny ghost', onclick: safe(async () => { if (!await confirmBox('¿Desvincular Kick?', 'LiveTok dejará de escribir en tu chat de Kick.')) return; await api('POST', '/api/kick/logout'); }) }, 'Desvincular') : null]
        : panelLocal ? abrir('kick', 'Vincular') : el('small', {}, 'Se vincula desde el PC de LiveTok'), kk.account || !donAbierto.has('kick') || !panelLocal ? null : kickAlta(kk)),
      fila('Chat de TikTok', b.enabled ? estado(true, 'Activado') : null, 'TikTok no da una forma oficial y gratuita de escribir en su chat.', abrir('tiktok', 'Avanzado'), donAbierto.has('tiktok') ? el('div', { class: 'don-ab' },
        el('p', { class: 'muted small' }, 'Solo funciona con la sesión de tu cuenta y una clave de Euler Stream con un plan de pago que permita escribir. En tu navegador con TikTok abierto: F12 → Aplicación → Cookies → tiktok.com, copia «sessionid» y «tt-target-idc». Es como tu contraseña: no la compartas. Se guarda solo en este PC. Reconecta el live después de cambiarla.'),
        row(fld('sessionid', inp(b, 'sessionId', { type: 'password' })), fld('tt-target-idc', inp(b, 'ttTargetIdc', { ph: 'useast2a' })), fld('Máx. mensajes por minuto', inp(b, 'maxPerMinute', { type: 'number', min: 1, max: 30 }))),
        sw(b, 'enabled', 'Escribir en el chat de TikTok', () => setTimeout(() => pintaDonde(b)))) : null)),
  ].filter(Boolean));
}
/** Pasos para que LiveTok pueda escribir en Kick con la cuenta de quien transmite. */
function kickAlta(kk) {
  const d = { id: '', secreto: '' }, campo = (k, t) => fld(t, el('input', { type: k === 'id' ? 'text' : 'password', autocomplete: 'off', placeholder: kk.app ? 'Guardado' : '', oninput: e => { d[k] = e.target.value; }, onchange: e => e.stopPropagation() }));
  return el('div', { class: 'don-ab' },
    el('ol', {},
      el('li', {}, 'Abre ', el('a', { href: 'https://kick.com/settings/developer', target: '_blank' }, 'kick.com/settings/developer'), ' y crea una aplicación. Kick pide tener activada la verificación en dos pasos.'),
      el('li', {}, 'En la dirección de redirección pega ', el('code', {}, kk.vuelta), ' ', el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => navigator.clipboard.writeText(kk.vuelta).then(() => toast('Dirección copiada', 'ok')) }, 'Copiar')),
      el('li', {}, 'Marca los permisos de leer tu usuario, leer tu canal y escribir en el chat, y guarda.'),
      el('li', {}, 'Copia aquí el Client ID y el Client Secret. Se guardan solo en este PC.')),
    row(campo('id', 'Client ID'), campo('secreto', 'Client Secret'), el('button', { type: 'button', class: 'btn primary', onclick: safe(async () => { await api('POST', '/api/kick/login', d); toast('Acepta el permiso en tu navegador', 'ok'); }) }, 'Vincular con Kick')));
}
const PF_NOM = { tiktok: 'TikTok', kick: 'Kick', twitch: 'Twitch' };
const botLine = e => el('div', { 'data-id': e.id }, el('span', { class: 'time' }, new Date(e.t).toLocaleTimeString()), el('span', {}, e.text),
  el('span', { class: 'muted' }, [e.en?.length ? ' · en ' + e.en.map(p => PF_NOM[p]).join(' y ') : '', e.error ? ' · ' + e.error : '', e.nadie ? ' · no se vio en ningún sitio' : ''].join('')));
LTX.onView.chat = safe(async () => { await Promise.all([loadFX(), loadRV()]); renderChat(); });
// Mientras se mira, los estados «Abierto» se ponen al día solos.
setInterval(() => { if (!document.hidden && RV && $('#view-chat')?.classList.contains('active') && !$('#donde')?.contains(document.activeElement)) { const antes = JSON.stringify(RV); loadRV().then(() => { if (JSON.stringify(RV) !== antes) pintaDonde(FX.chatbot); }).catch(() => { }); } }, 5000);

// =====================================================================
// USUARIOS Y PUNTOS
// =====================================================================
let userQuery = { q: '', sort: 'points' };
function renderUsersView() {
  const st = S.settings;
  $('#usersInfo').textContent = `${fmt(FXS.users)} espectadores guardados. Sin límite.`;
  const lvlBox = el('div', { class: 'lvl-table' });
  $('#pointsCfgCard').replaceChildren(head('🏆 Sistema de puntos', el('button', { class: 'btn primary', onclick: safe(async () => {
    await saveFX('currency', 'pointsPerChatMinute', 'subMultiplier', 'levelBase', 'levelMult');
    S.settings = await api('PUT', '/api/settings', { pointsPerCoin: st.pointsPerCoin, pointsPerFollow: st.pointsPerFollow, pointsPerShare: st.pointsPerShare, pointsPerLikes: st.pointsPerLikes, pointsPerSub: st.pointsPerSub });
    toast('Guardado', 'ok');
  }) }, 'Guardar')),
    row(fld('Nombre de la moneda', inp(FX, 'currency')), fld('Bonus suscriptores (×)', inp(FX, 'subMultiplier', { type: 'number', step: 0.1, min: 1 }))),
    row(fld('Por moneda regalada', inp(st, 'pointsPerCoin', { type: 'number' })), fld('Por seguidor', inp(st, 'pointsPerFollow', { type: 'number' })), fld('Por compartir', inp(st, 'pointsPerShare', { type: 'number' }))),
    row(fld('Por 10 likes', inp(st, 'pointsPerLikes', { type: 'number' })), fld('Por suscripción', inp(st, 'pointsPerSub', { type: 'number' })), fld('Por minuto chateando', inp(FX, 'pointsPerChatMinute', { type: 'number' }))),
    el('h3', { class: 'mt' }, 'Niveles'),
    row(fld('Puntos para el nivel 2', inp(FX, 'levelBase', { type: 'number', min: 1 })), fld('Multiplicador por nivel', inp(FX, 'levelMult', { type: 'number', step: 0.05, min: 1 }), 'Cada nivel pide más puntos que el anterior'),
      el('button', { class: 'btn soft', onclick: safe(async () => { await saveFX('levelBase', 'levelMult'); const l = await api('GET', '/api/users/levels'); lvlBox.replaceChildren(...l.map(x => el('span', {}, el('b', {}, 'Nv ' + x.level), ' ' + fmt(x.from)))); }) }, 'Ver tabla de niveles')),
    lvlBox);
  const ch = FXS.challenge;
  const half = { percent: 50 };
  const reset = { mode: 'inactive', days: 60 };
  $('#pointsToolsCard').replaceChildren(head('🧰 Operaciones'),
    el('h3', {}, '⚔ Desafío'), el('p', { class: 'muted small' }, 'Pone los puntos de todos a 0 para empezar un concurso desde cero. Al terminar decides si los puntos ganados se suman o se descartan.'),
    ch?.active ? el('div', {}, el('p', {}, `En marcha: «${ch.name}» desde ${new Date(ch.started).toLocaleString()}`),
      row(el('button', { class: 'btn primary', onclick: safe(async () => { await api('POST', '/api/challenge/end', { keep: true }); toast('Desafío terminado: puntos sumados', 'ok'); LTX.onView.users(); }) }, '✔ Terminar y sumar'),
        el('button', { class: 'btn danger', onclick: safe(async () => { await api('POST', '/api/challenge/end', { keep: false }); toast('Desafío terminado: puntos descartados'); LTX.onView.users(); }) }, '✖ Terminar y descartar')))
      : row(el('button', { class: 'btn soft', onclick: safe(async () => { const n = await ask('Nuevo desafío', 'Nombre del desafío', 'Desafío del viernes'); if (n) { await api('POST', '/api/challenge/start', { name: n }); toast('Desafío iniciado', 'ok'); LTX.onView.users(); } }) }, '▶ Iniciar desafío'),
        ch?.results?.length ? el('span', { class: 'muted small' }, `Último: «${ch.name}», ganó ${ch.results[0].nick}`) : null),
    el('h3', { class: 'mt' }, '✂ Reducir puntos'), el('p', { class: 'muted small' }, 'Baja los puntos de todos un porcentaje (los niveles se conservan). Útil si hay demasiados puntos en circulación.'),
    row(fld('Porcentaje', inp(half, 'percent', { type: 'number', min: 1, max: 99 })), el('button', { class: 'btn soft', onclick: safe(async () => { if (await confirmBox('¿Reducir puntos?', `Todos perderán el ${half.percent}% de sus puntos. Antes se guarda una copia en Ajustes.`, 'Reducir')) { await api('POST', '/api/users/halve', { percent: half.percent }); toast('Puntos reducidos', 'ok'); LTX.onView.users(); } }) }, 'Reducir'),
      el('span', { class: 'muted small' }, 'Última vez: ' + (FXS.lastHalving ? new Date(FXS.lastHalving).toLocaleDateString() : 'nunca'))),
    el('h3', { class: 'mt' }, '🗑 Limpiar'),
    row(sel(reset, 'mode', [['inactive', 'Borrar usuarios inactivos'], ['zero', 'Poner todos los puntos a 0'], ['all', 'Borrar todos los usuarios']], null, 'Qué limpiar'), fld('Días sin venir', inp(reset, 'days', { type: 'number', min: 1 })),
      el('button', { class: 'btn danger', onclick: safe(async () => { if (await confirmBox('¿Seguro?', 'Antes se guarda una copia: la tienes en Ajustes → Copia de seguridad.', 'Hacerlo')) { await api('POST', '/api/points/reset', reset); toast('Hecho', 'ok'); LTX.onView.users(); } }) }, 'Aplicar')));
  const tbody = el('div', { class: 'user-table' });
  const search = el('input', { placeholder: 'Buscar usuario…', value: userQuery.q, oninput: e => { userQuery.q = e.target.value; loadUsers(tbody); } });
  $('#usersCard').replaceChildren(head('👥 Espectadores', search, sel(userQuery, 'sort', [['points', 'Más puntos'], ['coins', 'Más monedas'], ['recent', 'Vistos hace poco']], () => loadUsers(tbody), 'Ordenar por'), el('a', { class: 'btn soft', href: '/api/usuarios.csv', download: 'livetok-usuarios.csv', title: 'Para abrirla con Excel u otra hoja de cálculo' }, 'Descargar lista')), tbody);
  loadUsers(tbody); loadTx(); LT_tops($('#topsCard'));
}
async function loadUsers(box) {
  const r = await api('GET', `/api/users?q=${encodeURIComponent(userQuery.q)}&sort=${userQuery.sort}`);
  box.replaceChildren(el('div', { class: 'ut-head' }, el('span', {}, '#'), el('span', {}, 'Usuario'), el('span', {}, 'Nivel'), el('span', {}, FX.currency), el('span', {}, 'Monedas'), el('span', {}, 'Visto'), el('span')),
    ...(r.list.length ? r.list.map((u, i) => el('div', { class: 'ut-row', style: `animation-delay:${Math.min(i, 20) * 15}ms` },
      el('span', { class: 'muted' }, i + 1),
      el('span', { class: 'who' }, u.avatar ? el('img', { src: u.avatar, loading: 'lazy' }) : el('i'), el('button', { type: 'button', class: 'ut-nick', title: 'Ver su ficha', onclick: () => LT_ficha(u.id) }, u.nick), el('small', { class: 'muted' }, ' @' + u.id),
        u.subscriber ? el('span', { class: 'badge sub', title: 'Suscriptor' }, '⭐') : null, u.moderator ? el('span', { class: 'badge mod', title: 'Moderador' }, '🛡') : null, u.follower ? el('span', { class: 'badge fol', title: 'Seguidor' }, '💜') : null),
      el('span', {}, 'Nv ' + u.level),
      el('input', { type: 'number', value: u.points, class: 'pts', 'aria-label': 'Puntos de ' + u.nick, onchange: safe(async e => { await api('PUT', '/api/users/' + encodeURIComponent(u.id), { points: Number(e.target.value) }); toast('Puntos actualizados', 'ok'); }) }),
      el('span', {}, '💰 ' + fmt(u.coins)), el('span', { class: 'muted' }, ago(u.lastSeen)),
      el('span', { class: 'row' }, el('button', { class: 'btn tiny ghost', title: 'Movimientos', onclick: () => loadTx(u.id) }, '🧾'),
        el('button', { class: 'btn tiny ghost', title: 'Borrar', onclick: safe(async () => { if (await confirmBox('¿Borrar usuario?', '@' + u.id, 'Borrar')) { await api('DELETE', '/api/users/' + encodeURIComponent(u.id)); loadUsers(box); } }) }, '✕'))))
      : [el('div', { class: 'empty' }, el('span', { class: 'big' }, '👥'), 'Aún no hay espectadores guardados')]));
}
async function loadTx(id = '') {
  const tx = await api('GET', '/api/users/tx' + (id ? '?id=' + encodeURIComponent(id) : ''));
  $('#txCard').replaceChildren(head('🧾 Movimientos' + (id ? ' de @' + id : ''), id ? el('button', { class: 'btn tiny ghost', onclick: () => loadTx() }, 'Ver todos') : null),
    el('div', { class: 'feed mono' }, ...tx.map(t => el('div', {}, el('span', { class: 'time' }, new Date(t.t).toLocaleString()), el('b', {}, t.nick), el('span', { class: t.amount >= 0 ? 'plus' : 'minus' }, (t.amount >= 0 ? ' +' : ' ') + fmt(t.amount)), el('span', { class: 'muted' }, ' ' + (t.reason || ''))))));
}
LTX.onView.users = safe(async () => { await loadFX(); renderUsersView(); });

// =====================================================================
// HERRAMIENTAS
// =====================================================================
const TOOLS = [['timer', '⏳ Subathon'], ['likeathon', '❤ Likeatón'], ['wheelgame', '🎰 Ruleta de puntos'], ['drop', '🪂 Lluvia de puntos'], ['match', '🔨 Subasta'], ['battle', '⚔ Batalla'], ['intervals', '⏰ Temporizadores']];
let toolTab = 'timer';
// En grupos, para no enseñar más de veinte pestañas juntas.
const TOOL_G = [['Tiempo y metas', ['timer', 'retos', 'likeathon', 'frenzy', 'bonus', 'wins', 'intervals']], ['Con el chat', ['juegos', 'tienda', 'poll', 'wheelgame', 'drop']], ['Regalos', ['cadenas', 'match', 'battle', 'spinners', 'captcha']], ['Tu comunidad', ['logros', 'clanes', 'bienvenida', 'ranks']], ['Durante el live', ['momentos']]];
// Pestañas de Herramientas (extras.js añade más).
const TOOL_FN = { timer: toolTimer, likeathon: toolLikeathon, wheelgame: toolWheel, drop: toolDrop, match: toolMatch, battle: toolBattle, intervals: toolIntervals };
function renderTools() {
  const g = TOOL_G.find(x => x[1].includes(toolTab)) || TOOL_G[0], ir = k => () => { toolTab = k; renderTools(); paintLive(); };
  $('#toolTabs').replaceChildren(...TOOL_G.map(x => el('button', { class: x === g ? 'on' : '', onclick: ir(x[1][0]) }, x[0])));
  $('#toolSub').replaceChildren(...(g[1].length > 1 ? g[1].map(k => el('button', { class: k === toolTab ? 'on' : '', onclick: ir(k) }, sinEmoji(TOOLS.find(t => t[0] === k)[1]))) : []));
  const body = (TOOL_FN[toolTab] || toolTimer)();
  $('#toolBody').replaceChildren(...[body].flat());
}
const ctl = (label, url, body, cls = 'soft') => el('button', { class: 'btn ' + cls, onclick: safe(() => api('POST', url, body)) }, label);
function toolTimer() {
  const t = FX.timer;
  return [el('div', { class: 'grid-2' },
    el('div', { class: 'card glow center' }, el('div', { class: 'big-clock', id: 'timerClock' }, hms(FXS.timer?.remaining ?? t.start)), el('div', { class: 'muted', id: 'timerState' }, FXS.timer?.running ? 'En marcha' : 'Pausado'),
      row(ctl('▶ Iniciar', '/api/timer/start', undefined, 'primary'), ctl('⏸ Pausar', '/api/timer/pause'), ctl('⟲ Reiniciar', '/api/timer/reset', undefined, 'ghost')),
      row(el('button', { class: 'btn soft', onclick: safe(() => api('POST', '/api/timer/add', { seconds: t.step })) }, `+${t.step}s`), el('button', { class: 'btn soft', onclick: safe(() => api('POST', '/api/timer/add', { seconds: -t.step })) }, `−${t.step}s`)),
      urlBox('timer.html')),
    el('div', { class: 'card' }, head('Ajustes', saveBtn('timer')),
      row(fld('Tiempo inicial (s)', inp(t, 'start', { type: 'number', min: 0 })), fld('Paso de los botones (s)', inp(t, 'step', { type: 'number', min: 1 }))),
      el('p', { class: 'muted small' }, 'Segundos que suma cada interacción (negativo resta; admite decimales como 0.05):'),
      row(fld('Por moneda', inp(t, 'perCoin', { type: 'number', step: 0.01 })), fld('Por suscripción', inp(t, 'perSub', { type: 'number', step: 0.01 })), fld('Por seguidor', inp(t, 'perFollow', { type: 'number', step: 0.01 }))),
      row(fld('Por compartir', inp(t, 'perShare', { type: 'number', step: 0.01 })), fld('Por like', inp(t, 'perLike', { type: 'number', step: 0.01 })), fld('Por mensaje', inp(t, 'perChat', { type: 'number', step: 0.01 }))),
      row(sw(t, 'multOn', 'Multiplicador activo'), fld('×', inp(t, 'multiplier', { type: 'number', step: 0.5, min: 0 }))),
      fld('Al llegar a 0, ejecutar', sel(t, 'expireRule', ruleOpts)),
      el('h3', { class: 'mt' }, 'Atajos de teclado'),
      row(fld('Iniciar/pausar', hotkeyInput(t, 'keyToggle')), fld('Sumar', hotkeyInput(t, 'keyPlus')), fld('Restar', hotkeyInput(t, 'keyMinus')))))];
}
function toolLikeathon() {
  const l = FX.likeathon;
  return el('div', { class: 'grid-2' },
    el('div', { class: 'card' }, head('❤ Likeatón', saveBtn('likeathon')),
      el('p', { class: 'muted small' }, 'Ranking de quién da más likes. Con la bajada automática, cada 10 segundos todos pierden un porcentaje y tienen que seguir dando likes para no caer.'),
      row(sw(l, 'decay', 'Bajada automática'), fld('Porcentaje cada 10 s', inp(l, 'percent', { type: 'number', min: 1, max: 90 }))),
      row(ctl('⟲ Reiniciar ranking', '/api/likeathon/reset', undefined, 'danger')), urlBox('top.html?mode=likes', 'Overlay ranking')),
    el('div', { class: 'card' }, head('Ahora mismo'), el('div', { class: 'toplist', id: 'likeTop' })));
}
function toolWheel() {
  const w = FX.wheelGame;
  const fields = el('div');
  const draw = () => fields.replaceChildren(...w.fields.map((x, i) => el('div', { class: 'row item-row' }, inp(x, 'color', { type: 'color' }), inp(x, 'label', { ph: 'Texto' }), fld(FX.currency + ' +/-', inp(x, 'points', { type: 'number' })), sel(x, 'rule', ruleOpts('(sin regla)')), el('button', { class: 'btn tiny ghost', onclick: () => { w.fields.splice(i, 1); draw(); } }, '✕'))),
    w.fields.length < 24 ? el('button', { class: 'btn tiny soft', onclick: () => { w.fields.push({ color: '#a855f7', label: '', points: 10, rule: '' }); draw(); } }, `＋ Casilla (${w.fields.length}/24)`) : null);
  draw();
  return el('div', { class: 'card' }, head('🎰 Ruleta de puntos', sw(w, 'enabled', 'Activa'), saveBtn('wheelGame')),
    el('p', { class: 'muted small' }, `Los espectadores escriben ${FX.commands.spin} y pagan ${FX.currency} por girar. La ruleta aparece en el overlay de alertas.`),
    row(fld('Coste por giro', inp(w, 'cost', { type: 'number', min: 0 })), fld('Premio normal máximo', inp(w, 'maxWin', { type: 'number', min: 1 })), fld('Gran premio', inp(w, 'jackpot', { type: 'number', min: 0 })), fld('Espera por usuario (min)', inp(w, 'cooldown', { type: 'number', min: 0 }))),
    fld('Regla al ganar el gran premio', sel(w, 'jackpotRule', ruleOpts)),
    row(sw(w, 'bet', `Permitir apostar (${FX.commands.spin} 100)`), fld('Apuesta máxima', inp(w, 'maxBet', { type: 'number', min: 1 }))),
    el('h3', { class: 'mt' }, 'Casillas personalizadas'), sw(w, 'custom', 'Usar mis casillas en vez de las automáticas'), fields);
}
function toolDrop() {
  const d = FX.drop;
  const live = FXS.drop || {};
  return el('div', { class: 'grid-2' },
    el('div', { class: 'card' }, head('🪂 Lluvia de puntos', saveBtn('drop')),
      el('p', { class: 'muted small' }, `Caen premios en pantalla y los primeros que escriban ${FX.commands.drop} se los llevan.`),
      row(fld('Premios', inp(d, 'count', { type: 'number', min: 1 })), fld(FX.currency + ' por premio', inp(d, 'value', { type: 'number', min: 1 })), fld('Duración (s)', inp(d, 'timeout', { type: 'number', min: 5 }))),
      sw(d, 'onePerUser', 'Solo un premio por usuario'),
      row(sw(d, 'auto', 'Lanzar automáticamente'), fld('Cada (min)', inp(d, 'interval', { type: 'number', min: 1 }))),
      row(el('button', { class: 'btn primary lg', onclick: safe(async () => { await saveFX('drop'); await api('POST', '/api/drop/start', {}); toast('¡Lluvia lanzada! 🪂', 'ok'); }) }, '🪂 ¡Lanzar ahora!'), ctl('Parar', '/api/drop/stop', undefined, 'ghost')),
      urlBox('drop.html')),
    el('div', { class: 'card center' }, head('Estado'), el('div', { class: 'big-clock', id: 'dropState' }, live.active ? `${live.left} quedan` : 'Sin lluvia'), el('div', { class: 'feed', id: 'dropFeed' })));
}
function toolMatch() {
  const m = FX.match;
  return el('div', { class: 'grid-2' },
    el('div', { class: 'card' }, head('🔨 Subasta de regalos', saveBtn('match')),
      el('p', { class: 'muted small' }, 'Mientras está abierta, cada regalo cuenta como puja. Gana quien más monedas envíe.'),
      row(fld('Título', inp(m, 'title')), fld('Duración (s, 0 = manual)', inp(m, 'duration', { type: 'number', min: 0 }))),
      row(el('button', { class: 'btn primary', onclick: safe(async () => { await saveFX('match'); await api('POST', '/api/match/start', { title: m.title, seconds: m.duration }); }) }, '▶ Abrir subasta'), ctl('■ Cerrar', '/api/match/end'), ctl('⟲ Reiniciar', '/api/match/reset', undefined, 'ghost')),
      urlBox('match.html')),
    el('div', { class: 'card' }, head('Pujas', el('span', { class: 'tag', id: 'matchState' }, '')), el('div', { class: 'toplist', id: 'matchTop' })));
}
/** Equipos, duración y botones de la batalla: los comparten Herramientas y el editor del overlay. Se guarda solo. */
function battleForm() {
  const b = FX.battle, teams = el('div'), form = el('div');
  const put = autoSave(form, 'battle', b);
  const draw = () => teams.replaceChildren(...b.teams.map((t, i) => el('div', { class: 'row item-row' }, inp(t, 'color', { type: 'color' }), inp(t, 'name', { ph: 'Equipo' }), giftField(t, 'gift', 'giftCoins', put), fld('Regla si gana', sel(t, 'rule', ruleOpts)), b.teams.length > 2 ? el('button', { class: 'btn tiny ghost', onclick: () => { b.teams.splice(i, 1); draw(); put(); } }, '✕') : null)),
    b.teams.length < 4 ? el('button', { class: 'btn tiny soft', onclick: () => { b.teams.push({ name: 'Equipo ' + (b.teams.length + 1), color: '#f59e0b', gift: '' }); draw(); put(); } }, '＋ Equipo') : null);
  draw();
  form.append(teams, row(fld('Duración (s)', inp(b, 'duration', { type: 'number', min: 10 })), sw(b, 'auto', 'Empezar sola con el primer regalo de un equipo')),
    el('p', { class: 'muted small' }, 'Empieza sola solo si el overlay está abierto en OBS o LIVE Studio. Al acabar enseña al ganador y se prepara la siguiente.'),
    row(el('button', { type: 'button', class: 'btn primary', onclick: safe(async () => { await put(); await api('POST', '/api/battle/start', { seconds: b.duration }); }) }, '▶ Empezar'), ctl('■ Terminar', '/api/battle/end'), ctl('⟲ Reiniciar', '/api/battle/reset', undefined, 'ghost'), guardado()));
  return form;
}
window.LT_battlePanel = () => { const box = el('div'), draw = () => box.replaceChildren(battleForm()); if (FX) draw(); else loadFX().then(draw).catch(() => {}); return box; };
function toolBattle() {
  return el('div', { class: 'grid-2' },
    el('div', { class: 'card' }, head('⚔ Batalla de regalos'),
      el('p', { class: 'muted small' }, 'Cada equipo tiene su regalo: las monedas de ese regalo suman puntos a su equipo. Gana el que más tenga al acabar el tiempo.'),
      battleForm(), urlBox('battle.html')),
    el('div', { class: 'card' }, head('Marcador', el('span', { class: 'tag', id: 'battleState' }, '')), el('div', { id: 'battleBars' })));
}
function toolIntervals() {
  const list = el('div');
  const draw = () => list.replaceChildren(...FX.intervals.map((it, i) => el('div', { class: 'row item-row' }, el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: it.enabled, onchange: e => { it.enabled = e.target.checked; } }), el('i')),
    fld('Cada (min)', inp(it, 'minutes', { type: 'number', min: 1 })), fld('Ejecutar regla', sel(it, 'rule', ruleOpts('(elige una regla)'))), sw(it, 'onlyLive', 'Solo en vivo'),
    el('button', { class: 'btn tiny ghost', onclick: () => { FX.intervals.splice(i, 1); draw(); } }, '✕'))),
    el('button', { class: 'btn soft', onclick: () => { FX.intervals.push({ id: 'i' + Date.now().toString(36), enabled: true, minutes: 10, rule: '', onlyLive: true }); draw(); } }, '＋ Temporizador'));
  draw();
  return el('div', { class: 'card' }, head('⏰ Temporizadores', saveBtn('intervals')),
    el('p', { class: 'muted small' }, 'Ejecutan una regla cada cierto tiempo: recordatorios con TTS, un sonido, una lluvia de puntos, un comando de Minecraft…'), list);
}
LTX.onView.tools = safe(async () => { await loadFX(); renderTools(); paintLive(); });

// =====================================================================
// CANCIONES (YouTube o Spotify)
// =====================================================================
const EXT_PAG = 'chrome://extensions';
const copiar = (t, dicho) => navigator.clipboard.writeText(t).then(() => toast(dicho || 'Copiado'));
let extCarpeta = '';
function pasosYoutube(st) {
  if (st.extension) return el('div', {},
    el('p', {}, 'Las canciones suenan en una pestaña de YouTube de tu navegador, que se abre sola con la primera. Déjala abierta: puedes seguir usando las demás.'),
    el('p', { class: 'muted small' }, 'El volumen se cambia en esa pestaña. Sin YouTube Premium pueden salir anuncios entre canciones.'));
  const ruta = el('div', {}, ...(extCarpeta ? [el('code', {}, extCarpeta), ' ', el('button', { type: 'button', class: 'btn tiny soft', onclick: () => copiar(extCarpeta) }, 'Copiar')] : []));
  return el('div', {},
    el('p', {}, 'No hace falta Premium ni cuenta. Se instala una vez una pequeña extensión en Chrome, Brave, Edge u Opera:'),
    el('ol', { class: 'steps' },
      el('li', {}, el('button', { type: 'button', class: 'btn primary', onclick: safe(async () => { extCarpeta = (await api('POST', '/api/musica/extension')).carpeta; ruta.replaceChildren(el('code', {}, extCarpeta), ' ', el('button', { type: 'button', class: 'btn tiny soft', onclick: () => copiar(extCarpeta) }, 'Copiar')); }) }, 'Guardar la extensión'), ruta),
      el('li', {}, 'En tu navegador abre ', el('code', {}, EXT_PAG), ' ', el('button', { type: 'button', class: 'btn tiny soft', onclick: () => copiar(EXT_PAG, 'Copiado: pégalo en la barra de direcciones') }, 'Copiar'), ' y enciende «Modo de desarrollador».'),
      el('li', {}, 'Pulsa «Cargar descomprimida» (o «Cargar extensión sin empaquetar») . En la ventana que sale, pega la ruta del paso 1 en la barra de arriba y acepta.'),
      el('li', {}, 'Listo: esta tarjeta cambiará a «Conectada» sola.')),
    el('p', { class: 'muted small' }, 'El navegador tiene que estar en este mismo PC.'));
}
function pasosSpotify(sp, st) {
  const redirect = st.redirect || `http://127.0.0.1:${location.port}/spotify/callback`;
  return el('div', {}, el('ol', { class: 'steps' },
      el('li', {}, 'Entra en ', el('a', { href: 'https://developer.spotify.com/dashboard', target: '_blank' }, 'developer.spotify.com/dashboard'), ' y crea una app (gratis). Marca «Web API».'),
      el('li', {}, 'En «Redirect URIs» añade: ', el('code', {}, redirect), ' ', el('button', { type: 'button', class: 'btn tiny soft', onclick: () => copiar(redirect) }, 'Copiar')),
      el('li', {}, 'Copia el «Client ID» de la app y pégalo aquí:'),
      el('li', {}, 'Pulsa «Conectar» e inicia sesión. Hace falta Spotify Premium y tener Spotify abierto reproduciendo.')),
    row(fld('Client ID', inp(sp, 'clientId', { cls: 'grow' })), el('button', { class: 'btn primary', onclick: safe(async () => {
      sp.clientId = String(sp.clientId || '').trim(); await saveFX('spotify');
      const r = await api('POST', '/api/spotify/connect');
      const box = $('#spotifyWait'); box.classList.remove('hidden');
      box.replaceChildren(el('b', {}, 'Se abrió Spotify en tu navegador.'), ' Inicia sesión y pulsa «Aceptar»; esta tarjeta cambiará a «Conectado» sola. ',
        el('span', { class: 'muted small' }, 'Si no se abrió, '), el('a', { href: r.url, target: '_blank' }, 'abre este enlace'), ' ',
        el('button', { class: 'btn tiny ghost', onclick: () => copiar(r.url, 'Enlace copiado: pégalo en tu navegador') }, 'Copiar enlace'));
    }) }, st.connected ? 'Volver a conectar' : 'Conectar'),
      st.connected ? el('button', { class: 'btn ghost', onclick: safe(async () => { await api('POST', '/api/spotify/logout'); LTX.onView.songs(); }) }, 'Desconectar') : null),
    el('div', { class: 'sp-wait hidden', id: 'spotifyWait' }));
}
function renderSongs() {
  const sp = FX.spotify, st = FXS.spotify || {}, yt = !!st.youtube, bien = yt ? st.extension : st.connected, test = { q: '' };
  const usa = safe(async s => { sp.source = s; await api('PUT', '/api/features', { spotify: sp }); await LTX.onView.songs(); });
  const pide = safe(async () => { if (!test.q.trim()) return; const r = await api('POST', '/api/spotify/test', { q: test.q }); toast(r.result || 'Sin resultado'); });
  const campo = inp(test, 'q', { ph: 'Prueba: nombre de una canción', cls: 'grow' }); campo.addEventListener('keydown', e => { if (e.key === 'Enter') pide(); });
  $('#spotifyCard').replaceChildren(head('Dónde suena', el('span', { class: 'state-badge ' + (bien ? 'running' : '') }, bien ? (yt ? 'Conectada' : 'Conectado') : 'Sin conectar')),
    el('div', { class: 'seg' }, [[true, 'YouTube, gratis'], [false, 'Spotify Premium']].map(([v, n]) => el('button', { type: 'button', class: yt === v ? 'on' : '', 'aria-pressed': String(yt === v), onclick: () => usa(v ? 'youtube' : 'spotify') }, n))),
    yt ? pasosYoutube(st) : pasosSpotify(sp, st),
    bien ? row(campo, el('button', { type: 'button', class: 'btn soft', onclick: pide }, 'Añadir a la cola')) : null);
  const host = $('#songsCfgCard'); autoSave(host, 'spotify', sp);
  host.replaceChildren(head('Ajustes', guardado()),
    el('p', { class: 'muted small' }, `En el chat: ${FX.commands.songPlay} y el nombre de la canción · ${FX.commands.songRevoke} quita la suya · ${FX.commands.songSkip} pasa a la siguiente (se cambian en Comandos). No hace falta escribirlo perfecto ni poner el artista.`),
    row(sw(sp, 'playOn', 'Permitir pedir'), fld('Coste en ' + FX.currency, inp(sp, 'playCost', { type: 'number', min: 0 }), '0 = gratis')),
    row(sw(sp, 'skipOn', 'Permitir saltar'), fld('Coste en ' + FX.currency, inp(sp, 'skipCost', { type: 'number', min: 0 })), sw(sp, 'skipRequested', 'También las que pidió otra persona')),
    row(sw(sp, 'explicit', 'Permitir canciones explícitas'), yt ? sw(sp, 'links', 'Permitir enlaces de YouTube') : null),
    yt ? row(fld('Duración máxima (minutos)', inp(sp, 'maxMinutes', { type: 'number', min: 1 })), sw(sp, 'seguir', 'Que YouTube siga con otras parecidas cuando nadie pida')) : null,
    row(fld('Máx. en cola', inp(sp, 'maxQueue', { type: 'number', min: 1 })), fld('Máx. por usuario', inp(sp, 'maxPerUser', { type: 'number', min: 1 })), fld('Quién puede', sel(sp, 'who', [['all', 'Todos'], ['subscribers', 'Suscriptores'], ['moderators', 'Moderadores']]))),
    el('h3', { class: 'mt' }, 'Overlay'),
    sw(sp, 'windowsSource', 'Mostrar también lo que suene en cualquier reproductor del PC, aunque nadie lo haya pedido'),
    sw(sp, 'alwaysShow', 'Overlay siempre visible'),
    urlBox('songs.html'));
  paintSongs(st);
}
function paintSongs(st) {
  if (!$('#songsQueueCard') || !st) return;
  const quien = r => [r.artist, r.nick ? 'pedida por ' + r.nick : ''].filter(Boolean).join(' · ');
  const line = (r, ...mas) => el('div', { class: 'song' }, r.image ? el('img', { src: r.image, alt: '' }) : el('i'), el('div', {}, el('b', {}, r.name), el('small', { class: 'muted' }, quien(r))), ...mas);
  const c = st.current, nuestro = c && (st.youtube ? c.source === 'youtube' : c.source !== 'windows'), bien = st.youtube ? st.extension : st.connected;
  const boton = (t, f) => el('button', { type: 'button', class: 'btn tiny soft', onclick: safe(f) }, t);
  const botones = !bien ? [] : nuestro ? [st.youtube ? boton(c.playing === false ? 'Seguir' : 'Pausa', () => api('POST', '/api/musica/pausa', { on: c.playing !== false })) : null, boton('Siguiente', () => api('POST', '/api/musica/salta'))] : st.youtube && st.queue?.length ? [boton('Seguir con la cola', () => api('POST', '/api/musica/pausa', { on: false }))] : [];
  $('#songsQueueCard').replaceChildren(head('Sonando y en cola', ...botones),
    st.aviso ? el('p', { class: 'tt-box' }, st.aviso) : '',
    c ? el('div', { class: 'now' }, line({ ...c, nick: c.by })) : el('p', { class: 'muted' }, 'Nada sonando'),
    el('h3', { class: 'mt' }, 'Cola de peticiones'), ...(st.queue?.length ? st.queue.map(r => line(r, el('button', { type: 'button', class: 'btn tiny ghost', 'aria-label': 'Quitar ' + r.name, onclick: safe(() => api('POST', '/api/musica/quita', { id: r.id })) }, '✕'))) : [el('p', { class: 'muted small' }, 'Vacía')]),
    el('h3', { class: 'mt' }, 'Historial'), ...(st.history || []).filter(r => r.status !== 'cola').slice(0, 15).map(r => line(r, el('span', { class: 'tag' }, r.status === 'revocada' ? 'quitada' : r.status === 'fallida' ? 'no se pudo poner' : r.status))));
}
LTX.onView.songs = safe(async () => { await loadFX(); renderSongs(); });

// =====================================================================
// METAS
// =====================================================================
const METRICS = [['likes', 'Likes'], ['coins', 'Monedas'], ['follows', 'Seguidores nuevos'], ['shares', 'Compartidos'], ['subs', 'Suscripciones'], ['viewers', 'Espectadores'], ['gifts', 'Regalos'], ['joins', 'Entradas'], ['chats', 'Mensajes'], ['points', 'Puntos ganados'], ['followers', 'Seguidores totales']];
const REACH = [['none', 'Quedarse llena'], ['double', 'Doblar la meta'], ['add', 'Subir la meta'], ['reset', 'Reiniciar']];
function goalOverlayLinks(id) {
  const st = { style: '1' };
  const box = el('span');
  const draw = () => box.replaceChildren(urlBox(`goal.html?id=${encodeURIComponent(id)}&style=${st.style}`, 'Barra'), urlBox(`goal.html?id=${encodeURIComponent(id)}&mode=countdown&style=${st.style}`, 'Cuenta atrás'));
  draw();
  return el('details', { class: 'goal-links' }, el('summary', {}, '🔗 Overlays'), fld('Estilo', sel(st, 'style', [['1', 'Barra morada'], ['2', 'Neón'], ['3', 'Píldora'], ['4', 'Círculo']], draw)), box);
}
function renderGoals() {
  if (!FX || !$('#statGoalsCard')) return;
  const list = el('div');
  const draw = () => list.replaceChildren(...S.goals.map((g, i) => el('div', { class: 'goal-card' },
    row(inp(g, 'label', { ph: 'Título', cls: 'grow', nombre: 'Título de la meta' }), sel(g, 'metric', METRICS, null, 'Qué cuenta la meta'), fld('Meta', inp(g, 'target', { type: 'number', min: 1 })), el('button', { class: 'btn tiny ghost', onclick: () => { S.goals.splice(i, 1); draw(); } }, '✕')),
    row(fld('Al alcanzarla', sel(g, 'onReach', REACH)), fld('Subir en', inp(g, 'step', { type: 'number', min: 1 })), fld('Ejecutar regla', sel(g, 'rule', ruleOpts)), el('span', { class: 'tag' }, 'id: ' + g.id)),
    goalOverlayLinks(g.id))));
  draw();
  $('#statGoalsCard').replaceChildren(head('📈 Metas del live', el('button', { class: 'btn tiny soft', onclick: () => { S.goals.push({ id: 'meta' + Date.now().toString(36).slice(-4), label: 'Nueva meta', metric: 'likes', target: 1000, onReach: 'none', step: 1000, rule: '' }); draw(); } }, '＋ Meta'),
    el('button', { class: 'btn primary', onclick: safe(async () => { S.goals = await api('PUT', '/api/goals', S.goals); toast('Metas guardadas', 'ok'); }) }, 'Guardar')),
    el('p', { class: 'muted small' }, 'Cuentan desde que conectas el live. «Seguidores totales» usa el número de seguidores de tu cuenta.'), list);
  // Metas personalizadas (se controlan con la acción «Controlar meta»).
  const cl = el('div');
  const drawC = () => cl.replaceChildren(...FX.customGoals.map((g, i) => el('div', { class: 'goal-card' },
    row(inp(g, 'label', { cls: 'grow', nombre: 'Título de la meta' }), fld('Valor', el('b', { class: 'goal-val', 'data-goal': g.id }, fmt(g.value))), fld('Meta', inp(g, 'target', { type: 'number', min: 1 })),
      el('button', { class: 'btn tiny soft', onclick: safe(() => api('POST', '/api/goal/control', { id: g.id, op: 'add', amount: 1 })) }, '+1'),
      el('button', { class: 'btn tiny soft', onclick: safe(() => api('POST', '/api/goal/control', { id: g.id, op: 'sub', amount: 1 })) }, '−1'),
      el('button', { class: 'btn tiny soft', onclick: safe(async () => { const v = await ask('Fijar valor', g.label, String(g.value)); if (v !== null) await api('POST', '/api/goal/control', { id: g.id, op: 'set', amount: Number(v) }); }) }, 'Fijar'),
      el('button', { class: 'btn tiny ghost', onclick: safe(() => api('POST', '/api/goal/control', { id: g.id, op: 'reset' })) }, '⟲'),
      FX.customGoals.length > 1 ? el('button', { class: 'btn tiny ghost', onclick: () => { FX.customGoals.splice(i, 1); drawC(); } }, '✕') : null),
    row(fld('Al alcanzarla', sel(g, 'onReach', REACH)), fld('Subir en', inp(g, 'step', { type: 'number', min: 1 })), fld('Ejecutar regla', sel(g, 'rule', ruleOpts)), el('span', { class: 'tag' }, 'id: ' + g.id)),
    goalOverlayLinks(g.id))));
  drawC();
  $('#customGoalsCard').replaceChildren(head('🎯 Metas personalizadas', el('button', { class: 'btn tiny soft', onclick: () => { FX.customGoals.push({ id: 'c' + Date.now().toString(36).slice(-4), label: 'Meta personalizada', value: 0, target: 100, onReach: 'none', step: 100, rule: '' }); drawC(); } }, '＋ Meta'), saveBtn('customGoals', 'customGoalPoll', 'resetSessionGoals')),
    el('p', { class: 'muted small' }, 'Las mueves tú o tus reglas con la acción «🎯 Controlar meta» (p. ej. cada Rosa suma 1, cada GG resta 1). Sirven para votaciones y retos.'),
    row(sw(FX, 'resetSessionGoals', 'Reiniciar al empezar un live'), sw(FX, 'customGoalPoll', 'Modo votación: al llegar una, se reinician todas')), cl);
  // Contadores de regalos.
  const ctr = el('div');
  const drawK = () => ctr.replaceChildren(...FX.counters.map((g, i) => el('div', { class: 'goal-card' },
    row(giftField(g), inp(g, 'label', { cls: 'grow', ph: 'Título', nombre: 'Título del contador' }), fld('Contados', el('b', { class: 'goal-val', 'data-goal': g.id }, fmt(g.value))), fld('Meta (0 = solo contar)', inp(g, 'target', { type: 'number', min: 0 })),
      el('button', { class: 'btn tiny ghost', onclick: safe(() => api('POST', '/api/goal/control', { id: g.id, op: 'reset' })) }, '⟲'),
      el('button', { class: 'btn tiny ghost', onclick: () => { FX.counters.splice(i, 1); drawK(); } }, '✕')),
    row(fld('Al alcanzarla', sel(g, 'onReach', REACH)), fld('Ejecutar regla', sel(g, 'rule', ruleOpts)), el('span', { class: 'tag' }, 'id: ' + g.id)),
    goalOverlayLinks(g.id))));
  drawK();
  $('#countersCard').replaceChildren(head('🎁 Contadores de regalos', el('button', { class: 'btn tiny soft', onclick: () => { FX.counters.push({ id: 'k' + Date.now().toString(36).slice(-4), gift: 'Rose', label: 'Rosas', value: 0, target: 100, onReach: 'none', rule: '' }); drawK(); } }, '＋ Contador'), saveBtn('counters', 'counterReset', 'counterPoll')),
    el('p', { class: 'muted small' }, 'Cuentan cuántas unidades de un regalo concreto llegan (5 rosas en racha = 5).'),
    row(sw(FX, 'counterReset', 'Reiniciar al empezar un live'), sw(FX, 'counterPoll', 'Modo votación')), ctr);
}
function loadPoints() { loadFX().then(renderGoals).catch(e => toast(e.message, 'err')); }

// =====================================================================
// AJUSTES: integraciones
// =====================================================================
// ---------- red local: LiveTok en otro PC ----------
let LAN = null;
async function renderLan() {
  LAN = await api('GET', '/api/lan').catch(() => null);
  if (!LAN || !$('#setLan')) return;
  S.lan = { enabled: LAN.enabled, token: LAN.token, ips: LAN.ips, port: LAN.port };
  const st = { enabled: LAN.enabled }, ag = { ...LAN.agent };
  const addr = ip => `http://${ip}:${LAN.port}`;
  const copy = text => navigator.clipboard.writeText(text).then(() => toast('Copiado', 'ok'));
  const ipSel = { ip: LAN.ips[0] || '' };
  const agentsBox = el('div', { class: 'agents', id: 'agentsBox' });
  const drawAgents = list => agentsBox.replaceChildren(...(list.length ? list.map(a => el('span', { class: 'pl-chip' }, '🖥 ' + a.name + ' · ' + a.ip + (a.voices ? ` · ${a.voices} voces` : ''))) : [el('span', { class: 'muted small' }, 'Ningún agente conectado')]));
  drawAgents(LAN.agents);
  $('#setLan').replaceChildren(
    head('🌐 Usar LiveTok desde otro PC (red local)', el('span', { class: 'state-badge ' + (LAN.enabled ? 'running' : '') }, LAN.enabled ? 'Activado' : 'Solo este PC')),
    el('p', { class: 'muted small' }, 'Para no restar rendimiento al PC del juego: deja LiveTok en otro PC de tu casa (misma red WiFi o cable). El juego y OBS siguen en tu PC principal. También puedes usarlo todo en un solo PC, como siempre.'),
    el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: LAN.enabled, onchange: safe(async e => {
      await api('PUT', '/api/settings', { lan: { enabled: e.target.checked } });
      toast(e.target.checked ? 'Red local activada. Si Windows pregunta, permite el acceso en redes privadas.' : 'Ahora solo se puede usar desde este PC', 'ok');
      setTimeout(() => { renderLan(); renderOverlays?.(); }, 900);
    }) }), el('i'), 'Permitir el acceso desde otros equipos de mi red'),
    LAN.enabled ? el('div', { class: 'lan-grid' },
      el('div', {},
        el('h3', {}, '1 · IP fija de este PC'),
        el('div', { class: 'row' },
          el('input', { id: 'lanIp', value: LAN.ip || '', placeholder: '192.168.1.20', list: 'lanIpList', class: 'grow mono' }),
          el('datalist', { id: 'lanIpList' }, ...(LAN.detected || []).map(ip => el('option', { value: ip }))),
          el('button', { class: 'btn soft', onclick: safe(async () => { await api('PUT', '/api/settings', { lan: { ip: $('#lanIp').value.trim() } }); toast('IP guardada', 'ok'); renderLan(); renderOverlays?.(); }) }, 'Guardar IP')),
        LAN.ipFound ? el('p', { class: 'muted small' }, '✔ Este PC tiene ahora esa IP. Las URLs de overlays y el agente la usan siempre.')
          : el('p', { class: 'small', style: 'color:var(--warn)' }, '⚠ Ahora mismo este PC tiene ' + ((LAN.detected || []).join(', ') || 'ninguna IP de red') + '. Para que no cambie, reserva la IP ' + LAN.ip + ' para este PC en tu router (DHCP estático) o elige aquí la que tiene.'),
        el('h3', { class: 'mt' }, 'Direcciones'),
        ...(LAN.ips.length ? LAN.ips.map(ip => el('div', { class: 'row url-row' }, el('code', {}, addr(ip)), el('button', { class: 'btn tiny soft', onclick: () => copy(`${addr(ip)}/?key=${encodeURIComponent(LAN.token)}`) }, 'Copiar enlace del panel'))) : [el('p', { class: 'muted' }, 'No se encontró ninguna red. ¿Está conectado este PC?')]),
        el('p', { class: 'muted small' }, 'Abre ese enlace en el navegador del otro PC para manejar LiveTok desde allí. Las URLs de la sección Overlays ya llevan esta dirección y la clave: pégalas en OBS en tu PC del juego. Si algún día cambia la IP, los overlays que ya funcionaban buscan este PC por su nombre.'),
        el('h3', { class: 'mt' }, '🔑 Clave de acceso'),
        el('div', { class: 'row' }, el('input', { value: LAN.token, readonly: true, class: 'grow mono' }),
          el('button', { class: 'btn tiny ghost', onclick: safe(async () => { if (await confirmBox('¿Cambiar la clave?', 'Tendrás que volver a copiar las URLs de los overlays en OBS y descargar de nuevo el agente.', 'Cambiar')) { await api('POST', '/api/lan/token'); toast('Clave nueva creada', 'ok'); renderLan(); } }) }, 'Cambiar clave')),
        el('p', { class: 'muted small' }, 'Sin la clave nadie puede entrar, aunque esté en tu red. Desde internet no se puede entrar nunca.')),
      el('div', {},
        el('h3', {}, '2 · Agente para el PC del juego'),
        el('p', { class: 'muted small' }, 'Las teclas (presets de teclado) y la voz tienen que ocurrir en el PC donde juegas. Descarga el agente, cópialo a ese PC y ábrelo con doble clic: es una ventanita que gasta casi nada. Si Windows avisa, pulsa «Más información» → «Ejecutar de todas formas».'),
        LAN.ips.length > 1 ? fld('Red que usa el PC del juego', sel(ipSel, 'ip', LAN.ips.map(ip => [ip, ip]))) : null,
        el('div', { class: 'row' }, el('button', { class: 'btn primary', onclick: () => { location.href = '/api/agent.cmd?ip=' + encodeURIComponent(ipSel.ip); } }, '⬇ Descargar LiveTok-Agente.cmd')),
        el('div', { class: 'row' }, el('b', {}, 'Conectados:'), agentsBox),
        row(fld('Teclas', sel(ag, 'keys', [['auto', 'Automático (en el agente si hay uno)'], ['agent', 'Siempre en el PC del juego'], ['local', 'Siempre en este PC']])),
          fld('Voz (texto a voz)', sel(ag, 'tts', [['local', 'En este PC'], ['agent', 'En el PC del juego'], ['auto', 'Automático']])),
          el('button', { class: 'btn soft', onclick: safe(async () => { await api('PUT', '/api/settings', { agent: ag }); toast('Guardado', 'ok'); }) }, 'Guardar'))),
      el('div', { class: 'lan-tips' },
        el('h3', {}, '3 · Resto de conexiones al PC del juego'),
        el('ul', { class: 'muted small' },
          el('li', {}, 'OBS: en esta misma pantalla, en «OBS WebSocket», pon como host la IP de tu PC del juego.'),
          el('li', {}, 'Minecraft Java con el servidor de LiveTok: entra desde el juego a ', el('code', {}, (LAN.ips[0] || 'IP-de-este-PC')), ' (el servidor corre aquí y tu PC del juego va más ligero).'),
          el('li', {}, 'Minecraft en un servidor que no creó LiveTok: pestaña Minecraft → Mi servidor → «En otro servidor o en mi mundo». Bedrock: /connect IP-de-este-PC:19131.'),
          el('li', {}, 'Streamer.bot: en su tarjeta, pon como host la IP del PC donde corre.'),
          el('li', {}, 'Si no conecta, revisa que el Firewall de Windows permita LiveTok en «Redes privadas».')))) : null);
}
LTX.onMsg.push(m => { if (m.kind === 'agents' && $('#agentsBox')) { const list = m.agents; $('#agentsBox').replaceChildren(...(list.length ? list.map(a => el('span', { class: 'pl-chip' }, '🖥 ' + a.name + ' · ' + a.ip)) : [el('span', { class: 'muted small' }, 'Ningún agente conectado')])); } });

function renderSettingsExtra() {
  if (!FX) return;
  renderLan();
  const sb = FX.streamerbot, ea = FX.eventApi;
  const sbOut = el('div', { class: 'muted small' });
  $('#setStreamerbot').replaceChildren(head('🤖 Streamer.bot', sw(sb, 'enabled', 'Activar'), saveBtn('streamerbot')),
    el('p', { class: 'muted small' }, 'En Streamer.bot: Servers/Clients → WebSocket Server → activar. Luego usa la acción «🤖 Streamer.bot» en tus reglas con el nombre de la acción.'),
    row(fld('Host', inp(sb, 'host')), fld('Puerto', inp(sb, 'port', { type: 'number' })), fld('Contraseña (si tiene)', inp(sb, 'password', { type: 'password' }))),
    el('button', { class: 'btn soft', onclick: safe(async () => { await saveFX('streamerbot'); const a = await api('GET', '/api/streamerbot/actions'); sbOut.textContent = `✔ Conectado. ${a.length} acciones: ` + a.map(x => x.name).join(', '); }) }, 'Probar y ver acciones'), sbOut);
  $('#setEventApi').replaceChildren(head('🔌 API de eventos', sw(ea, 'enabled', 'Activa'), saveBtn('eventApi')),
    el('p', { class: 'muted small' }, 'WebSocket local con todos los eventos del live para tus propios juegos y widgets. Cada mensaje: {"event":"gift","data":{…}}. Eventos: gift, like, follow, share, chat, member, roomUser, subscribe.'),
    row(fld('Puerto', inp(ea, 'port', { type: 'number' })), el('code', {}, `ws://localhost:${ea.port}/`), el('span', { class: 'tag' }, `${FXS.eventApiClients || 0} conectados`)),
    el('pre', { class: 'console small' }, `const ws = new WebSocket('ws://localhost:${ea.port}/');\nws.onmessage = m => {\n  const { event, data } = JSON.parse(m.data);\n  if (event === 'gift') console.log(data.user.nick, data.gift.name, data.gift.count);\n};`));
  const scr = el('div', { class: 'screens' }, ...FX.screens.map((n, i) => el('div', { class: 'row' }, el('b', {}, 'Pantalla ' + (i + 1)), fld('Cola máx.', el('input', { type: 'number', min: 1, value: n, oninput: e => { FX.screens[i] = num(e.target.value) || 1; } })), urlBox('alerts.html?screen=' + (i + 1), 'URL'))));
  $('#setScreens').replaceChildren(head('🖥 Pantallas de overlay', saveBtn('screens')),
    el('p', { class: 'muted small' }, 'Cada acción visual (alerta, imagen/video, efecto, ruleta, sonido) puede ir a una de 8 pantallas. Cada pantalla es un overlay con su propia cola: ponlas en distintas posiciones de OBS.'), scr);
  const soc = el('div', { style: 'margin-bottom:16px' });
  const drawS = () => soc.replaceChildren(...FX.social.map((s, i) => el('div', { class: 'row' }, inp(s, 'icon', { cls: 'icon-in', nombre: 'Icono de la red' }), inp(s, 'text', { cls: 'grow', nombre: 'Tu usuario o enlace' }), el('button', { class: 'btn tiny ghost', title: 'Quitar', onclick: () => { FX.social.splice(i, 1); drawS(); } }, '✕'))),
    el('button', { class: 'btn tiny soft', onclick: () => { FX.social.push({ icon: '🔗', text: '' }); drawS(); } }, '＋ Red social'));
  drawS();
  $('#setSocial').replaceChildren(head('📣 Redes sociales y seguidores', saveBtn('social', 'followersLabel')),
    el('p', { class: 'muted small' }, 'Se muestran rotando en el overlay de redes sociales.'), soc,
    fld('Texto del contador de seguidores', inp(FX, 'followersLabel')), urlBox('social.html', 'Redes'), urlBox('card.html?type=followers', 'Seguidores'));
}

// =====================================================================
// Mensajes en vivo
// =====================================================================
function paintLive() {
  const t = FXS.timer; if (t && $('#timerClock')) { $('#timerClock').textContent = hms(t.remaining); $('#timerState').textContent = t.running ? 'En marcha' : 'Pausado'; }
  const d = FXS.drop; if (d && $('#dropState')) $('#dropState').textContent = d.active ? `${d.left} quedan · ${d.value} ${FX.currency}` : 'Sin lluvia';
  const m = FXS.match; if (m && $('#matchTop')) {
    $('#matchState').textContent = m.active ? (m.remaining != null ? 'Abierta · ' + hms(m.remaining) : 'Abierta') : m.winner ? 'Ganó ' + m.winner.nick : 'Cerrada';
    $('#matchTop').replaceChildren(...(m.top || []).map((b, i) => el('div', {}, el('span', { class: 'n' }, i + 1), el('span', { class: 'name' }, b.nick), el('span', { class: 'v' }, '💰 ' + fmt(b.coins)))));
  }
  const b = FXS.battle; if (b?.teams && $('#battleBars')) {
    const tot = b.teams.reduce((a, t) => a + t.score, 0) || 1;
    $('#battleState').textContent = b.active ? 'En curso · ' + hms(b.remaining || 0) : b.winner ? (b.winner === 'empate' ? 'Empate' : 'Ganó ' + b.winner) : b.auto ? 'Esperando el primer regalo' : 'Parada';
    $('#battleBars').replaceChildren(...b.teams.map(t => el('div', { class: 'battle-bar' }, el('b', {}, t.name), el('div', { class: 'bar' }, el('i', { style: `width:${(t.score / tot) * 100}%;background:${t.color}` })), el('span', {}, '💰 ' + fmt(t.score)))));
  }
}
LTX.onMsg.push(m => {
  switch (m.kind) {
    case 'timer': FXS.timer = m; paintLive(); break;
    case 'drop': FXS.drop = m; paintLive(); break;
    case 'dropTake': $('#dropFeed')?.prepend(el('div', {}, el('b', {}, m.user.nick), ` +${m.value}`)); break;
    case 'match': FXS.match = m; paintLive(); break;
    case 'battle': FXS.battle = m; paintLive(); break;
    case 'ttslog': $('#ttsLog')?.prepend(ttsLine(m.entry)); break;
    case 'botlog': { const l = $('#botLog'), ya = m.entry.id != null && l?.querySelector(`[data-id="${m.entry.id}"]`); ya ? ya.replaceWith(botLine(m.entry)) : l?.prepend(botLine(m.entry)); } break;
    case 'respuestas': if ($('#donde')?.isConnected) safe(async () => { await Promise.all([loadFX(), loadRV()]); renderChat(); })(); break;
    case 'respSinVer': { toast(`${m.nick || 'Alguien'} usó un comando, pero la respuesta no se ve en ningún sitio. Toca aquí para elegir dónde sale.`, 'err'); const t = $('#toasts').lastElementChild; t?.classList.add('va'); t?.addEventListener('click', () => { t.remove(); go('chat'); }); } break;
    case 'songs': if (FXS) {
      const a = FXS.spotify || {}, cambia = a.connected !== undefined && (a.connected !== m.connected || a.extension !== m.extension || a.youtube !== m.youtube); FXS.spotify = m;
      if (cambia && $('#spotifyCard')?.isConnected && FX) { renderSongs(); if (m.connected && !a.connected) toast('Spotify conectado', 'ok'); if (m.extension && !a.extension) toast('Extensión de YouTube conectada', 'ok'); } else paintSongs(m);
    } break;
    case 'goals': for (const g of m.goals) $$(`[data-goal="${CSS.escape(g.id)}"]`).forEach(n => { n.textContent = fmt(g.value); }); break;
    case 'stats': if ($('#likeTop')) $('#likeTop').replaceChildren(...(m.topLikes || []).map((t, i) => el('div', {}, el('span', { class: 'n' }, i + 1), el('span', { class: 'name' }, t.nick), el('span', { class: 'v' }, '❤ ' + fmt(t.likes))))); break;
  }
});
