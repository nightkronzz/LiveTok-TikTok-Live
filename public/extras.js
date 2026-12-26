// LiveTok — funciones nuevas en el panel: victorias, encuesta, sprint de likes, bonificación, captcha,
// ruletas de rareza y rangos; widgets en Inicio; acciones nuevas para las reglas; y la nueva pantalla de Overlays.
'use strict';
let EXTRAS = {};

// ===================================================================== acciones nuevas en el editor de reglas
const RARITY = [['common', '⚪ Común (60 %)'], ['rare', '🔵 Rara (25 %)'], ['epic', '🟣 Épica (10 %)'], ['legendary', '🟡 Legendaria (5 %)'], ['none', '✖ No sale']];
const CAPTCHAS = [['random', '🎲 Aleatorio'], ['checkbox', '☑ No soy un robot'], ['runaway', '🏃 Casilla que se escapa'], ['images', '🖼 Elegir imágenes'], ['endless', '♾ Imágenes sin fin'], ['slider', '🧩 Pieza deslizante'], ['rotate', '🔄 Girar la imagen'], ['text', '🔤 Escribir el texto'], ['math', '➗ Resolver la cuenta']];
Object.assign(ACT, { wins: ['🏆', 'Victorias / derrotas'], poll: ['🗳', 'Encuesta'], frenzy: ['⚡', 'Sprint de likes'], bonus: ['⭐', 'Puntos dobles'], captcha: ['🤖', 'Captcha de castigo'], spinner: ['🎰', 'Ruleta de rareza'] });
Object.assign(FIELDS, {
  wins: [['op', 'Operación', 'select', () => opts([['win', '+1 victoria'], ['lose', '+1 derrota'], ['unwin', '−1 victoria'], ['unlose', '−1 derrota'], ['reset', 'Reiniciar contador']])], ['amount', 'Cantidad', 'number']],
  poll: [['op', 'Operación', 'select', () => opts([['start', 'Abrir encuesta'], ['close', 'Cerrar encuesta']])], ['question', 'Pregunta', 'text', null, 'wide'], ['options', 'Opciones (una por línea; se vota escribiendo 1, 2, 3…)', 'textarea', null, 'wide'], ['seconds', 'Duración (s)', 'number']],
  frenzy: [['op', 'Operación', 'select', () => opts([['start', 'Empezar sprint'], ['stop', 'Parar']])], ['target', 'Meta de likes', 'number'], ['seconds', 'Duración (s)', 'number'], ['rule', 'Regla al conseguirlo', 'select', () => [['', '(ninguna)'], ...(FX_RULES || []).map(r => [r.id, r.name])]]],
  bonus: [['op', 'Operación', 'select', () => opts([['start', 'Activar'], ['stop', 'Quitar']])], ['mult', 'Multiplicador (×2, ×3…)', 'number'], ['seconds', 'Duración (s)', 'number']],
  captcha: [['captcha', 'Tipo de captcha', 'select', () => CAPTCHAS], ['window', 'Abrir la ventana encima del juego', 'checkbox']],
  spinner: [['spinner', 'Ruleta de rareza', 'select', () => (FX?.spinners || []).map(s => [s.id, s.name])], ['screen', 'Pantalla del overlay', 'select', () => [1, 2, 3, 4, 5, 6, 7, 8].map(n => [String(n), 'Pantalla ' + n])]],
});
Object.assign(DEFAULTS, {
  wins: { op: 'win', amount: 1 }, poll: { op: 'start', question: '¿Qué hacemos?', options: 'Opción A\nOpción B', seconds: 60 },
  frenzy: { op: 'start', target: 3000, seconds: 30, rule: '' }, bonus: { op: 'start', mult: 2, seconds: 60 },
  captcha: { captcha: 'random', window: true }, spinner: { spinner: 'sp1', screen: '1' },
});

