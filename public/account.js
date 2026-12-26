// LiveTok — Cuenta (Google), ajustes en la nube, actualizaciones y comentarios.
// Todo lo que viene de fuera (nombre, correo, notas de versión) se pinta con textContent.
'use strict';
(() => {
  let ACC = null, UPD = null, warned = '';
  const local = ['localhost', '127.0.0.1'].includes(location.hostname);
  const when = s => { if (!s) return 'nunca'; const d = new Date(s); return isNaN(d) ? String(s) : d.toLocaleString('es', { dateStyle: 'medium', timeStyle: 'short' }); };
  const row = (...k) => el('div', { class: 'row wrap' }, ...k);
  // replaceChildren pinta «null» si recibe null: se filtran los huecos.
  const put = (box, ...k) => box.replaceChildren(...k.filter(x => x != null && x !== false));
  const btn = (cls, text, fn, extra = {}) => el('button', { class: 'btn ' + cls, onclick: safe(fn), ...extra }, text);

  // ---------------- Cuenta ----------------
  function renderAccount() {
    const box = $('#accCard'); if (!box) return;
    const a = ACC;
    const head = el('h2', {}, '☁ Tu cuenta');
    if (!local) return put(box, head, el('p', { class: 'muted small' }, 'La cuenta solo se puede usar desde el PC donde está instalado LiveTok.'));
    if (!a) return put(box, head, el('p', { class: 'muted small' }, 'Cargando…'));
    if (!a.configured) return put(box, head, el('p', { class: 'muted small' }, 'Las cuentas llegarán en una próxima actualización.'));
    const what = el('details', { class: 'muted small' }, el('summary', {}, '¿Qué se guarda en mi cuenta?'),
      el('p', {}, '✔ Perfiles y reglas, metas, ruletas, sonidos rápidos, textos del bot, overlays y el resto de ajustes.'),
      el('p', {}, '✖ Nunca se suben contraseñas ni claves: la sesión del bot de TikTok, la clave de Euler Stream, las contraseñas de OBS, RCON y Streamer.bot, la conexión de Spotify, la clave de red local ni los puntos de tus espectadores. Tampoco tus archivos de medios.'),
      el('p', {}, '🔒 Solo tú puedes leer tus datos. Inicias sesión en tu navegador con Google: LiveTok nunca ve tu contraseña.'));
    if (!a.loggedIn) {
      return put(box, head,
        el('p', { class: 'muted small' }, 'Inicia sesión para guardar tus ajustes en tu cuenta y recuperarlos si cambias de PC o reinstalas Windows.'),
        a.waiting ? el('p', { class: 'small' }, '⏳ Termina de iniciar sesión en la ventana del navegador que se abrió…') : null,
        row(btn('primary', a.waiting ? 'Abrir de nuevo el navegador' : 'Iniciar sesión con Google', async () => { await api('POST', '/api/account/login'); toast('Se abrió tu navegador para iniciar sesión'); load(); })),
        a.error ? el('p', { class: 'small', style: 'color:var(--err,#f87171)' }, '⚠ ' + a.error) : null, what);
    }
    const avatar = /^https:\/\//.test(a.avatar || '') ? el('img', { src: a.avatar, alt: '', referrerpolicy: 'no-referrer', style: 'width:46px;height:46px;border-radius:50%;object-fit:cover' }) : el('span', { style: 'font-size:34px' }, '👤');
    const who = el('div', { class: 'row', style: 'align-items:center;gap:12px' }, avatar, el('div', {}, el('b', {}, a.name || 'Tu cuenta'), el('div', { class: 'muted small' }, a.email || '')));
    const auto = el('input', { type: 'checkbox', onchange: safe(async e => { ACC = await api('POST', '/api/account/auto', { on: e.target.checked }); renderAccount(); }) }); auto.checked = a.autoSync;
    const conflict = a.conflict ? el('div', { class: 'card', style: 'border-color:var(--warn,#f59e0b);margin:12px 0;padding:14px' },
      el('b', {}, a.conflict.first ? 'Tu cuenta ya tiene ajustes guardados' : 'Hay ajustes más nuevos en tu cuenta'),
      el('p', { class: 'muted small' }, `Guardados el ${when(a.conflict.updated_at)}${a.conflict.device ? ' desde ' + a.conflict.device : ''}. ¿Cuáles quieres usar?`),
      row(btn('primary', '⬇ Usar los de mi cuenta', async () => { if (await confirmBox('¿Usar los ajustes de tu cuenta?', 'Se sustituirán los perfiles, reglas y ajustes de este PC por los de tu cuenta. Tus contraseñas y claves de este PC se conservan.', 'Usar los de mi cuenta')) { ACC = await api('POST', '/api/account/download'); toast('Ajustes de tu cuenta aplicados', 'ok'); } }),
        btn('soft', '⬆ Usar los de este PC', async () => { if (await confirmBox('¿Usar los ajustes de este PC?', 'Se guardarán en tu cuenta los ajustes de este PC y se sustituirán los que había.', 'Usar los de este PC')) { ACC = await api('POST', '/api/account/upload'); toast('Ajustes guardados en tu cuenta', 'ok'); renderAccount(); } }))) : null;
    put(box, head, who, conflict,
      el('p', { class: 'muted small' }, `Última sincronización: ${when(a.lastSync)}${a.lastDevice ? ' · ' + a.lastDevice : ''}`),
      el('label', { class: 'switch' }, auto, el('i'), ' Guardar los cambios en mi cuenta automáticamente'),
      row(btn('soft', '⬆ Guardar ahora', async () => { ACC = await api('POST', '/api/account/upload'); toast('Ajustes guardados en tu cuenta', 'ok'); renderAccount(); }),
        btn('soft', '⬇ Traer de mi cuenta', async () => { if (await confirmBox('¿Traer los ajustes de tu cuenta?', 'Se sustituirán los perfiles, reglas y ajustes de este PC por los de tu cuenta.', 'Traer')) { ACC = await api('POST', '/api/account/download'); toast('Ajustes de tu cuenta aplicados', 'ok'); } }),
        btn('ghost', 'Cerrar sesión', async () => { ACC = await api('POST', '/api/account/logout'); toast('Sesión cerrada'); renderAccount(); })),
      a.error ? el('p', { class: 'small', style: 'color:var(--err,#f87171)' }, '⚠ ' + a.error) : null,
      what,
      el('details', { class: 'muted small' }, el('summary', {}, 'Borrar mis datos'),
        el('p', {}, 'Borra los ajustes guardados en tu cuenta y cierra la sesión. Los ajustes de este PC no se tocan.'),
        btn('danger', 'Borrar mis datos de la nube', async () => { if (await confirmBox('¿Borrar tus datos de la nube?', 'Se borrarán para siempre los ajustes guardados en tu cuenta. Los de este PC se quedan como están.', 'Borrar')) { ACC = await api('POST', '/api/account/delete'); toast('Datos de la nube borrados', 'ok'); renderAccount(); } })));
  }

  // ---------------- Actualizaciones ----------------
  function renderUpdate() {
    obligatoria();
    const box = $('#updCard'); if (!box) return;
    const u = UPD;
    $('#navUpdDot') && ($('#navUpdDot').className = 'dot-mini ' + (u && u.state === 'available' ? 'wait' : ''));
    const head = el('h2', {}, '⬆ Actualizaciones');
    if (!local) return put(box, head, el('p', { class: 'muted small' }, 'Las actualizaciones se gestionan desde el PC donde está instalado LiveTok.'));
    if (!u) return put(box, head, el('p', { class: 'muted small' }, 'Cargando…'));
    const parts = [head, el('p', { class: 'muted small' }, `Tienes LiveTok ${u.current}${u.portable ? ' (portable)' : ''}.`)];
    const check = btn('soft', '🔄 Buscar actualizaciones', async () => { UPD = await api('POST', '/api/update/check'); renderUpdate(); if (UPD.state === 'latest') toast('Ya tienes la última versión', 'ok'); });
    switch (u.state) {
      case 'checking': parts.push(el('p', { class: 'small' }, '⏳ Buscando…')); break;
      case 'latest': parts.push(el('p', { class: 'small' }, '✔ Tienes la última versión.'), row(check)); break;
      case 'error': parts.push(el('p', { class: 'small', style: 'color:var(--err,#f87171)' }, '⚠ ' + u.error), row(check)); break;
      case 'available':
        parts.push(el('p', {}, el('b', {}, `🎉 Nueva versión ${u.version} disponible`)));
        if (u.notes) parts.push(el('pre', { class: 'small', style: 'white-space:pre-wrap;max-height:180px;overflow:auto;background:rgba(0,0,0,.25);padding:10px;border-radius:10px;margin:8px 0' }, u.notes));
        parts.push(u.portable
          ? row(el('a', { class: 'btn primary', href: u.releases, target: '_blank' }, '⬇ Descargar la nueva versión'), el('span', { class: 'muted small' }, 'La versión portable se actualiza descargándola de nuevo.'))
          : row(btn('primary', 'Actualizar ahora', async () => { if (await confirmBox(`¿Actualizar a la ${u.version}?`, 'LiveTok se cerrará, se instalará la nueva versión y se volverá a abrir solo. Se desconectará del LIVE unos segundos.', 'Actualizar')) { await api('POST', '/api/update/install'); } })));
        break;
      case 'downloading': parts.push(el('p', { class: 'small' }, `⬇ Descargando ${u.version}… ${u.pct || 0}%`), el('progress', { max: 100, value: u.pct || 0, style: 'width:100%' })); break;
      case 'installing': parts.push(el('p', { class: 'small' }, '✔ Firma verificada. Instalando… LiveTok se reiniciará solo.')); break;
      default: parts.push(row(check));
    }
    parts.push(el('p', { class: 'muted small' }, '🔒 Cada actualización va firmada digitalmente por Nightkronz. LiveTok comprueba la firma antes de instalar y rechaza cualquier archivo que haya sido modificado.'));
    put(box, ...parts);
  }

  // ---------------- Actualización obligatoria ----------------
  // Tapa el panel hasta actualizar. Si hay un directo en marcha, espera a que termine.
  let muro = null;
  addEventListener('keydown', e => { if (muro && e.key === 'Escape') { e.preventDefault(); e.stopImmediatePropagation(); } }, true);
  function obligatoria() {
    const u = UPD, toca = local && u && u.obligatoria && !u.enVivo;
    if (!toca) { if (muro) { const m = muro; muro = null; m.close(); m.remove(); } return; }
    if (!muro) {
      const d = muro = el('dialog', { class: 'modal small muro', 'aria-labelledby': 'muroTit', closedby: 'none' });
      d.addEventListener('cancel', e => e.preventDefault());
      d.addEventListener('close', () => { if (muro === d) d.showModal(); });
      document.body.append(d); d.showModal();
    }
    const cuerpo = [el('h2', { id: 'muroTit' }, 'Actualiza LiveTok para continuar'), el('p', {}, `Tienes la versión ${u.current} y ya está disponible la ${u.obligatoria}. Tus reglas, perfiles, sonidos y overlays se conservan.`)];
    const bajar = t => el('a', { class: 'btn primary', href: u.releases, target: '_blank' }, t);
    if (u.notes) cuerpo.push(el('pre', { class: 'small muro-notas' }, u.notes));
    if (u.portable) cuerpo.push(el('p', { class: 'muted small' }, 'La versión portable se actualiza descargándola de nuevo: cierra esta y abre la nueva.'), row(bajar('Descargar la nueva versión')));
    else if (u.state === 'downloading') cuerpo.push(el('p', {}, `Descargando… ${u.pct || 0}%`), el('progress', { max: 100, value: u.pct || 0 }));
    else if (u.state === 'installing') cuerpo.push(el('p', {}, 'Instalando… LiveTok se cerrará y volverá a abrirse solo.'));
    else {
      if (u.state === 'error') cuerpo.push(el('p', { class: 'muro-error' }, u.error));
      cuerpo.push(row(btn('primary', u.state === 'error' ? 'Reintentar' : 'Actualizar ahora', async () => { await api('POST', '/api/update/install'); }), u.state === 'error' ? el('a', { class: 'btn soft', href: u.releases, target: '_blank' }, 'Descargar a mano') : null));
      cuerpo.push(el('p', { class: 'muted small' }, 'LiveTok se cerrará, se instalará y volverá a abrirse solo. Si tienes el servidor de Minecraft encendido, se guarda y se detiene.'));
    }
    put(muro, el('div', { class: 'modal-body' }, ...cuerpo));
  }
  let mira = 0;
  const revisa = () => { if (!local) return; clearTimeout(mira); mira = setTimeout(() => api('GET', '/api/update').then(u => { UPD = u; renderUpdate(); }).catch(() => {}), 300); };

  // ---------------- Comentarios (Web3Forms, gratis) ----------------
  const FB_KEY = 'lt_fb_sent';
  function sentRecently() { try { return JSON.parse(localStorage.getItem(FB_KEY) || '[]').filter(t => Date.now() - t < 864e5); } catch { return []; } }
  function renderFeedback() {
    const box = $('#fbCard'); if (!box) return;
    const head = el('h2', {}, '💬 Comentarios y sugerencias');
    if (!ACC) return put(box, head, el('p', { class: 'muted small' }, 'Cargando…'));
    if (!ACC.feedback) return put(box, head, el('p', { class: 'muted small' }, 'El envío de comentarios llegará en una próxima actualización.'));
    const cat = el('select', { 'aria-label': 'Tipo de mensaje' }, ['💡 Sugerencia', '🐞 Error', '❓ Pregunta', '❤ Opinión', '📝 Otro'].map(t => el('option', { value: t }, t)));
    const msg = el('textarea', { rows: 6, maxlength: 3000, placeholder: 'Cuéntanos qué te gustaría mejorar, qué falla o qué te gustaría que tuviera LiveTok…', style: 'width:100%;resize:vertical' });
    const mail = el('input', { type: 'email', maxlength: 120, placeholder: 'tu@correo.com (opcional, solo si quieres respuesta)' });
    const trap = el('input', { type: 'checkbox', name: 'botcheck', tabindex: '-1', autocomplete: 'off', style: 'display:none' });
    const count = el('span', { class: 'muted small' }, '0 / 3000');
    msg.addEventListener('input', () => { count.textContent = `${msg.value.length} / 3000`; });
    const send = el('button', { class: 'btn primary' }, 'Enviar');
    send.onclick = safe(async () => {
      const text = msg.value.trim(), email = mail.value.trim();
      if (trap.checked) return;
      if (text.length < 5) throw new Error('Escribe un poco más (mínimo 5 caracteres)');
      if (email && !/^[^\s@<>]{1,64}@[^\s@<>]{1,120}\.[a-z]{2,}$/i.test(email)) throw new Error('Ese correo no parece válido');
      const sent = sentRecently();
      if (sent.length >= 5) throw new Error('Has enviado muchos mensajes hoy. Inténtalo mañana, ¡gracias!');
      if (sent.length && Date.now() - sent[sent.length - 1] < 60e3) throw new Error('Espera un minuto antes de enviar otro mensaje');
      send.disabled = true; send.textContent = 'Enviando…';
      try {
        const body = { access_key: ACC.feedbackKey, subject: `LiveTok ${S.version} · ${cat.value}`, from_name: 'LiveTok', categoria: cat.value, version: 'LiveTok ' + S.version, message: text, botcheck: false };
        if (email) { body.email = email; body.replyto = email; }
        const r = await fetch('https://api.web3forms.com/submit', { method: 'POST', headers: { 'content-type': 'application/json', accept: 'application/json' }, body: JSON.stringify(body), referrerPolicy: 'no-referrer', credentials: 'omit' });
        const j = await r.json().catch(() => ({}));
        if (!r.ok || !j.success) throw new Error('No se pudo enviar' + (j.message ? ': ' + j.message : '') + '. Revisa tu conexión a internet.');
        localStorage.setItem(FB_KEY, JSON.stringify([...sent, Date.now()]));
        msg.value = ''; mail.value = ''; count.textContent = '0 / 3000';
        toast('¡Gracias! Tu mensaje se envió', 'ok');
      } finally { send.disabled = false; send.textContent = 'Enviar'; }
    });
    put(box, head,
      el('p', { class: 'muted small' }, 'Tu mensaje llega directamente al creador de LiveTok. Solo se envía lo que escribas aquí y la versión de LiveTok; nada más de tu PC.'),
      row(el('label', { class: 'field', style: 'max-width:220px' }, 'Tipo', cat), el('label', { class: 'field' }, 'Tu correo (opcional)', mail)),
      el('label', { class: 'field' }, 'Mensaje', msg), trap,
      row(send, count));
  }

  async function load() {
    if (!local) { renderAccount(); renderUpdate(); renderFeedback(); return; }
    [ACC, UPD] = await Promise.all([api('GET', '/api/account').catch(() => ({ configured: false })), api('GET', '/api/update').catch(() => null)]);
    renderAccount(); renderUpdate(); renderFeedback();
  }
  LTX.onView.account = safe(load);
  LTX.onMsg.push(m => {
    if (m.kind === 'account') { ACC = m.account; renderAccount(); }
    else if (m.kind === 'update') {
      UPD = m.update; renderUpdate();
      if (UPD.state === 'available' && UPD.enVivo && warned !== UPD.version) { warned = UPD.version; toast(`⬆ Hay una nueva versión de LiveTok (${UPD.version}). Se instalará cuando termines el directo.`, 'ok'); }
    } else if (m.kind === 'reload') location.reload();
    else if ((m.kind === 'status' || m.kind === 'pstatus') && UPD && UPD.obligatoria) revisa();
  });
  // Al abrir: avisa si ya hay una actualización pendiente.
  revisa();
})();
