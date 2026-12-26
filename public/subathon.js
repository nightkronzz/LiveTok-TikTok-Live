// LiveTok 1.6 · Subathon / extensible: valores de tiempo por regalo y evento (son reglas con la acción Temporizador).
(() => {
  const fmtSec = s => { s = Number(s) || 0; if (s >= 3600 && s % 3600 === 0) return `${s / 3600} h`; if (s >= 60) { const m = Math.floor(s / 60), r = Math.round(s % 60); return r ? `${m} min ${r} s` : `${m} min`; } return `${+s.toFixed(2)} s`; };
  window.LT_fmtSec = fmtSec;
  const conSigno = s => (s < 0 ? '−' : '+') + fmtSec(Math.abs(s));
  // «Quita tiempo» o un número en negativo: las dos formas valen.
  const segundos = v => (v.signo < 0 || Number(v.seconds) < 0 ? -1 : 1) * Math.abs(Number(v.seconds) || 0) * v.unidad;
  const PF_NAME = { tiktok: 'TikTok', kick: 'Kick', twitch: 'Twitch' };
  const KINDS = [
    ['follow', '💜 Seguidor'], ['share', '🔁 Compartir'], ['subscribe', '⭐ Suscripción'], ['like', '❤ Cada N likes'], ['gift', '🎁 Un regalo concreto'],
    ['giftcoin', '💰 Cualquier regalo (por moneda)'], ['giftmin', '🎁 Regalos de X monedas o más'], ['raid', '🚀 Raid (por espectador)'], ['redeem', '🎟 Puntos del canal'], ['chat', '💬 Comando del chat']];

  function ruleFor(k, v) {
    const s = segundos(v), trigger = { type: k }, act = { type: 'timer', op: 'add', seconds: s };
    let label = KINDS.find(x => x[0] === k)?.[1].replace(/^\S+\s/, '') || k, perUnit = false, fallback;
    if (k === 'like') { trigger.likes = Math.max(1, Number(v.likes) || 100); label = `${trigger.likes} likes`; }
    if (k === 'gift') { const g = giftByName(v.gift) || S.gifts.find(x => x.name.toLowerCase() === String(v.gift).toLowerCase()); if (!g && !v.gift) throw new Error('Elige el regalo'); trigger.gift = g?.en || g?.name || v.gift; if (g?.coins) trigger.giftCoins = g.coins; perUnit = true; label = `1 ${g?.name || v.gift}`; }
    if (k === 'giftcoin') { trigger.type = 'gift'; trigger.gift = ''; act.per = 'coin'; fallback = true; label = 'Otros regalos (por moneda)'; }
    if (k === 'giftmin') { trigger.type = 'gift'; trigger.gift = ''; trigger.minCoins = Math.max(1, Number(v.min) || 100); label = `Regalo de ${trigger.minCoins}+ monedas`; }
    if (k === 'raid') act.per = 'viewer';
    if (k === 'redeem') { if (v.reward) trigger.reward = v.reward; label = v.reward || 'Puntos del canal'; }
    if (k === 'chat') { trigger.command = v.command || '!tiempo'; label = trigger.command; }
    if (v.platform) trigger.platform = v.platform;
    return { id: 'r-' + Date.now().toString(36) + Math.random().toString(36).slice(2, 5), name: `⏳ ${label} = ${conSigno(s)}${act.per === 'coin' ? ' c/moneda' : act.per === 'viewer' ? ' c/espectador' : ''}`,
      enabled: true, cooldown: 0, perUnit, fallback, trigger, actions: [act] };
  }

  function valuesCard() {
    const list = el('div', { class: 'sub-list' }, el('div', { class: 'empty' }, 'Cargando…'));
    const load = async () => {
      const r = await api('GET', '/api/timer/values');
      list.replaceChildren(...(r.values.length ? r.values.map(v => el('div', { class: 'sub-row' },
        v.image ? el('img', { src: v.image }) : el('span', { class: 'sub-emo' }, v.emoji),
        el('b', {}, v.label), v.platform ? el('span', { class: 'tag' }, 'Solo ' + (PF_NAME[v.platform] || v.platform)) : null, v.general ? el('span', { class: 'tag' }, 'general') : null,
        el('span', { class: 'sub-val' + (v.seconds < 0 ? ' menos' : '') }, conSigno(v.seconds) + (v.unit ? ' ' + v.unit : '')),
        v.rule ? el('button', { class: 'btn tiny ghost', onclick: () => { const i = S.rules.findIndex(x => x.id === v.rule); if (i >= 0) { go('rules'); openRule(i); } } }, 'Editar') : null,
        v.rule ? el('button', { class: 'btn tiny ghost', title: 'Quitar este valor', onclick: safe(async () => { S.rules = S.rules.filter(x => x.id !== v.rule); await saveRules(); await load(); toast('Valor quitado'); }) }, '✕') : null))
        : [el('div', { class: 'empty' }, 'Aún no hay valores. Añade uno abajo o carga el preset de subathon.')]));
    };
    // Formulario rápido
    const v = { kind: 'gift', seconds: 5, signo: 1, unidad: 1, likes: 100, gift: 'Rose', min: 100, reward: '', command: '!tiempo', platform: '' };
    const extra = el('div', { class: 'row', style: 'margin:0' });
    const giftList = el('datalist', { id: 'subGifts' }, ...giftGroups().slice(0, 400).map(g => el('option', { value: g.name })));
    const field = (label, key, attrs = {}) => el('label', { class: 'field' }, label, el('input', { value: v[key], oninput: e => v[key] = e.target.value, ...attrs }));
    const drawExtra = () => extra.replaceChildren(...({
      like: [field('Cada cuántos likes', 'likes', { type: 'number', min: 1 })], gift: [field('Regalo', 'gift', { list: 'subGifts', placeholder: 'Rosa' }), giftList],
      giftmin: [field('Monedas mínimas', 'min', { type: 'number', min: 1 })], redeem: [field('Recompensa (vacío = cualquiera)', 'reward', { placeholder: 'Hidratarse' })],
      chat: [field('Comando', 'command')] }[v.kind] || []));
    const kindSel = el('select', { onchange: e => { v.kind = e.target.value; drawExtra(); } }, ...KINDS.map(([k, t]) => el('option', { value: k, selected: k === v.kind }, t)));
    drawExtra();
    const add = safe(async () => {
      if (!segundos(v)) throw new Error('Pon cuánto tiempo suma o quita');
      S.rules.push(ruleFor(v.kind, v)); await saveRules(); await load(); toast('Valor añadido ✅', 'ok');
    });
    const applyPreset = safe(async () => {
      if (!await confirmBox('Cargar el preset de subathon', 'Añade los valores típicos (seguidor, compartir, suscripción, likes, rosas y demás regalos) y deja los valores generales en 0 para que no se sumen dos veces. Luego puedes cambiar cada uno.', 'Cargar')) return;
      const r = await api('POST', '/api/presets/subathon-extensible/apply', { mode: 'append' });
      S.rules = r.rules; renderRules(); renderProfiles?.();
      const f = await api('GET', '/api/features'); if (f.config) FX = f.config; await load(); renderTools();
      toast('Preset de subathon cargado ✅', 'ok');
    });
    load();
    LTX.onMsg.push(d => { if (d.kind === 'timervalues' && document.body.contains(list)) load(); });
    return el('div', { class: 'card' },
      el('div', { class: 'card-head' }, el('h2', {}, '📋 Valores del subathon'), el('span', { class: 'tag' }, 'lo que suma o quita tiempo'), el('button', { class: 'btn soft', onclick: applyPreset }, '⚡ Cargar preset')),
      el('p', { class: 'muted small' }, 'Cada valor es una regla con la acción «Temporizador»: puedes cambiarla en Reglas como cualquier otra (plataforma, quién, esperas…). El overlay «Valores del subathon» los enseña uno a uno.'),
      list,
      el('h3', { class: 'mt' }, '➕ Añadir un valor'),
      el('div', { class: 'row wrap' }, el('label', { class: 'field' }, 'Qué', kindSel), extra,
        el('label', { class: 'field' }, 'Qué hace', el('select', { onchange: e => v.signo = Number(e.target.value) }, el('option', { value: 1 }, 'Suma tiempo'), el('option', { value: -1 }, 'Quita tiempo'))),
        el('label', { class: 'field' }, 'Cuánto', el('input', { type: 'number', step: 'any', value: v.seconds, oninput: e => v.seconds = e.target.value })),
        el('label', { class: 'field' }, 'Unidad', el('select', { onchange: e => v.unidad = Number(e.target.value) }, ...[[1, 'Segundos'], [60, 'Minutos'], [3600, 'Horas']].map(([k, t]) => el('option', { value: k }, t)))),
        el('label', { class: 'field' }, 'Plataforma', el('select', { onchange: e => v.platform = e.target.value }, ...[['', 'Todas'], ['tiktok', 'TikTok'], ['kick', 'Kick'], ['twitch', 'Twitch']].map(([k, t]) => el('option', { value: k }, t)))),
        el('button', { class: 'btn primary', onclick: add }, 'Añadir')),
      el('h3', { class: 'mt' }, '📺 Overlays'),
      urlBox('timervalues.html', 'Valores del subathon (uno a uno)'), urlBox('timervalues.html?mode=list', 'Valores en lista'), urlBox('timer.html', 'Temporizador'));
  }

  /** Cuenta de días: automática desde una fecha o a mano. Se guarda sola y el overlay cambia al momento. */
  window.LT_daysPanel = () => {
    const box = el('div', { class: 'dias' });
    const iso = d => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    const ymd = s => { const [y, m, d] = s.split('-').map(Number); return Date.UTC(y, m - 1, d); };
    // Fecha del día 1 para que hoy sea el día n (con la misma hora de cambio que usa el overlay).
    const hoy = d => { const [h, m] = String(d.hour || '00:00').split(':').map(Number), n = new Date(); if (n.getHours() * 60 + n.getMinutes() < h * 60 + m) n.setDate(n.getDate() - 1); return n; };
    const day = d => d.auto && d.date ? Math.max(1, Math.round((ymd(iso(hoy(d))) - ymd(d.date)) / 864e5) + 1) : Math.max(1, Number(d.day) || 1);
    const setDay = (d, n) => { n = Math.max(1, Math.round(n) || 1); d.day = n; if (d.auto) { const s = hoy(d); s.setDate(s.getDate() - n + 1); d.date = iso(s); } };
    const put = safe(async d => { draw(); await api('PUT', '/api/features', { days: d }); });
    const draw = () => {
      const d = FX.days ||= { auto: true, day: 1, date: '', hour: '00:00', total: 0 };
      box.replaceChildren(
        el('div', { class: 'row wrap' }, el('span', {}, 'Hoy es el día'),
          el('div', { class: 'stepper' }, el('button', { type: 'button', 'aria-label': 'Un día menos', onclick: () => { setDay(d, day(d) - 1); put(d); } }, '−'), el('input', { type: 'number', min: 1, value: day(d), 'aria-label': 'Día de hoy', onchange: e => { setDay(d, Number(e.target.value)); put(d); } }), el('button', { type: 'button', 'aria-label': 'Un día más', onclick: () => { setDay(d, day(d) + 1); put(d); } }, '+')),
          el('span', {}, 'de'), el('input', { type: 'number', min: 0, class: 'dias-n', value: d.total || '', placeholder: 'sin fin', 'aria-label': 'Días en total', onchange: e => { d.total = Math.max(0, Number(e.target.value) || 0); put(d); } })),
        el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: d.auto, onchange: e => { const n = day(d); d.auto = e.target.checked; setDay(d, n); put(d); } }), el('i'), 'Sumar un día automáticamente'),
        d.auto && !d.date ? el('button', { type: 'button', class: 'btn primary', onclick: () => { setDay(d, day(d)); put(d); } }, 'Empezar a contar hoy') : null,
        d.auto && d.date ? el('div', { class: 'row wrap' }, fld('Cambia de día a las', el('input', { type: 'time', value: d.hour || '00:00', onchange: e => { const n = day(d); d.hour = e.target.value || '00:00'; setDay(d, n); put(d); } })),
          fld('El día 1 fue el', el('input', { type: 'date', value: d.date || '', onchange: e => { d.date = e.target.value; put(d); } }))) : null,
        el('p', { class: 'muted small' }, 'En el texto puedes usar {dia}, {total}, {faltan} y {tiempo} (lo que queda en el temporizador).'));
    };
    if (FX) draw(); else loadFX().then(draw).catch(() => {});
    return box;
  };

  const old = TOOL_FN.timer;
  TOOL_FN.timer = () => {
    const base = [old()].flat();
    // Tope de tiempo
    const t = FX.timer;
    const cap = el('div', { class: 'card' }, el('div', { class: 'card-head' }, el('h2', {}, '🧱 Tope del subathon'), saveBtn('timer')),
      el('p', { class: 'muted small' }, 'Tiempo máximo que puede acumular el temporizador (0 = sin tope). Útil para que el directo no se alargue sin fin.'),
      row(fld('Máximo (segundos)', inp(t, 'max', { type: 'number', min: 0, placeholder: '0' }), t.max > 0 ? fmtSec(t.max) : 'sin tope')));
    const dias = el('div', { class: 'card' }, head('Días del extensible', el('button', { class: 'btn soft', onclick: () => openOverlayEditor('Días del extensible', 'days.html') }, 'Cambiar el texto y el diseño')),
      window.LT_daysPanel(), urlBox('days.html'));
    // Los días van debajo del reloj.
    const reloj = base[0].firstElementChild, col = el('div', { class: 'col' }); reloj.replaceWith(col); col.append(reloj, dias);
    return [...base, el('div', { class: 'grid-2 mt' }, valuesCard(), cap)];
  };
})();