// ===================================================================== pestañas nuevas en Herramientas
TOOLS.push(['wins', '🏆 Victorias'], ['poll', '🗳 Encuesta'], ['frenzy', 'Sprint de likes'], ['bonus', 'Puntos dobles'], ['captcha', '🤖 Captcha'], ['spinners', '🎰 Ruletas de rareza'], ['ranks', '🎖 Rangos']);
const post = (url, body) => api('POST', url, body);
function winsCard(compact) {
  const w = EXTRAS.wins || FX?.wins || { win: 0, lose: 0, target: 5 };
  const box = el('div', { class: 'wins-widget' },
    el('div', { class: 'ww-side lose' }, el('small', {}, 'DERROTAS'), el('b', { id: compact ? 'hwLose' : 'twLose' }, w.lose || 0),
      row(el('button', { class: 'btn tiny ghost', onclick: safe(() => post('/api/wins', { op: 'unlose' })) }, '−'), el('button', { class: 'btn tiny soft', onclick: safe(() => post('/api/wins', { op: 'lose' })) }, '+'))),
    el('div', { class: 'ww-mid' }, '🏆', el('small', {}, `meta ${w.target || 5}`)),
    el('div', { class: 'ww-side win' }, el('small', {}, 'VICTORIAS'), el('b', { id: compact ? 'hwWin' : 'twWin' }, w.win || 0),
      row(el('button', { class: 'btn tiny ghost', onclick: safe(() => post('/api/wins', { op: 'unwin' })) }, '−'), el('button', { class: 'btn tiny soft', onclick: safe(() => post('/api/wins', { op: 'win' })) }, '+'))));
  return box;
}
TOOL_FN.wins = () => {
  const w = FX.wins;
  const hist = el('div', { class: 'toplist' }, ...(w.history || []).slice(0, 10).map(h => el('div', { class: 'top-row' }, el('span', {}, new Date(h.t).toLocaleString('es')), el('b', {}, `${h.win} V · ${h.lose} D`))));
  return el('div', { class: 'grid-2' },
    el('div', { class: 'card glow' }, head('🏆 Victorias y derrotas'), winsCard(false),
      row(ctl('⟲ Reiniciar (se guarda en el historial)', '/api/wins', { op: 'reset' }, 'ghost')),
      urlBox('wins.html', 'Barra'), urlBox('wins.html?style=fraction', 'Fracción')),
    el('div', { class: 'card' }, head('Ajustes', saveBtn('wins')),
      row(fld('Meta de victorias', inp(w, 'target', { type: 'number', min: 1 })), fld('Al llegar, ejecutar', sel(w, 'rule', ruleOpts))),
      sw(w, 'autoReset', 'Victoria automática: al llegar a la meta se guarda y empieza de cero'),
      el('h3', { class: 'mt' }, 'Atajos de teclado'),
      row(fld('+1 victoria', hotkeyInput(w, 'keyWin')), fld('+1 derrota', hotkeyInput(w, 'keyLose'))),
      el('p', { class: 'muted small' }, 'Por defecto Alt + «=» suma una victoria y Alt + «−» una derrota, aunque estés en el juego.'),
      el('h3', { class: 'mt' }, 'Historial de sesiones'), (w.history || []).length ? hist : el('p', { class: 'muted small' }, 'Aún no hay historial.')));
};
TOOL_FN.poll = () => {
  const list = FX.polls; if (!list.length) list.push({ question: '¿Qué hacemos?', seconds: 60, options: [{ text: 'Sí' }, { text: 'No' }] });
  const p = list[0];
  const opsBox = el('div');
  const draw = () => opsBox.replaceChildren(...p.options.map((o, i) => el('div', { class: 'row item-row' }, el('span', { class: 'tag' }, i + 1), inp(o, 'icon', { ph: '😀', cls: 'tiny-in' }), inp(o, 'text', { ph: 'Opción' }), fld('Si gana', sel(o, 'rule', ruleOpts)), p.options.length > 2 ? el('button', { class: 'btn tiny ghost', onclick: () => { p.options.splice(i, 1); draw(); } }, '✕') : null)),
    p.options.length < 6 ? el('button', { class: 'btn tiny soft', onclick: () => { p.options.push({ text: '' }); draw(); } }, '＋ Opción') : null);
  draw();
  const live = EXTRAS.poll || {};
  return el('div', { class: 'grid-2' },
    el('div', { class: 'card' }, head('🗳 Encuesta por chat', saveBtn('polls')),
      el('p', { class: 'muted small' }, 'Tus espectadores votan escribiendo el número (1, 2, 3…) en el chat. Un voto por persona. Al cerrar, puede ejecutarse la regla de la opción ganadora.'),
      fld('Pregunta', inp(p, 'question')), opsBox, fld('Duración (s)', inp(p, 'seconds', { type: 'number', min: 10 })),
      row(el('button', { class: 'btn primary', onclick: safe(async () => { await saveFX('polls'); await post('/api/poll/start', p); toast('Encuesta abierta 🗳', 'ok'); }) }, '▶ Abrir encuesta'), ctl('■ Cerrar ya', '/api/poll/close')),
      urlBox('poll.html')),
    el('div', { class: 'card' }, head('Resultados', el('span', { class: 'tag', id: 'pollState' }, live.active ? 'Abierta' : 'Cerrada')), el('div', { id: 'pollLive' })));
};
TOOL_FN.frenzy = () => {
  const f = FX.frenzy;
  return el('div', { class: 'grid-2' },
    el('div', { class: 'card' }, head('Sprint de likes', saveBtn('frenzy')),
      el('p', { class: 'muted small' }, 'Un reto contrarreloj: si el chat llega a la meta de likes antes de que acabe el tiempo, se ejecuta la regla elegida.'),
      row(fld('Meta de likes', inp(f, 'target', { type: 'number', min: 10 })), fld('Duración (s)', inp(f, 'seconds', { type: 'number', min: 5 }))),
      fld('Al conseguirlo, ejecutar', sel(f, 'rule', ruleOpts)),
      row(sw(f, 'auto', 'Empezar solo cuando haya una lluvia de likes'), fld('Likes en 5 s para empezar', inp(f, 'spike', { type: 'number', min: 10 }))),
      row(el('button', { class: 'btn primary', onclick: safe(async () => { await saveFX('frenzy'); await post('/api/frenzy/start', f); toast('¡Sprint en marcha! ⚡', 'ok'); }) }, '▶ Empezar sprint'), ctl('■ Parar', '/api/frenzy/stop')),
      urlBox('frenzy.html')),
    el('div', { class: 'card center' }, head('Ahora'), el('div', { class: 'big-clock', id: 'frenzyLive' }, '—')));
};
TOOL_FN.bonus = () => {
  const b = { mult: 2, seconds: 60 };
  return el('div', { class: 'card' }, head('Puntos dobles'),
    el('p', { class: 'muted small' }, 'Durante la bonificación los puntos de tus espectadores y los segundos que suma el temporizador se multiplican. También puedes activarla desde una regla (acción «Bonificación»).'),
    row(fld('Multiplicador', inp(b, 'mult', { type: 'number', min: 1.5, step: .5 })), fld('Duración (s)', inp(b, 'seconds', { type: 'number', min: 5 }))),
    row(el('button', { class: 'btn primary', onclick: safe(async () => { await post('/api/bonus/start', b); toast('Bonificación activada', 'ok'); }) }, '▶ Activar'), ctl('■ Quitar', '/api/bonus/stop')),
    urlBox('bonus.html'));
};
TOOL_FN.captcha = () => {
  const c = { type: 'random' };
  return el('div', { class: 'card' }, head('🤖 Captcha de castigo'),
    el('p', { class: 'muted small' }, 'Añade la acción «Captcha de castigo» a una regla: cuando alguien manda ese regalo, se abre una ventana encima del juego y tienes que resolverla para seguir jugando. Tus espectadores la ven en el overlay.'),
    row(fld('Tipo', sel(c, 'type', CAPTCHAS)), el('button', { class: 'btn primary', onclick: safe(() => post('/api/captcha/start', c)) }, '▶ Probar ahora')),
    urlBox('captcha.html', 'Overlay'));
};
TOOL_FN.spinners = () => {
  const list = FX.spinners;
  const wrap = el('div');
  const draw = () => wrap.replaceChildren(...list.map((sp, si) => {
    const items = el('div');
    const drawItems = () => items.replaceChildren(...sp.items.map((it, i) => el('div', { class: 'row item-row' }, inp(it, 'icon', { ph: '🎁', cls: 'tiny-in' }), inp(it, 'label', { ph: 'Premio' }), fld('Rareza', sel(it, 'rarity', RARITY)), fld('Regla', sel(it, 'rule', ruleOpts('(solo visual)'))),
      el('button', { class: 'btn tiny ghost', onclick: () => { sp.items.splice(i, 1); drawItems(); } }, '✕'))),
      el('button', { class: 'btn tiny soft', onclick: () => { sp.items.push({ label: '', icon: '🎁', rarity: 'common', rule: '' }); drawItems(); } }, '＋ Premio'));
    drawItems();
    return el('div', { class: 'card' }, head('🎰 ' + (sp.name || 'Ruleta'), el('button', { class: 'btn tiny soft', onclick: safe(async () => { await saveFX('spinners'); await post('/api/spinner/test', { id: sp.id }); }) }, '👁 Ver giro'), el('button', { class: 'btn tiny soft', onclick: safe(async () => { await saveFX('spinners'); await post('/api/spinner/test', { id: sp.id, run: true }); }) }, '▶ Girar con premios'), list.length > 1 ? el('button', { class: 'btn tiny ghost', onclick: () => { list.splice(si, 1); draw(); } }, 'Borrar') : null),
      row(fld('Nombre', inp(sp, 'name')), fld('Segundos de giro', inp(sp, 'seconds', { type: 'number', min: 2, max: 15 }))), items);
  }), row(el('button', { class: 'btn soft', onclick: () => { list.push({ id: 'sp' + Date.now().toString(36), name: 'Nueva ruleta', seconds: 6, items: [{ label: 'Premio', icon: '🎁', rarity: 'common', rule: '' }, { label: 'Gran premio', icon: '💎', rarity: 'legendary', rule: '' }] }); draw(); } }, '＋ Nueva ruleta'), saveBtn('spinners')));
  draw();
  return [el('p', { class: 'muted small' }, 'Como un cofre de botín: un regalo hace girar la ruleta y sale un premio según su rareza (común 60 %, rara 25 %, épica 10 %, legendaria 5 %). Usa la acción «Ruleta de rareza» en tus reglas.'), urlBox('spinner.html'), wrap];
};
TOOL_FN.ranks = () => {
  const list = FX.ranks;
  const box = el('div');
  const draw = () => box.replaceChildren(...list.map((r, i) => el('div', { class: 'row item-row' }, inp(r, 'color', { type: 'color' }), inp(r, 'name', { ph: 'Rango' }), fld('Monedas en el directo', inp(r, 'coins', { type: 'number', min: 1 })), el('button', { class: 'btn tiny ghost', onclick: () => { list.splice(i, 1); draw(); } }, '✕'))),
    el('button', { class: 'btn tiny soft', onclick: () => { list.push({ name: 'Nuevo', coins: 1000, color: '#a855f7' }); draw(); } }, '＋ Rango'));
  draw();
  return el('div', { class: 'card' }, head('🎖 Rangos del directo', saveBtn('ranks')),
    el('p', { class: 'muted small' }, 'Cuando un espectador llega a las monedas de un rango durante el directo, el overlay «Subida de rango» lo anuncia.'), box, urlBox('rankup.html'));
};

