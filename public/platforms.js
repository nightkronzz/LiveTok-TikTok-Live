// LiveTok 1.4 · Multiplataforma: TikTok + Kick + Twitch a la vez, con las mismas reglas, puntos y overlays.
(() => {
  const PF = {
    tiktok: { name: 'TikTok', color: '#fe2c55' },
    kick: { name: 'Kick', color: '#53fc18' },
    twitch: { name: 'Twitch', color: '#9146ff' },
  };
  window.LT_PF = PF;
  const P = window.LT_PS = { kick: {}, twitch: {} };
  // El logo oficial de cada plataforma: lo pinta app.css desde /img/marcas.
  const badge = window.LT_marca = p => el('span', { class: 'pf-badge pf-' + p, role: 'img', 'aria-label': PF[p]?.name || p, title: PF[p]?.name || p });
  $('#view-home .hero h1')?.prepend(badge('tiktok'));

  // ---------- tarjeta «Plataformas» en Inicio ----------
  function card() {
    const c = el('div', { class: 'card pf-card', id: 'pfCard' },
      el('div', { class: 'card-head' }, el('h2', {}, '🌐 Multiplataforma'), el('span', { class: 'tag' }, 'TikTok, Kick y Twitch a la vez, con las mismas reglas'),
        el('button', { class: 'btn primary', id: 'pfAll', onclick: safe(connectAll) }, '⚡ Conectar todo')),
      row('kick', 'tu_canal_de_kick'), pasteBox(), row('twitch', 'tu_canal_de_twitch'), twitchAccount(),
      el('div', { class: 'pf-sub' }, el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: S.settings.juntas !== false, onchange: safe(async e => { S.settings.juntas = e.target.checked; await api('PUT', '/api/settings', { juntas: e.target.checked }); }) }), el('i'), 'Conectar Kick y Twitch junto con tu live de TikTok')));
    $('#view-home .hero').after(c);
  }
  function row(p, ph) {
    return el('div', { class: 'pf-row', id: 'pfRow-' + p },
      el('div', { class: 'pf-name' }, badge(p), el('b', {}, PF[p].name)),
      el('div', { class: 'input-icon grow' }, el('span', {}, p === 'kick' ? 'kick.com/' : 'twitch.tv/'), el('input', { id: 'pfIn-' + p, placeholder: ph, autocomplete: 'off', onkeydown: e => { if (e.key === 'Enter') conn(p)(); } })),
      el('span', { class: 'pf-state', id: 'pfSt-' + p }, 'Desconectado'),
      el('button', { class: 'btn soft', id: 'pfOn-' + p, onclick: conn(p) }, 'Conectar'),
      el('button', { class: 'btn ghost', onclick: safe(() => api('POST', `/api/${p}/disconnect`)) }, 'Desconectar'));
  }
  function pasteBox() {
    return el('div', { class: 'pf-paste hidden', id: 'pfPaste' },
      el('p', { class: 'muted' }, 'Kick no deja que la app busque tu canal. Hazlo una sola vez desde tu navegador: abre el enlace, pulsa Ctrl+A y Ctrl+C, y pega aquí lo copiado.'),
      el('div', { class: 'row' }, el('a', { class: 'btn soft', id: 'pfPasteLink', target: '_blank', href: '#' }, '🔗 Abrir los datos de mi canal'),
        el('textarea', { id: 'pfPasteText', class: 'grow', rows: 2, placeholder: 'Pega aquí los datos del canal…' }),
        el('button', { class: 'btn primary', onclick: safe(async () => {
          const t = $('#pfPasteText').value.trim(); if (!t) throw new Error('Pega primero los datos del canal');
          await api('POST', '/api/kick/connect', { pasted: t }); $('#pfPasteText').value = ''; $('#pfPaste').classList.add('hidden'); toast('Kick: canal guardado y conectado ✅', 'ok');
        }) }, 'Guardar y conectar')));
  }
  function twitchAccount() {
    return el('div', { class: 'pf-sub', id: 'pfTwAcc' });
  }
  const conn = p => safe(async () => {
    const v = $('#pfIn-' + p).value.trim();
    if (!v) throw new Error(`Escribe tu canal de ${PF[p].name}`);
    S.settings[p] = { ...(S.settings[p] || {}), channel: v };
    await api('POST', `/api/${p}/connect`, { channel: v });
  });
  async function connectAll() {
    // Guarda lo escrito antes de conectar todo.
    const tt = $('#username').value.trim().replace(/^@/, '');
    if (tt) S.settings.username = tt;
    const body = {};
    for (const p of ['kick', 'twitch']) { const v = $('#pfIn-' + p).value.trim(); if (v) S.settings[p] = { ...(S.settings[p] || {}), channel: v }; }
    await api('PUT', '/api/settings', { username: S.settings.username, kick: S.settings.kick || {}, twitch: S.settings.twitch || {} });
    const r = await api('POST', '/api/connect-all', body);
    const bad = Object.entries(r).filter(([, v]) => v !== 'ok' && v !== 'espera');
    toast(!bad.length && r.tiktok === 'espera' ? 'Listo. TikTok se conecta solo en cuanto empieces el live' : bad.length ? 'Conectado con avisos: ' + bad.map(([k, v]) => `${PF[k].name}: ${v}`).join(' · ') : 'Todo conectado 🎉', bad.length ? 'err' : 'ok');
  }
  function paint(p, s) {
    P[p] = s || {};
    const st = $('#pfSt-' + p); if (!st) return;
    const on = s.status === 'conectado', wait = s.status === 'conectando' || s.status === 'reconectando';
    st.className = 'pf-state ' + (on ? 'on' : wait ? 'wait' : s.status === 'error' ? 'err' : '');
    st.textContent = on ? (s.live === false ? 'Conectado · sin directo' : 'Conectado' + (s.channel ? ' · ' + s.channel : '')) : wait ? (s.status === 'reconectando' ? 'Reconectando…' : 'Conectando…') : s.status === 'error' ? 'Error' : 'Desconectado';
    st.title = s.error || '';
    $('#pfOn-' + p).disabled = on || wait;
    if (s.status === 'error' && s.error) toast(PF[p].name + ': ' + s.error, 'err');
    if (p === 'kick') {
      const need = !!s.needPaste; $('#pfPaste').classList.toggle('hidden', !need);
      const slug = ($('#pfIn-kick').value || S.settings.kick?.channel || '').trim().toLowerCase().replace(/^.*kick\.com\//, '');
      $('#pfPasteLink').href = 'https://kick.com/api/v2/channels/' + encodeURIComponent(slug);
    }
    if (p === 'twitch') paintTwitch(s);
  }
  function paintTwitch(s) {
    const box = $('#pfTwAcc'); if (!box) return;
    const kids = [];
    if (s.account) kids.push(el('span', {}, '✅ Cuenta vinculada: ', el('b', {}, s.account), ' · puntos del canal, seguidores y bot en el chat' + (s.modera === 'si' ? ' · puedes moderar desde el chat flotante' : '')), s.modera === 'permiso' ? el('span', { class: 'muted small' }, 'Para silenciar y bloquear en Twitch desde el chat flotante, desvincula la cuenta y vuelve a vincularla.') : null, el('button', { class: 'btn ghost sm', onclick: safe(() => api('POST', '/api/twitch/logout')) }, 'Desvincular'));
    else if (s.pending) kids.push(el('span', {}, '🔑 Abre ', el('a', { href: s.pending.uri, target: '_blank' }, s.pending.uri), ' y escribe el código ', el('b', { class: 'pf-code' }, s.pending.code)),
      el('button', { class: 'btn ghost sm', onclick: () => { navigator.clipboard?.writeText(s.pending.code); toast('Código copiado'); } }, 'Copiar código'));
    else kids.push(el('span', { class: 'muted' }, s.hasClientId ? 'Sin cuenta: llegan chat, bits, subs y raids. Vincula tu cuenta para puntos del canal, seguidores y que el bot escriba.' : 'Sin cuenta: llegan chat, bits, subs y raids. Para puntos del canal y seguidores añade el Client ID en Ajustes → Twitch.'),
      s.hasClientId ? el('button', { class: 'btn soft sm', onclick: safe(() => api('POST', '/api/twitch/login')) }, '🔗 Vincular cuenta de Twitch') : null);
    box.replaceChildren(...kids.filter(Boolean));
  }

  // ---------- editor de reglas: plataforma, puntos del canal y raids ----------
  function ruleEditor() {
    const pick = $('#triggerPick');
    pick.append(el('button', { type: 'button', 'data-t': 'redeem' }, '🎟', el('span', {}, 'Puntos del canal')), el('button', { type: 'button', 'data-t': 'raid' }, '🚀', el('span', {}, 'Raid / host')));
    const fields = el('div', {},
      el('div', { 'data-for': 'redeem' }, el('label', { class: 'field' }, 'Recompensa (nombre exacto; vacío = cualquiera) ', el('input', { name: 'reward', placeholder: 'Hidratarse' })),
        el('p', { class: 'muted small' }, 'Kick y Twitch. En Twitch hace falta vincular tu cuenta para saber el nombre de la recompensa.')),
      el('div', { 'data-for': 'raid' }, el('label', { class: 'field' }, 'Mínimo de espectadores ', el('input', { name: 'minViewers', type: 'number', min: 0, placeholder: '0' }))),
      null);
    const plat = el('label', { class: 'field' }, 'Plataforma ', el('select', { name: 'platform' }, ...[['', 'Todas'], ['tiktok', 'Solo TikTok'], ['kick', 'Solo Kick'], ['twitch', 'Solo Twitch']].map(([v, t]) => el('option', { value: v }, t))));
    $('#ruleForm [data-for="chat"]').after(fields); $('#ruleMas > .row').after(plat);
    const oOpen = openRule, oCollect = collectRule;
    window.openRule = openRule = i => { oOpen(i); const f = F(), t = draft.trigger; f.reward.value = t.reward || ''; f.minViewers.value = t.minViewers || ''; f.platform.value = t.platform || ''; };
    window.collectRule = collectRule = () => {
      const r = oCollect(), f = F();
      if (f.platform.value) r.trigger.platform = f.platform.value;
      if (r.trigger.type === 'redeem' && f.reward.value.trim()) r.trigger.reward = f.reward.value.trim();
      if (r.trigger.type === 'raid' && Number(f.minViewers.value) > 0) r.trigger.minViewers = Number(f.minViewers.value);
      return r;
    };
  }

  // ---------- simulador ----------
  function simulator() {
    const row = $('[data-sim="follow"]').parentElement;
    const sel = el('select', { id: 'simPlatform', title: 'Plataforma simulada' }, ...Object.entries(PF).map(([k, v]) => el('option', { value: k }, v.name)));
    row.prepend(sel);
    const extra = [['redeem', '🎟 Puntos del canal'], ['raid', '🚀 Raid'], ['bits', '💎 Bits / Kicks']].map(([t, n]) => el('button', { class: 'btn soft', 'data-pfsim': t, onclick: safe(() => {
      const p = sel.value === 'tiktok' && t !== 'raid' ? (t === 'bits' ? 'twitch' : 'kick') : sel.value;
      const nick = $('#simNick').value.trim() || undefined;
      if (t === 'bits') return api('POST', '/api/simulate', { type: 'gift', platform: p, bits: 100, nick });
      return api('POST', '/api/simulate', { type: t, platform: p, nick, comment: $('#simComment').value.trim() || undefined });
    }) }, n));
    row.append(...extra);
    // Los botones de siempre también usan la plataforma elegida.
    document.addEventListener('click', e => {
      const b = e.target.closest('[data-sim]'); if (!b || sel.value === 'tiktok') return;
      e.stopImmediatePropagation(); e.preventDefault();
      const t = b.dataset.sim, nick = $('#simNick').value.trim() || undefined;
      safe(() => api('POST', '/api/simulate', { type: t, platform: sel.value, nick, comment: t === 'chat' ? $('#simComment').value : undefined, likes: t === 'like' ? 100 : undefined }))();
    }, true);
  }

  // ---------- Ajustes → Twitch (Client ID) ----------
  function settingsBox() {
    const host = $('#view-settings') || $('[id^="view-sett"]'); if (!host) return;
    const c = el('div', { class: 'card' }, el('div', { class: 'card-head' }, el('h2', {}, badge('twitch'), 'Twitch'), el('span', { class: 'tag' }, 'para puntos del canal y seguidores')),
      el('p', { class: 'muted' }, 'Crea una aplicación gratis en dev.twitch.tv/console (tipo de cliente: Público, URL de redirección: http://localhost) y pega aquí su Client ID. No hace falta ningún secreto.'),
      el('div', { class: 'row' }, el('input', { id: 'twClientId', class: 'grow', placeholder: 'Client ID de Twitch', value: S.settings.twitch?.clientId || '' }),
        el('button', { class: 'btn primary', onclick: safe(async () => { S.settings.twitch = { ...(S.settings.twitch || {}), clientId: $('#twClientId').value.trim() }; await api('PUT', '/api/settings', { twitch: S.settings.twitch }); toast('Guardado ✅', 'ok'); const s = await api('GET', '/api/platforms'); paint('twitch', s.twitch); }) }, 'Guardar')));
    host.append(c);
  }

  // ---------- registro de eventos ----------
  if (typeof TRIG === 'object') Object.assign(TRIG, { redeem: ['🎟', 'Puntos del canal'], raid: ['🚀', 'Raid'] });
  LTX.onMsg.push(d => { if (d.kind === 'pstatus') paint(d.platform, d.status); });
  LTX.onState.push(async () => {
    if (!$('#pfCard')) { card(); ruleEditor(); simulator(); settingsBox(); }
    $('#pfIn-kick').value = S.settings.kick?.channel || ''; $('#pfIn-twitch').value = S.settings.twitch?.channel || '';
    try { const s = await api('GET', '/api/platforms'); paint('kick', s.kick); paint('twitch', s.twitch); } catch { }
  });
})();
