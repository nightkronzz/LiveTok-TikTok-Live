// LiveTok 2.5 · Ventana con el código QR para abrir el panel en el móvil.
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
  if (panelLocal) $('#view-directo .page-head > .row')?.append(el('button', { class: 'btn soft', id: 'btnMovil', onclick: () => LT_movil() }, ico('movil'), 'Usar el móvil'));
})();