// ===================================================================== widgets en Inicio
function renderHomeWidgets() {
  const host = $('#homeWidgets'); if (!host) return;
  const p = EXTRAS.poll || {}, f = EXTRAS.frenzy || {}, b = EXTRAS.bonus || {};
  host.replaceChildren(
    el('div', { class: 'card' }, el('div', { class: 'card-head' }, el('h2', {}, 'Victorias y derrotas'), el('span', { class: 'tag' }, 'Alt + = / Alt + −')), winsCard(true)),
    el('div', { class: 'card' }, el('div', { class: 'card-head' }, el('h2', {}, 'Acciones rápidas')),
      el('div', { class: 'row wrap' },
        el('button', { class: 'btn soft', onclick: safe(async () => { await loadFX(); const q = FX.polls[0]; if (!q) return go('tools'); await post('/api/poll/start', q); toast('Encuesta abierta', 'ok'); }) }, p.active ? 'Encuesta abierta' : 'Abrir encuesta'),
        el('button', { class: 'btn soft', onclick: safe(async () => { await loadFX(); await post('/api/frenzy/start', FX.frenzy); }) }, f.active ? `⚡ ${fmt(f.likes)}/${fmt(f.target)}` : 'Sprint de likes'),
        el('button', { class: 'btn soft', onclick: safe(() => post('/api/bonus/start', { mult: 2, seconds: 60 })) }, b.active ? 'Puntos dobles activos' : 'Puntos dobles 60 s'),
        el('button', { class: 'btn soft', onclick: safe(() => post('/api/captcha/start', { type: 'random' })) }, 'Captcha'),
        el('button', { class: 'btn soft', onclick: safe(async () => { await loadFX(); await post('/api/spinner/test', { id: (FX.spinners[0] || {}).id }); }) }, 'Ruleta de rareza'))));
}
function paintExtras() {
  const w = EXTRAS.wins || {};
  for (const [id, v] of [['hwWin', w.win], ['hwLose', w.lose], ['twWin', w.win], ['twLose', w.lose]]) { const e = document.getElementById(id); if (e) e.textContent = v || 0; }
  const pl = $('#pollLive'), p = EXTRAS.poll;
  if (pl && p && p.options) { const tot = p.total || 0; pl.replaceChildren(el('b', {}, p.question), ...p.options.map((o, i) => el('div', { class: 'poll-row' }, el('span', {}, `${i + 1}. ${o.text}`), el('div', { class: 'poll-bar' }, el('i', { style: `width:${tot ? o.votes / tot * 100 : 0}%` })), el('b', {}, fmt(o.votes))))); const st = $('#pollState'); if (st) st.textContent = p.active ? 'Abierta' : (p.winner ? 'Ganó: ' + p.winner.text : 'Cerrada'); }
  const fl = $('#frenzyLive'), f = EXTRAS.frenzy; if (fl) fl.textContent = f && f.target ? `${fmt(f.likes)} / ${fmt(f.target)}${f.active ? '' : f.done ? ' ✔' : ''}` : '—';
}
LTX.onMsg.push(m => { if (m.kind === 'extras') { const first = !EXTRAS.wins; EXTRAS = m.extras || {}; if (first) renderHomeWidgets(); paintExtras(); } });
api('GET', '/api/extras').then(x => { EXTRAS = x; renderHomeWidgets(); paintExtras(); }).catch(() => renderHomeWidgets());
setInterval(() => { if ($('#view-home')?.classList.contains('active')) renderHomeWidgets(); }, 15000);

// ===================================================================== nueva pantalla de Overlays
OV_SKIN.push(['minimal', 'Minimalista'], ['aurora', 'Aurora (degradado animado)'], ['sticker', 'Pegatina (blanco con borde)'], ['broadcast', 'Retransmisión (TV)']);
Object.assign(OV_SIZE, { 'rankup.html': [560, 230], 'poll.html': [460, 420], 'bigift.html': [600, 520], 'spotlight.html': [380, 230], 'frenzy.html': [540, 222], 'streak.html': [580, 110], 'topgift.html': [300, 330],
  'pk.html': [660, 170], 'smartbar.html': [900, 80], 'wins.html': [580, 80], 'followers.html': [700, 142], 'mchud.html': [620, 80], 'bonus.html': [540, 90], 'captcha.html': [440, 540], 'spinner.html': [780, 250],
  'retos.html': [480, 420], 'juego.html': [660, 430], 'clanes.html': [480, 430], 'tienda.html': [440, 470], 'avisos.html': [540, 134], 'mascota.html': [420, 480], 'jefe.html': [660, 460], 'carrera.html': [740, 440], 'mapa.html': [680, 530], 'muro.html': [780, 640], 'fidelidad.html': [496, 720], 'fidelidad.html#juntos': [956, 720], 'creditos.html': [1920, 1080], 'espera.html': [1920, 1080], 'duelo.html': [1920, 1080],
  'board.html': [350, 620], 'notify.html': [460, 120], 'timervalues.html': [444, 190], 'timer.html': [400, 250], 'days.html': [420, 190], 'days.html#pill': [380, 130], 'days.html#big': [320, 320], 'days.html#cal': [290, 310], 'serverip.html': [560, 270], 'serverip.html#bar': [1080, 110], 'serverip.html#rota': [560, 120], 'serverip.html#minimal': [520, 250],
  'destacado.html': [744, 250], 'destacado.html#barra': [1144, 170], 'energia.html': [648, 142], 'energia.html#vertical': [160, 520], 'energia.html#fina': [648, 90], 'reloj.html': [350, 170], 'reloj.html#pill': [400, 90], 'qr.html': [360, 430], 'qr.html#lado': [584, 250], 'qr.html#solo': [360, 360], 'horario.html': [480, 480], 'goals.html': [540, 240], 'dashboard.html': [1200, 680] });
