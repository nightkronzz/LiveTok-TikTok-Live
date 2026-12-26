// LiveTok · En directo: abrir el control en el PC o en el móvil (con código QR) y el temporizador.
'use strict';
(() => {
  const espera = ms => new Promise(r => setTimeout(r, ms));
  window.LT_movil = async () => {
    const cuerpo = el('div', { class: 'modal-body movil-qr' }), d = el('dialog', { class: 'modal small', onclick: e => { if (e.target === d) d.close(); }, onclose: () => d.remove() },
      el('div', { class: 'modal-head' }, el('h2', {}, 'LiveTok en tu móvil'), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')), cuerpo);
    let ip = '';
    const pinta = l => {
      if (!l.enabled) return cuerpo.replaceChildren(el('div', {}, el('p', {}, 'Maneja tu live desde el móvil mientras juegas: pausar, lanzar reglas y sonidos, empezar juegos con el chat y ver las donaciones.'),
        el('p', { class: 'muted small' }, 'El móvil y este PC tienen que estar en la misma red WiFi. Solo entra quien tenga el código, y desde internet no se puede entrar.'),
        el('button', { class: 'btn primary', onclick: safe(async e => {
          e.currentTarget.disabled = true; if (localStorage.getItem('lt_obs_aqui') == null) localStorage.setItem('lt_obs_aqui', '1'); // las URL de los overlays de este PC siguen igual
          await api('PUT', '/api/settings', { lan: { enabled: true } }); toast('Si Windows pregunta, permite el acceso en redes privadas');
          let r = null; for (let i = 0; i < 12 && !r?.enabled; i++) { await espera(500); r = await api('GET', '/api/lan').catch(() => null); }
          await loadState().catch(() => {}); if (!r?.enabled) throw new Error('No se pudo activar. Vuelve a intentarlo'); pinta(r);
        }) }, 'Activar')));
      const ips = l.ips?.length ? l.ips : l.detected || []; ip = ips.includes(ip) ? ip : (l.detected || []).find(x => ips.includes(x)) || ips[0] || '';
      if (!ip) return cuerpo.replaceChildren(el('p', {}, 'Este PC no está conectado a ninguna red. Conéctalo al WiFi o con un cable y vuelve a abrir esta ventana.'));
      const url = `http://${ip}:${l.port}/movil.html?key=${encodeURIComponent(l.token)}`, o = { ip };
      cuerpo.replaceChildren(el('div', { class: 'qr' }, LT_QR.svg(url)), el('div', {}, el('ol', {}, el('li', {}, 'Conecta el móvil al mismo WiFi que este PC.'), el('li', {}, 'Abre la cámara y apunta al código.'), el('li', {}, 'Toca el enlace. Puedes guardarlo en tu pantalla de inicio.')),
        ips.length > 1 ? fld('Si no abre, prueba con otra red', sel(o, 'ip', ips.map(x => [x, x]), () => { ip = o.ip; pinta(l); })) : null,
        el('p', { class: 'muted small' }, 'No lo enseñes en tu live: quien lo escanee en tu WiFi puede manejar LiveTok.'),
        el('div', { class: 'row wrap' }, el('button', { class: 'btn soft', onclick: () => navigator.clipboard.writeText(url).then(() => toast('Enlace copiado', 'ok')) }, 'Copiar enlace'),
          el('button', { class: 'btn ghost', onclick: safe(async () => { if (await confirmBox('¿Cambiar el código?', 'Los móviles y los otros equipos que ya entraban tendrán que volver a escanearlo o copiar el enlace.', 'Cambiar')) { await api('POST', '/api/lan/token'); await loadState(); pinta(await api('GET', '/api/lan')); } }) }, 'Cambiar código'))));
    };
    document.body.append(d); d.showModal();
    try { pinta(await api('GET', '/api/lan')); } catch (e) { toast(e.message, 'err'); d.close(); }
  };
  // El mismo panel, en una ventana de este PC.
  let abierto = false;
  function mando() {
    $('#ctlCard')?.replaceChildren(el('h2', {}, 'Control del live'), el('p', { class: 'muted' }, 'Una ventana pequeña que se queda encima de todo: inicia el temporizador y los juegos, lanza acciones y mira quién entra y qué donan. También la puedes abrir en tu móvil.'),
      el('div', { class: 'row wrap' }, panelLocal ? el('button', { class: 'btn ' + (abierto ? 'soft' : 'primary'), id: 'btnControl', onclick: safe(() => api('POST', '/api/flotante', { op: 'control', cierra: abierto })) }, abierto ? 'Cerrar control' : 'Abrir control')
        : el('a', { class: 'btn primary', href: withKey(location.origin + '/movil.html'), target: '_blank' }, 'Abrir control'),
        panelLocal ? el('button', { class: 'btn soft', id: 'btnMovil', onclick: () => LT_movil() }, 'Usar el móvil') : null));
  }
  // El temporizador, a la vista mientras transmites.
  let corria = null;
  const corto = s => s >= 60 && s % 60 === 0 ? s / 60 + ' min' : s + ' s';
  function tiempo() {
    const c = $('#dlTiempo'), t = FXS.timer || {}, a = FX?.timer; if (!c || !a) return; corria = t.running;
    const manda = (texto, op, cuerpo, cls = 'soft') => el('button', { class: 'btn ' + cls, onclick: safe(() => api('POST', '/api/timer/' + op, cuerpo)) }, texto);
    c.replaceChildren(el('div', { class: 'ctl-top' }, el('h2', {}, 'Temporizador'), el('b', { class: 'ctl-reloj', id: 'dlTimer' }, hms(t.remaining ?? a.start)), el('span', { class: 'muted', id: 'dlTimerEs' }, t.running ? 'En marcha' : 'Parado')),
      el('div', { class: 'row wrap' }, t.running ? manda('Pausar', 'pause', undefined, 'primary') : manda('Iniciar', 'start', undefined, 'primary'), manda('−' + corto(a.step), 'add', { seconds: -a.step }), manda('+' + corto(a.step), 'add', { seconds: a.step }),
        manda('Reiniciar', 'reset', undefined, 'ghost'), el('button', { class: 'btn ghost', onclick: () => { toolTab = 'timer'; go('tools'); renderTools(); paintLive(); } }, 'Ajustar')));
  }
  LTX.onMsg.push(m => {
    if (m.kind === 'flotante') { abierto = !!m.control; mando(); }
    if (m.kind === 'timer') { if (m.running !== corria || !$('#dlTimer')) tiempo(); else $('#dlTimer').textContent = hms(m.remaining); }
  });
  LTX.onState.push(async () => { tiempo(); abierto = !!(await api('GET', '/api/flotante').catch(() => ({}))).control; mando(); });
  const antes = LTX.onView.directo; LTX.onView.directo = () => { tiempo(); return antes?.(); };
  $('#dlHead')?.after($('#ctlCard').parentElement); // lo primero, para tenerlo a mano
  mando(); tiempo();
})();