// Opciones propias de cada overlay (parámetros que se guardan con su diseño).
const SI_NO = [['1', 'Sí'], ['0', 'No']], SEGUN = [['', 'Según el diseño'], ['1', 'Sí'], ['0', 'No']], CUANTOS = (...l) => l.map(n => [String(n), String(n)]);
const OV_OPTS = {
  'retos.html': [['n', 'Cuántos se ven', CUANTOS(5, 3, 4, 6, 8, 10)], ['hechos', 'Los que ya hiciste', [['1', 'Mostrar tachados'], ['0', 'Quitar']]]],
  'juego.html': [['juego', 'Vista previa', [['', 'Van pasando'], ['trivia', 'Trivia'], ['ahorcado', 'Ahorcado'], ['numero', 'Adivina el número']]]],
  'clanes.html': [['de', 'Puntos', [['live', 'De este live'], ['total', 'De siempre']]], ['n', 'Cuántos clanes', CUANTOS(5, 3, 4, 6, 8)], ['pie', 'Explicar cómo entrar', SI_NO]],
  'tienda.html': [['n', 'Premios por página', CUANTOS(6, 3, 4, 5, 8, 10)]],
  'avisos.html': [['quita', 'Qué avisa', [['', 'Todo'], ['compra,clan,cadena,clip', 'Solo logros y rachas'], ['racha,compra,clan,cadena,clip', 'Solo logros'], ['logro,racha,clan,cadena,clip', 'Solo la tienda'], ['clip', 'Todo menos los clips']]], ['seg', 'Duración', [['5', '5 s'], ['3', '3 s'], ['4', '4 s'], ['7', '7 s'], ['10', '10 s']]]],
  'mascota.html': [['ficha', 'Nombre y nivel', [['1', 'Mostrar'], ['0', 'Solo la mascota']]]],
  'jefe.html': [['view', 'Vista', [['', 'Completa'], ['barra', 'Solo la barra de vida']]], ['top', 'Los que más pegan', [['1', 'Mostrar'], ['0', 'Ocultar']]]],
  'carrera.html': [['n', 'Calles', CUANTOS(6, 2, 3, 4, 5)]],
  'fidelidad.html': [['style', 'Qué enseña', [['', 'Las dos listas, por turnos'], ['juntos', 'Las dos listas, a la vez'], ['tiempo', 'Solo más tiempo'], ['coins', 'Solo quién dona más'], ['lives', 'Solo más lives'], ['todo', 'Las tres listas, por turnos']]], ['de', 'De cuándo', [['', 'Desde siempre'], ['mes', 'Este mes'], ['semana', 'Esta semana'], ['live', 'Este live']]], ['n', 'Cuántas personas', CUANTOS(30, 10, 15, 20, 50, 100)], ['filas', 'Cuántas a la vez', CUANTOS(10, 5, 6, 8, 12, 15)], ['cada', 'Pasa cada', [['8', '8 s'], ['5', '5 s'], ['12', '12 s'], ['20', '20 s'], ['30', '30 s']]]],
  'muro.html': [['de', 'Quiénes salen', [['live', 'Los de este live'], ['siempre', 'Los de siempre']]], ['n', 'Cuántas fotos', CUANTOS(30, 12, 20, 40, 60, 80)], ['valor', 'Monedas', [['1', 'Mostrar'], ['0', 'Ocultar']]]],
  'creditos.html': [['cuando', 'Cuándo empiezan', [['boton', 'Cuando pulso «Lanzar»'], ['escena', 'Al mostrar la escena en OBS']]], ['vel', 'Velocidad', [['normal', 'Normal'], ['lenta', 'Lenta'], ['rapida', 'Rápida']]], ['fondo', 'Fondo oscuro', SI_NO], ['final', 'Última frase', 'text', '', '¡Hasta el próximo live!']],
  'espera.html': [['sub', 'Segunda línea', 'text', '', 'Ponte cómodo, ya casi estamos'], ['min', 'Cuenta atrás', [['', 'La normal'], ['0', 'Sin cuenta atrás'], ['1', '1 minuto'], ['2', '2 minutos'], ['3', '3 minutos'], ['5', '5 minutos'], ['10', '10 minutos'], ['15', '15 minutos'], ['30', '30 minutos']]], ['hora', 'O hasta una hora', 'text', '', '21:00'], ['ya', 'Al llegar a cero', 'text', '', '¡Ya empezamos!'], ['fondo', 'Fondo', [['', 'El normal'], ['estrellas', 'Estrellas'], ['ondas', 'Ondas'], ['luces', 'Luces'], ['nada', 'Transparente']]], ['redes', 'Tus redes', [['1', 'Mostrar'], ['0', 'Ocultar']]]],
  'chat.html': [['design', 'Diseño', [['tiktok', 'Como en TikTok'], ['bubbles', 'Burbujas'], ['panel', 'Panel']]], ['avatars', 'Fotos', SI_NO], ['only', 'De qué plataforma', [['', 'De todas'], ['tiktok', 'Solo TikTok'], ['kick', 'Solo Kick'], ['twitch', 'Solo Twitch']]],
    ['badges', 'Insignias', [['1', 'Mostrar'], ['0', 'Ocultar todas']]], ['niv', 'Nivel de donador', SI_NO], ['fan', 'Club de fans (Quiéreme)', [['2', 'Nivel y nombre'], ['1', 'Nivel'], ['0', 'No']]], ['rol', 'MOD, SUB y demás', SI_NO], ['topn', 'TOP 1, 2 y 3 del live', SI_NO],
    ['resp', 'Respuestas a comandos', SI_NO], ['sti', 'Stickers', SI_NO], ['pin', 'Mensaje fijado', SI_NO], ['sube', 'Subidas de nivel', SI_NO], ['gifts', 'Regalos y subs entre los mensajes', SEGUN], ['sig', 'Seguir y compartir', SEGUN], ['likes', 'Likes', SEGUN],
    ['join', 'Quién entra al live', [['', 'Sí, abajo del todo'], ['linea', 'Entre los mensajes'], ['0', 'No']]], ['joinq', 'A quién se enseña al entrar', [['', 'A todos'], ['nivel', 'Solo con nivel o Quiéreme']]], ['joind', 'Sus lives, horas y monedas', SI_NO], ['joinn', 'Cuántas personas a la vez', CUANTOS(1, 2, 3, 4, 5)],
    ['combo', 'Regalos arriba, con el combo en vivo', SI_NO], ['combon', 'Regalos a la vez', CUANTOS(1, 2, 3, 4, 5), '3'],
    ['max', 'Mensajes en pantalla', CUANTOS(5, 7, 8, 9, 12), '8'], ['text', 'Texto', [['m', 'Normal'], ['s', 'Pequeño'], ['l', 'Grande']]]],
  'top.html': [['view', 'Vista', [['podium', 'Podio'], ['list', 'Lista'], ['bars', 'Barras (proporcionales al #1)'], ['grid', 'Rejilla'], ['row', 'En fila'], ['single', 'Solo el #1 (grande)'], ['compact', 'Texto compacto'], ['deco', 'Decorado']]], ['n', 'Cuántos puestos', Array.from({ length: 20 }, (_, i) => [String(i + 1), 'Top ' + (i + 1)]), '6'], ['notitle', 'Título', [['0', 'Mostrar'], ['1', 'Ocultar']]], ['empty', 'Puestos vacíos', [['1', 'Mostrar'], ['0', 'Ocultar']]]],
  'jar.html': [['mode', 'Modo', [['classic', 'Clásico'], ['merge', '2048 (iguales se fusionan)'], ['price', 'Por precio']]], ['jar', 'Recipiente', [['1', 'Tarro'], ['2', 'Botella'], ['3', 'Pecera']]], ['full', 'Al llenarse', [['keep', 'Se quedan dentro'], ['spill', 'Rebosan']]], ['gsize', 'Tamaño de los regalos', [['m', 'M'], ['s', 'S'], ['l', 'L']]]],
  'buddies.html': [['type', 'Personajes', [['avatars', 'Fotos'], ['animals', 'Animales'], ['minecraft', 'Criaturas'], ['heroes', 'Héroes']]], ['max', 'Cuántos', [['5', '5'], ['8', '8'], ['10', '10']]]],
  'rankup.html': [['layout', 'Formato', [['landscape', 'Horizontal'], ['portrait', 'Vertical']]], ['stay', 'Duración', [['4', '4 s'], ['6', '6 s'], ['10', '10 s']]]],
  'poll.html': [['keep', 'Resultado visible', [['8', '8 s'], ['15', '15 s'], ['30', '30 s']]]],
  'bigift.html': [['min', 'A partir de (monedas)', [['99', '99'], ['299', '299'], ['999', '999'], ['4999', '4.999']]], ['stay', 'Duración', [['4', '4 s'], ['6', '6 s'], ['10', '10 s']]]],
  'spotlight.html': [['rest', 'Mostrar #2 y #3', [['1', 'Sí'], ['0', 'No']]]],
  'frenzy.html': [['keep', 'Resultado visible', [['6', '6 s'], ['12', '12 s']]]],
  'streak.html': [['window', 'La racha se corta tras', [['30', '30 s'], ['60', '60 s'], ['120', '120 s']]], ['base', 'Monedas del nivel 1', [['200', '200'], ['500', '500'], ['1000', '1.000']]]],
  'topgift.html': [['type', 'Qué muestra', [['gift', 'Regalo más caro'], ['combo', 'Combo más largo']]]],
  'battle.html': [['wait', 'Sin batalla en marcha', [['1', 'Mostrar los equipos'], ['0', 'Ocultar']]]],
  'pk.html': [['mode', 'Origen', [['auto', 'Batalla PK de TikTok (automático)'], ['teams', 'Batalla de regalos de LiveTok']]], ['boost', 'Barra mínima para el que pierde', [['1', 'Sí'], ['0', 'No']]]],
  'smartbar.html': [['layout', 'Diseño', [['horizontal', 'Horizontal'], ['vertical', 'Vertical (pila)'], ['tiles', 'Vertical (mosaico)']]], ['parts', 'Partes', [['live,followers,coins,wins', 'Directo · seguidores · monedas · victorias'], ['live,timer,top,coins,likes,followers,subs,wins', 'Todo'], ['timer,coins,likes', 'Temporizador · monedas · likes'], ['top,toplike,viewers', 'Tops y espectadores']]]],
  'wins.html': [['style', 'Estilo', [['bar', 'Barra victorias/derrotas'], ['fraction', 'Fracción']]], ['look', 'Aspecto (fracción)', [['classic', 'Clásico'], ['kawaii', 'Kawaii'], ['led', 'LED']]], ['net', 'Contar', [['0', 'Victorias'], ['1', 'Victorias − derrotas']]]],
  'followers.html': [['layout', 'Diseño', [['horizontal', 'Fila'], ['vertical', 'Columna']]], ['limit', 'Cuántos', [['5', '5'], ['8', '8'], ['10', '10']]]],
  'mchud.html': [['look', 'Aspecto', [['glass', 'Cristal'], ['pixel', 'Bloque (Minecraft)']]], ['limit', 'Minutos objetivo', [['5', '5'], ['10', '10'], ['15', '15'], ['30', '30']]]],
  'spinner.html': [['screen', 'Pantalla', [1, 2, 3, 4, 5, 6, 7, 8].map(n => [String(n), 'Pantalla ' + n])]],
  'captcha.html': [['type', 'Vista previa', CAPTCHAS.slice(1)]],
  'board.html': [['hero', 'Banner del último regalo', [['1', 'Sí'], ['0', 'No']]], ['limit', 'Regalos', [['6', '6'], ['10', '10'], ['15', '15']]]],
  'notify.html': [['types', 'Eventos', [['follow,share,subscribe', 'Todos'], ['follow', 'Solo seguidores'], ['subscribe', 'Solo suscripciones'], ['share', 'Solo compartidos']]], ['stay', 'Duración', [['3', '3 s'], ['4', '4 s'], ['6', '6 s']]]],
  'timer.html': [['style', 'Estilo', [['card', 'Tarjeta'], ['pill', 'Píldora'], ['big', 'Grande'], ['ring', 'Anillo de progreso'], ['digital', 'Digital (LED)'], ['minimal', 'Mínimo']]], ['adds', 'Avisos «+5 s · quién»', [['1', 'Sí'], ['0', 'No']]], ['who', 'Nombre de quien suma', [['1', 'Sí'], ['0', 'No']]], ['low', 'Rojo cuando quede', [['60', '1 min'], ['300', '5 min'], ['30', '30 s'], ['0', 'Nunca']]]],
  'days.html': [['sub', 'Segunda línea', 'text', '', 'de {total}'], ['style', 'Estilo', [['card', 'Tarjeta'], ['pill', 'Píldora'], ['big', 'Número gigante'], ['cal', 'Hoja de calendario'], ['digital', 'Digital (LED)'], ['minimal', 'Solo texto']]], ['bar', 'Barra de avance', [['1', 'Sí'], ['0', 'No']]]],
  'serverip.html': [['ver', 'Se muestra', [['', 'Java y Bedrock'], ['java', 'Solo Java'], ['bedrock', 'Solo Bedrock']]], ['java', 'IP de Java', 'text', '', 'play.tuserver.com'], ['jp', 'Puerto de Java', 'text', '', 'Vacío si no tiene'], ['bedrock', 'IP de Bedrock', 'text', '', 'bedrock.tuserver.com'], ['bp', 'Puerto de Bedrock', 'text', '', '19132'], ['pie', 'Línea de abajo', 'text', '', 'Versión 1.21'], ['style', 'Estilo', [['card', 'Tarjeta'], ['bar', 'Barra'], ['rota', 'Una y luego la otra'], ['minimal', 'Sin fondo']]], ['seg', 'Cambia cada (una y otra)', [['6', '6 s'], ['4', '4 s'], ['10', '10 s'], ['15', '15 s']]]],
  'destacado.html': [['style', 'Estilo', [['card', 'Tarjeta'], ['barra', 'Rótulo ancho'], ['globo', 'Bocadillo']]]],
  'energia.html': [['style', 'Forma', [['barra', 'Tumbada'], ['vertical', 'De pie'], ['fina', 'Solo la barra']]], ['lleno', 'Al llenarse pone', 'text', '', '¡A TOPE!']],
  'reloj.html': [['a', 'Hora de la cuenta atrás', 'text', '', '21:30'], ['ya', 'Al llegar a cero', 'text', '', '¡Ya!'], ['f12', 'Formato', [['0', '24 horas'], ['1', '12 horas (a. m. y p. m.)']]], ['seg', 'Segundos', [['', 'Lo normal'], ['1', 'Mostrar'], ['0', 'Ocultar']]], ['fecha', 'Fecha', [['0', 'No'], ['1', 'Sí']]], ['style', 'Estilo', [['card', 'Tarjeta'], ['pill', 'Píldora'], ['minimal', 'Sin fondo'], ['digital', 'Digital (LED)']]]],
  'qr.html': [['url', 'Tu enlace (o varios, separados por un espacio)', 'text', '', '@tuusuario o una web'], ['pie', 'Línea de abajo', 'text', '', 'El enlace, si lo dejas vacío'], ['style', 'Estilo', [['card', 'Tarjeta'], ['lado', 'Apaisado'], ['solo', 'Solo el código']]], ['seg', 'Con varios, cambia cada', [['10', '10 s'], ['6', '6 s'], ['15', '15 s'], ['30', '30 s']]]],
  'horario.html': [['view', 'Se muestra', [['semana', 'Toda la semana'], ['proximo', 'Solo el próximo live']]], ...[['lu', 'Lunes', '20:00'], ['ma', 'Martes', 'Vacío si no hay live'], ['mi', 'Miércoles', '20:00 Minecraft'], ['ju', 'Jueves', ''], ['vi', 'Viernes', '21:00'], ['sa', 'Sábado', ''], ['do', 'Domingo', '']].map(([k, n, p]) => [k, n, 'text', '', p]), ['no', 'Días sin live', [['0', 'Ocultar'], ['1', 'Mostrar «Descanso»']]], ['pie', 'Línea de abajo', 'text', '', 'Hora de México']],
  'timervalues.html': [['mode', 'Modo', [['cycle', 'Uno a uno (recuadro)'], ['list', 'Lista'], ['grid', 'Rejilla'], ['ticker', 'Cinta en movimiento']]], ['trans', 'Transición', [['dissolve', 'Difuminado'], ['fade', 'Fundido'], ['slide', 'Deslizar'], ['up', 'Subir'], ['flip', 'Giro'], ['zoom', 'Zoom'], ['blur', 'Desenfoque'], ['wipe', 'Barrido (se borra)'], ['none', 'Sin transición']]], ['every', 'Tiempo por valor', [['3', '3 s'], ['2', '2 s'], ['4', '4 s'], ['5', '5 s'], ['8', '8 s']]], ['clock', 'Temporizador arriba', [['0', 'No'], ['1', 'Sí']]], ['max', 'Valores (lista/rejilla)', [['8', '8'], ['4', '4'], ['6', '6'], ['10', '10'], ['12', '12']]], ['dots', 'Puntos de posición', [['1', 'Sí'], ['0', 'No']]]],
  'goal.html': [['style', 'Estilo', [['1', 'Barra morada'], ['2', 'Neón'], ['3', 'Píldora'], ['4', 'Círculo']]], ['mode', 'Modo', [['', 'Progreso'], ['countdown', 'Cuenta atrás (faltan…)']]]],
  'goals.html': [['design', 'Diseño', [['stacked', 'Apiladas'], ['strip', 'Tira']]], ['goals', 'Metas', [['coins:1000,gift:Rose:100,follows:50', 'Monedas · Rosas · Seguidores'], ['coins:5000,likes:10000', 'Monedas · Likes'], ['follows:100,subs:10,shares:50', 'Seguidores · Suscripciones · Compartidos']]], ['onreach', 'Al llegar', [['raise', 'Subir la meta'], ['restart', 'Volver a empezar'], ['stay', 'Quedarse llena']]]],
};
// Título o texto de arriba de cada overlay (parámetro de la URL y texto por defecto).
const OV_TITLE = {
  'retos.html': ['title', 'RETOS DEL LIVE'], 'clanes.html': ['title', 'GUERRA DE CLANES'], 'tienda.html': ['title', 'TIENDA DE PUNTOS'], 'carrera.html': ['title', 'CARRERA DE LIKES'], 'mapa.html': ['title', 'DESCUBRE EL MAPA'], 'muro.html': ['title', 'GRACIAS A QUIENES APOYAN HOY'], 'fidelidad.html': ['title', 'RANKING DE FIDELIDAD'], 'creditos.html': ['title', '¡GRACIAS POR ESTAR!'], 'espera.html': ['title', 'EMPEZAMOS PRONTO'],
  'timervalues.html': ['title', '⏳ Subathon'], 'timer.html': ['label', 'Subathon'], 'days.html': ['text', 'DÍA {dia}', 'Texto'], 'serverip.html': ['title', 'ENTRA A JUGAR'], 'top.html': ['title', 'Top donadores'], 'followers.html': ['title', 'NUEVOS SEGUIDORES'],
  'frenzy.html': ['title', '¡Sprint de likes!'], 'menu.html': ['title', '🎁 ¡Mándame un regalo y pasa esto!'], 'spotlight.html': ['label', 'Top donador'], 'streak.html': ['title', 'RACHA DE REGALOS'],
  'energia.html': ['title', 'Energía', 'Nombre'], 'qr.html': ['title', 'ESCANÉAME'], 'horario.html': ['title', 'HORARIO DE LIVES'], 'topgift.html': ['title', 'Top Regalo'], 'bonus.html': ['label', 'PUNTOS Y TIEMPO DOBLES'], 'card.html': ['label', 'Último…'],
};
// Ajustes que se cambian dentro del editor de un overlay (no son parámetros).
const OV_PANEL = { 'serverip.html': () => el('p', { class: 'muted small' }, 'Rellena solo la que uses. Si el servidor está en tu casa, no pongas la IP de tu casa: la vería todo el live. Usa la dirección de tu hosting o de un túnel.'), 'days.html': () => LT_daysPanel(), 'battle.html': () => LT_battlePanel() };
const OV_ACCENTS = ['', '#a855f7', '#ec4899', '#ef4444', '#f59e0b', '#10b981', '#22d3ee', '#3b82f6'];
// Botón «Probar»: qué evento de prueba manda cada overlay.
const regalo = (gift, count = 1) => () => post('/api/simulate', { type: 'gift', gift, count });
const OV_TEST = {
  'serverip.html': null, 'fidelidad.html': null, 'reloj.html': null, 'qr.html': null, 'horario.html': null,
  'destacado.html': () => post('/api/destaca', { user: { nick: 'Ana' }, comment: '¡Hola! Este es un mensaje destacado de prueba', seconds: 8 }), 'energia.html': regalo('Rose', 10),
  'retos.html': regalo('Rose', 10), 'juego.html': () => post('/api/juego/azar'), 'clanes.html': () => post('/api/simulate', { type: 'gift', gift: 'Rose', count: 10 }), 'tienda.html': () => post('/api/tienda/prueba', { id: (FX?.tienda?.list || []).find(x => x.on !== false)?.id }),
  'avisos.html': () => post('/api/tienda/prueba', { id: (FX?.tienda?.list || []).find(x => x.on !== false)?.id }), 'mascota.html': regalo('Rose', 5), 'jefe.html': regalo('Corgi'), 'duelo.html': () => post('/api/duelo', { op: 'probar', eq: Math.random() * 2 | 0, que: 'regalo' }), 'carrera.html': () => post('/api/simulate', { type: 'like', count: 50 }), 'mapa.html': regalo('Corgi'), 'muro.html': regalo('Rose', 5),
  'creditos.html': () => post('/api/escena/creditos', { op: 'lanza' }), 'espera.html': () => toast('Ponla en una escena aparte de OBS: la cuenta atrás empieza al mostrarla'),
  'rankup.html': () => post('/api/simulate', { type: 'gift', gift: 'Corgi', count: 2 }), 'bigift.html': () => post('/api/simulate', { type: 'gift', gift: 'Galaxy', count: 1 }),
  'poll.html': () => post('/api/poll/start', { question: '¿Encuesta de prueba?', seconds: 30, options: [{ text: 'Sí' }, { text: 'No' }, { text: 'Puede' }] }),
  'frenzy.html': () => post('/api/frenzy/start', { target: 500, seconds: 20 }), 'bonus.html': () => post('/api/bonus/start', { mult: 2, seconds: 30 }),
  'captcha.html': () => post('/api/captcha/start', { type: 'random', window: false }), 'spinner.html': () => post('/api/spinner/test', { id: (FX?.spinners?.[0] || {}).id }),
  'wins.html': () => post('/api/wins', { op: 'win' }), 'mchud.html': () => post('/api/wins', { op: 'win' }),
  'followers.html': () => post('/api/simulate', { type: 'follow' }), 'notify.html': () => post('/api/simulate', { type: ['follow', 'share', 'subscribe'][Math.random() * 3 | 0] }),
  'chat.html': async () => {
    const al = a => a[Math.random() * a.length | 0], nivel = al([3, 12, 18, 24, 33, 41]);
    await post('/api/simulate', { type: 'chat', nick: 'Ana', comment: '¡Hola desde la prueba! 💜', gifterLevel: nivel, fanLevel: al([2, 8, 15, 26, 34]), fanClub: 'Mi club', moderator: true });
    await post('/api/simulate', { type: 'chat', nick: 'Luis', comment: 'qué buen live @Ana', gifterLevel: al([1, 7, 21]), subscriber: true });
    await post('/api/simulate', { type: 'join', nick: 'Sofi', gifterLevel: al([9, 22, 36]), fanLevel: al([4, 17, 28]), fanClub: 'Mi club', follower: true });
    await post('/api/simulate', { type: 'join', nick: 'Mateo' });
    await post('/api/simulate', { type: 'sube', que: 'don', nivel: nivel + 1, nick: 'Ana', gifterLevel: nivel + 1 });
    await post('/api/respuestas/prueba');
  },
  'info.html': () => post('/api/respuestas/prueba'),
  'timer.html': async () => { await post('/api/timer/start'); await post('/api/simulate', { type: 'gift', gift: 'Rose', count: 3 }); },
  'battle.html': async () => { if (!FX) await loadFX(); if (!FXS.battle?.active) await post('/api/battle/start', { seconds: 30 }); for (const t of FX.battle.teams.filter(t => t.gift)) await post('/api/simulate', { type: 'gift', gift: giftByName(t.gift, t.giftCoins)?.id || t.gift, count: 1 + Math.random() * 9 | 0 }); },
  'match.html': async () => { await post('/api/match/start', { title: FX?.match?.title, seconds: 30 }); for (const count of [3, 7, 5]) await post('/api/simulate', { type: 'gift', gift: 'Rose', count }); },
  'timervalues.html': async () => { await post('/api/timer/start'); await post('/api/simulate', { type: 'follow' }); },
};
const OV_TEST_DEFAULT = () => post('/api/simulate', { type: 'gift', gift: 'Rose', count: 5 });
const NEW_OV = new Set(['fidelidad.html', 'destacado.html', 'energia.html', 'reloj.html', 'qr.html', 'horario.html', 'serverip.html', 'duelo.html', 'retos.html', 'juego.html', 'clanes.html', 'tienda.html', 'avisos.html', 'mascota.html', 'jefe.html', 'carrera.html', 'mapa.html', 'muro.html', 'creditos.html', 'espera.html', 'rankup.html', 'poll.html', 'bigift.html', 'spotlight.html', 'frenzy.html', 'streak.html', 'topgift.html', 'pk.html', 'smartbar.html', 'wins.html', 'followers.html', 'mchud.html', 'bonus.html', 'captcha.html', 'spinner.html', 'board.html', 'notify.html', 'goals.html', 'dashboard.html', 'timervalues.html', 'timer.html', 'days.html']);
let ovCat = 'all';
/** Todos los overlays por grupos: [id, título, [[nombre, qué hace, ruta], …]]. */
function ovGroups() {
  return [
    ['alerts', 'Alertas y acciones', [
      ['🔔 Alertas, efectos, ruleta y jumpscares', 'Imprescindible. Pantalla 1 (en Ajustes tienes las 8 pantallas).', 'alerts.html'],
      ['💥 Regalo grande a pantalla completa', 'Los regalos caros ocupan la pantalla con su contador ×N, rayos y chispas.', 'bigift.html'],
      ['🔔 Avisos de seguidores y suscripciones', 'Tarjeta compacta con un color por evento.', 'notify.html'],
      ['Avisos de logros, rachas y tienda', 'Una tarjeta cuando alguien consigue un logro, mantiene su racha, canjea un premio o entra en un clan.', 'avisos.html'],
      ['🎖 Subida de rango', 'Anuncia cuando alguien llega a Bronce, Plata, Oro… por las monedas del directo (los rangos se ajustan en Dinámicas).', 'rankup.html'],
      ['🎁 Menú de regalos', 'Todo lo que pueden mandarte, en iconos «regalo = acción» (sale de tus reglas activas). ?from=1&to=8 · ?tile=200 · ?coins=1 · ?style=lista', 'menu.html'],
      ['📋 Tablero de regalos', 'Lista vertical: qué hace cada regalo, cuántas veces se activó y quién lo mandó.', 'board.html'],
      ['🎰 Ruleta de rareza', 'Cofre de botín: el premio sale según su rareza (Dinámicas → Ruletas de rareza).', 'spinner.html'],
      ['🤖 Captcha de castigo', 'Un regalo te pone un captcha que tienes que resolver para seguir jugando.', 'captcha.html'],
      ['🧾 Respuestas a comandos', 'Lo que contesta LiveTok a !puntos, !dar, la ruleta, las canciones…', 'info.html?mode=commands'],
      ['🪪 Tarjeta de usuario', 'Aparece cuando alguien escribe !puntos.', 'info.html?mode=user'],
      ['✨ Animación de puntos', 'Foto del espectador y los puntos que gana.', 'info.html?mode=points'],
      ['🔁 Interacciones', 'Muestra por turnos qué hace cada regalo según tus reglas.', 'interactions.html']]],
    ['chat', 'Chat y eventos', [
      ['💬 Chat', 'El chat de TikTok, Kick y Twitch junto, como se ve en TikTok: el nivel y el club de cada persona, los regalos con su combo arriba y quién acaba de entrar abajo. También stickers, el mensaje fijado y las respuestas a comandos como !puntos.', 'chat.html'],
      ['Mensaje destacado', 'Enseña en grande el mensaje que elijas del chat, con «Mostrar en pantalla» en Directo o en el chat flotante.', 'destacado.html'],
      ['📜 Feed de eventos', 'Lista animada de regalos, seguidores y chat.', 'feed.html'],
      ['🗳 Encuesta por chat', 'Votan escribiendo 1, 2, 3… con barras y cuenta atrás.', 'poll.html'],
      ['😀 Emojis voladores', 'Los emojis del chat cruzan la pantalla.', 'fx.html?type=emoji'],
      ['❤ Fuente de likes', 'Corazones que suben con cada like.', 'fx.html?type=likes'],
      ['🎆 Fuegos artificiales', 'Explotan con cada regalo.', 'fx.html?type=fireworks'],
      ['🚀 Cañón de regalos', 'La foto del donante sale disparada con su regalo.', 'fx.html?type=cannon'],
      ['❄ Nieve', 'Nieve suave continua.', 'fx.html?type=snow'],
      ['🧑‍🤝‍🧑 Compañeros', 'Los mejores donadores pasean por la pantalla y hablan (fotos, animales, criaturas o héroes).', 'buddies.html'],
      ['🫙 Tarro de regalos', 'Los regalos caen y se amontonan. Modos clásico, 2048 y por precio.', 'jar.html'],
      ['🖥 Dashboard', 'Estadísticas, top, regalos, eventos y chat en una pantalla (ideal para un segundo monitor).', 'dashboard.html']]],
    ['ranks', 'Rankings y últimos', [
      ['💎 Top donadores', 'Podio, lista, barras, rejilla, fila, solo el #1 o texto: de Top 1 a Top 20.', 'top.html'],
      ['❤ Top likes', 'Para el likeatón.', 'top.html?mode=likes'],
      ['🏆 Ranking de puntos', 'Puntos de todos los lives.', 'top.html?mode=points'],
      ['Top de la semana', 'Quién apoyó más desde el lunes, sumando todos tus lives.', 'top.html?mode=semana'],
      ['Top del mes', 'Quién apoyó más este mes.', 'top.html?mode=mes'],
      ['Top de siempre', 'Todas las monedas desde que usas LiveTok.', 'top.html?mode=siempre'],
      ['Ranking de fidelidad', 'El top 30 de donadores y el top 30 de quién pasa más tiempo en tus lives, por turnos o a la vez.', 'fidelidad.html'],
      ['Muro de donadores', 'Las fotos de quienes te apoyan; quien más da sale más grande.', 'muro.html'],
      ['Guerra de clanes', 'Qué clan lleva más puntos. Se entra escribiendo !clan y un nombre.', 'clanes.html'],
      ['👑 Donante destacado', 'El #1 con el #2 y el #3 y cuánto les falta para pasarle.', 'spotlight.html'],
      ['🎁 Top regalo', 'El regalo más caro del directo.', 'topgift.html?type=gift'],
      ['🔥 Top combo', 'El combo más largo del directo.', 'topgift.html?type=combo'],
      ['🆕 Últimos seguidores', 'Fila de fotos de los últimos que te siguieron.', 'followers.html'],
      ...[['follow', '💜 Último seguidor'], ['gift', '🎁 Último regalo'], ['subscribe', '⭐ Último suscriptor'], ['share', '🔁 Último en compartir'], ['like', '❤ Último like'], ['chat', '💬 Último mensaje']].map(([k, n]) => [n, 'Se queda fijo con el último.', 'card.html?type=' + k]),
      ['👀 Espectadores', 'Contador con el pico de la sesión.', 'viewers.html'],
      ['💜 Seguidores', 'Seguidores totales de tu cuenta.', 'card.html?type=followers']]],
    ['goals', 'Metas, barras y herramientas', [
      ['📊 Metas apiladas', 'Varias metas a la vez: monedas, un regalo, seguidores, subs, likes…', 'goals.html'],
      ...S.goals.map(g => [`🎯 ${g.label}`, 'Barra de meta (estilos y cuenta atrás en «Metas»).', `goal.html?id=${encodeURIComponent(g.id)}`]),
      ['📈 Barra inteligente', 'Tiempo en directo, seguidores, monedas, likes, victorias… horizontal o vertical.', 'smartbar.html'],
      ['🏆 Victorias / derrotas', 'Barra o fracción. Se controla con Alt + = y Alt + − o desde Inicio.', 'wins.html'],
      ['Sprint de likes', 'Reto contrarreloj de likes con likes por segundo y top tapper.', 'frenzy.html'],
      ['🔥 Racha de regalos', 'Barra de niveles que sube con los regalos y se corta si paran.', 'streak.html'],
      ['Barra de energía', 'La llena el chat con regalos, likes y mensajes. Al completarla hay fiesta y salta la acción que elijas en Dinámicas.', 'energia.html'],
      ['Puntos dobles', 'Barra ×2 con cuenta atrás mientras dura la bonificación.', 'bonus.html'],
      ['⏳ Temporizador (subathon)', 'Cuenta atrás que alargan tus espectadores, con «+5 s · quién · por qué» y 6 estilos.', 'timer.html'],
      ['📅 Días del extensible', 'En qué día vas: «DÍA 3», «Día 3 de 30»… El texto lo escribes tú y el día cambia solo.', 'days.html'],
      ['📋 Valores del subathon (extensible)', 'Recuadro que enseña lo que suma o quita tiempo: «Seguidor = +10 s», «1 Galaxia = −1 h»… uno a uno con transición, en lista o en cinta.', 'timervalues.html'],
      ['🪂 Lluvia de puntos', 'Premios en pantalla para el chat.', 'drop.html'],
      ['Retos del live', 'Lo que prometes hacer al llegar a una meta, con su avance.', 'retos.html'],
      ['Tienda de puntos', 'Lo que el chat puede canjear y cuánto cuesta.', 'tienda.html'],
      ['🔨 Subasta', 'Ranking de pujas con regalos. Aparece al abrir la subasta en Herramientas.', 'match.html'],
      ['🎵 Canciones', 'Lo que suena y las canciones pedidas.', 'songs.html'],
      ['📣 Redes sociales', 'Tus redes rotando.', 'social.html'],
      ['Código QR', 'Para que abran tu enlace con el móvil: tu perfil, tu Discord, tu tienda…', 'qr.html'],
      ['Horario de tus lives', 'Qué días y a qué hora haces live, con el de hoy marcado. También puede enseñar solo el próximo.', 'horario.html'],
      ['Hora', 'La hora de tu PC, con la fecha si quieres.', 'reloj.html?que=hora'],
      ['Tiempo en directo', 'Cuánto llevas en este live.', 'reloj.html?que=live'],
      ['Cuenta atrás hasta una hora', 'Por ejemplo, lo que falta para las 21:30.', 'reloj.html?que=hasta']]],
    ['games', 'Juegos y batallas', [
      ['Chicas contra chicos', 'Dos equipos se empujan la pantalla con el chat, los likes y los regalos. Los equipos se eligen en Juegos.', 'duelo.html'],
      ['Jefe final', 'Los regalos y los likes le quitan vida. Al caer vuelve más fuerte y con otra piel.', 'jefe.html'],
      ['Mascota que crece', 'Come regalos, sube de nivel y cambia de forma. Se guarda de un live a otro.', 'mascota.html'],
      ['Carrera de avatares', 'Las fotos del chat corren con sus likes hasta la meta.', 'carrera.html'],
      ['Mapa por descubrir', 'Cada moneda destapa un trozo. Al completarlo sale otro distinto.', 'mapa.html'],
      ['Trivia, ahorcado y adivina el número', 'El chat juega escribiendo. Aparece solo mientras hay un juego.', 'juego.html'],
      ['🆚 Marcador PK', 'Batalla PK de TikTok automática (puntos, tiempo y mejores donantes) o tu batalla de regalos.', 'pk.html'],
      ['⚔ Batalla de regalos', 'Rosa contra GG, o los equipos y regalos que elijas. Empieza sola con el primer regalo de un equipo.', 'battle.html'],
      ['IP del servidor', 'La dirección de tu servidor de Minecraft para Java, para Bedrock o para las dos.', 'serverip.html'],
      ['⛏ HUD de supervivencia (Minecraft)', 'Tiempo, dos contadores (?a= y ?b= con el id de tus contadores) y victorias.', 'mchud.html']]],
    ['frames', 'Pantallas y marcos', [
      ['Empezamos pronto', 'Pantalla completa con cuenta atrás y tus redes.', 'espera.html?que=pronto'],
      ['Vuelvo enseguida', 'Para cuando te levantas un momento.', 'espera.html?que=vuelvo'],
      ['Gracias por venir', 'Pantalla para despedirte.', 'espera.html?que=fin'],
      ['Créditos finales', 'Los nombres de quienes donaron, dieron likes y te siguieron, como al final de una película.', 'creditos.html'], ...['Neón', 'Aurora', 'Píxel', 'Cristal', 'Retro', 'Mínimo'].map((n, i) => [`🖼 Marco ${n}`, 'Pon la cámara debajo. ?text=@tuusuario para la etiqueta.', `frame.html?style=${i + 1}&text=@${encodeURIComponent(S.settings.username || 'tuusuario')}`])]],
    ['obs', 'Para OBS', [['🧩 Dock de eventos', 'En OBS: Docks → Docks personalizados del navegador. Cambia ?id=2 para un segundo dock.', 'dock.html?id=1']]]
  ];
}
// Overlays iguales que solo cambian en qué muestran: una tarjeta con un selector.
const OV_VAR = [
  ['Lo último que pasó', 'Se queda en pantalla con la última persona que lo hizo.', /^card\.html\?type=(follow|gift|subscribe|share|like|chat)$/],
  ['Ranking', 'Quién va ganando: hoy, esta semana, este mes o siempre; por monedas, likes o puntos.', /^top\.html/],
  ['Pantalla de espera', 'Pantalla completa para el principio, los descansos y el final.', /^espera\.html/],
  ['Récords del live', 'El mejor regalo o el combo más largo.', /^topgift\.html/],
  ['Efectos en pantalla', 'Animaciones que reaccionan a tu live.', /^fx\.html/],
  ['Respuestas a comandos', 'Lo que contesta LiveTok cuando alguien usa un comando.', /^info\.html/],
  ['Reloj', 'La hora, cuánto llevas en directo o una cuenta atrás.', /^reloj\.html/],
  ['Marco de cámara', 'Pon tu cámara debajo. El texto se cambia en «Editar».', /^frame\.html/],
];
function ovItems(list) {
  const out = [], seen = new Map();
  for (const it of list) { const v = OV_VAR.find(v => v[2].test(it[2])); if (!v) { out.push(it); continue; } if (!seen.has(v)) { const g = { name: v[0], desc: v[1], list: [] }; seen.set(v, g); out.push(g); } seen.get(v).list.push(it); }
  return out;
}
function ovVariant(g, base, n) {
  const host = el('div', { class: 'ov-var' });
  const draw = i => { const [, desc, path] = g.list[i];
    host.replaceChildren(overlayCard(g.name, desc || g.desc, path, base, n, card => card.querySelector('h3').parentElement.after(el('select', { class: 'ov-que', 'aria-label': 'Qué muestra', onchange: e => draw(e.target.selectedIndex) }, g.list.map(([t], k) => el('option', { selected: k === i }, sinEmoji(t))))))); };
  draw(0); return host;
}
// Con el modo red: si OBS está en este mismo PC, la dirección interna no depende de la IP y no cambia nunca.
function ovWhere() {
  if (!S.lan?.enabled || !panelLocal) return null;
  const opt = (v, t) => el('button', { type: 'button', class: obsHere() === (v === '1') ? 'on' : '', onclick: () => { localStorage.setItem('lt_obs_aqui', v); renderOverlays(); } }, t);
  return el('div', { class: 'ov-all' }, el('span', {}, 'OBS o LIVE Studio está en:'), el('div', { class: 'seg' }, opt('0', 'Otro PC de mi red'), opt('1', 'Este mismo PC')));
}
function renderOverlays() {
  const base = overlayBase() + '/overlay/', G = ovGroups();
  const CAT = { alerts: 'Alertas', chat: 'Chat y efectos', ranks: 'Rankings', goals: 'Metas y barras', games: 'Batallas', frames: 'Marcos', obs: 'Para OBS' };
  const cats = [['all', 'Todos'], ...G.map(([k]) => [k, CAT[k]])];
  for (const g of G) g[2] = ovItems(g[2]);
  const total = G.reduce((a, g) => a + g[2].length, 0);
  const chips = el('div', { class: 'chips ov-cats' }, cats.map(([k, t]) => el('button', { class: k === ovCat ? 'on' : '', onclick: () => { ovCat = k; renderOverlays(); } }, t + (k === 'all' ? ` (${total})` : ` (${(G.find(g => g[0] === k) || [0, 0, []])[2].length})`))));
  let n = 0;
  $('#overlayGrid').replaceChildren(ovWhere(), ovAllBar(), chips, ...G.filter(([k]) => ovCat === 'all' || ovCat === k).flatMap(([, title, items]) => [el('h2', { class: 'ov-group' }, title), ...items.map(it => it.list ? ovVariant(it, base, n++) : overlayCard(sinEmoji(it[0]), it[1], it[2], base, n++))]));
}
// Recarga todos los overlays a la vez o solo uno (id). Los que OBS dejó en blanco solo se recuperan con la conexión de OBS.
const ovN = n => n === 1 ? '1 overlay recargado' : n + ' overlays recargados';
async function ovReload(b, id = '') {
  b.disabled = true;
  try {
    const r = await api('POST', '/api/overlays/recarga', { id });
    if (id && (r.obs || r.abiertos)) return toast('Overlay recargado', 'ok');
    if (r.obs) return toast(ovN(r.obs) + ' en OBS', 'ok');
    if (r.obs === 0) return toast(id ? 'Este overlay no está puesto en OBS ni abierto en otro programa.' : 'OBS está conectado, pero no tiene ningún overlay de LiveTok.', 'err');
    ovObs(r, b, id);
  } finally { b.disabled = false; }
}
function ovObs(r, b, id) {
  const o = S.settings.obs || {}, host = el('input', { value: o.host || '127.0.0.1' }), port = el('input', { type: 'number', value: o.port || 4455 }), pass = el('input', { type: 'password', value: o.password || '', autocomplete: 'off' });
  const d = el('dialog', { class: 'modal small', 'aria-labelledby': 'ovObsT' },
    el('div', { class: 'modal-head' }, el('h2', { id: 'ovObsT' }, id ? 'Conecta OBS para recargarlo' : 'Conecta OBS para recargarlos todos')),
    el('div', { class: 'modal-body' },
      el('p', {}, id ? 'Este overlay no está abierto o se quedó en blanco. Para recuperarlo, LiveTok tiene que pedírselo a OBS. Solo se configura una vez. En TikTok LIVE Studio, copia otra vez su URL.' : (r.abiertos ? ovN(r.abiertos) + ' de los que ya funcionaban. ' : '') + 'Para recuperar los que están en blanco, LiveTok tiene que pedírselo a OBS. Solo se configura una vez.'),
      r.error ? el('p', { class: 'muro-error' }, r.error) : null,
      el('ol', {}, el('li', {}, 'En OBS abre Herramientas → Ajustes del servidor WebSocket.'), el('li', {}, 'Marca «Habilitar servidor WebSocket» y pulsa «Mostrar información de conexión».'), el('li', {}, 'Copia la contraseña y pégala aquí.')),
      el('label', { class: 'field' }, 'Contraseña', pass),
      el('div', { class: 'row' }, el('label', { class: 'field' }, 'Dirección', host), el('label', { class: 'field' }, 'Puerto', port)),
      el('p', { class: 'muted small' }, 'Si OBS está en este PC, deja la dirección como está. Después, al abrir LiveTok se recuperan solos.')),
    el('div', { class: 'modal-foot' }, el('button', { class: 'btn ghost', onclick: () => d.close() }, 'Cancelar'), el('button', { class: 'btn primary', onclick: safe(async () => {
      const obs = { ...o, enabled: true, host: host.value.trim(), port: Number(port.value), password: pass.value };
      await api('PUT', '/api/settings', { obs }); S.settings.obs = obs; d.close(); await ovReload(b, id);
    }) }, 'Conectar y recargar')));
  d.addEventListener('close', () => d.remove()); document.body.append(d); d.showModal(); pass.focus();
}
$('#btnOvReload').onclick = safe(ev => ovReload(ev.currentTarget));
// Abrir LiveTok con Windows, escondido junto al reloj. Solo se puede cambiar desde el PC donde está LiveTok.
if (panelLocal) {
  const c = $('#iniWin');
  api('GET', '/api/inicio').then(r => { c.checked = r.activo; $('#iniBox').classList.remove('hidden'); }).catch(() => {});
  c.onchange = async () => {
    const v = c.checked; c.disabled = true;
    try { await api('PUT', '/api/inicio', { activo: v }); toast(v ? 'LiveTok se abrirá solo al encender el PC, junto al reloj.' : 'LiveTok ya no se abrirá solo.', 'ok'); }
    catch (e) { c.checked = !v; toast(e.message, 'err'); } finally { c.disabled = false; }
  };
}
// La tarjeta de cada overlay y su editor están en oveditor.js.
