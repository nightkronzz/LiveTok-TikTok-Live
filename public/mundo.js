// LiveTok · Minecraft: mundo del servidor (reiniciar, copias, reglas) y el mod en el Minecraft con el que se juega.
const LTMundo = (() => {
  const REGLAS = [['inventario', 'Conservar el inventario al morir'], ['dia', 'Siempre de día'], ['sol', 'Siempre despejado'], ['paz', 'Sin monstruos por la noche']];
  const FORMAS = [['normal', 'Normal'], ['plano', 'Plano'], ['grande', 'Biomas gigantes'], ['montes', 'Montañas enormes']];
  const MAPAS = [['azar', 'Un mapa nuevo', 'Otro mundo distinto, al azar.'], ['mismo', 'El mismo mapa', 'Como estaba el primer día, sin nada construido.'], ['semilla', 'Con una semilla', 'Escribe la semilla del mundo que quieras.']];
  let mundo = { copias: [], semilla: null }, juegos = null, dentro = null, jugando = '', ocupado = false;
  const mb = n => n > 1e9 ? (n / 1e9).toFixed(1) + ' GB' : Math.max(1, Math.round(n / 1e6)) + ' MB';
  const cuando = t => new Date(t).toLocaleString('es', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
  const copia = t => navigator.clipboard.writeText(t).then(() => toast('Copiado'));
  const st = () => S.mc || {};
  const pon = (h, ...l) => h.replaceChildren(...l.flat().filter(Boolean));
  /** Bloquea los botones mientras el servidor trabaja (parar, mover carpetas, arrancar). */
  const tarea = f => safe(async e => { if (ocupado) return; const b = e?.currentTarget; ocupado = true; if (b) b.disabled = true; try { await f(e); } finally { ocupado = false; if (b) b.disabled = false; await carga(); } });

  // ---------- servidor antiguo o por actualizar ----------
  function pintaPasa() {
    const h = $('#mcPasa'), s = st(), t = s.bridge === 'servidor' ? ['Hay una versión nueva del mod', `El mod ${s.mod} es para Minecraft ${s.modMc} y tu servidor es ${s.version}. LiveTok guarda una copia de tu mundo y lo actualiza.`, 'Actualizar el servidor'] : s.tipo === 'paper' ? ['Tu servidor usa el plugin antiguo', `Los modos nuevos, los personajes 3D y TntBox funcionan con el mod. LiveTok guarda una copia de tu mundo y cambia el servidor a Minecraft ${s.modMc} con el mod. Tu mundo, tus permisos y tus ajustes se conservan; los plugins de Paper dejan de usarse.`, 'Pasar mi servidor al mod'] : null;
    h.classList.toggle('hidden', !t || s.state === 'installing'); if (!t) return;
    h.replaceChildren(el('div', { class: 'grow' }, el('b', {}, t[0]), el('p', {}, t[1])), el('button', { class: 'btn primary lg', onclick: tarea(async () => {
      if (s.state !== 'stopped' && !await confirmBox('¿Apagar el servidor?', 'Hay que apagarlo para cambiarlo. Los que estén dentro se desconectan.', 'Apagar y seguir')) return;
      await api('POST', '/api/mc/install'); toast('Preparando el servidor. Puede tardar unos minutos.');
    }) }, t[2]));
  }

  // ---------- mundo ----------
  function pintaMundo() {
    const h = $('#mundoBox'); if (!h) return; const s = st(), r = S.settings.server?.reglas || {}, modo = LTModos.enJuego?.();
    pon(h, el('div', { class: 'card-head' }, el('h2', {}, 'Mundo'), mundo.semilla ? el('button', { class: 'btn tiny ghost', title: 'Copiar la semilla', onclick: () => copia(mundo.semilla) }, 'Semilla ' + mundo.semilla) : null),
      el('div', { class: 'row wrap' }, el('button', { class: 'btn primary', disabled: !s.installed, onclick: () => dialogo() }, 'Reiniciar el mundo'),
        modo ? el('button', { class: 'btn soft', onclick: safe(async () => { await api('POST', '/api/mc/modo/' + modo, { accion: 'reset' }); toast('Arena nueva', 'ok'); }) }, 'Reiniciar solo la arena') : null,
        el('button', { class: 'btn soft', disabled: !s.installed, onclick: tarea(async () => { toast('Guardando la copia…'); await api('POST', '/api/mc/copia'); toast('Copia guardada', 'ok'); }) }, 'Guardar una copia')),
      el('div', { class: 'mundo-reglas' }, REGLAS.map(([k, n]) => el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: r[k] === true, onchange: safe(async e => { S.settings.server = await api('POST', '/api/mc/regla', { regla: k, si: e.target.checked }); toast(s.state === 'running' ? 'Aplicado en el servidor' : 'Se aplicará al iniciar el servidor', 'ok'); }) }), el('i'), n))),
      mundo.copias.length ? el('details', { class: 'mundo-copias', open: h.querySelector('details')?.open }, el('summary', {}, `Copias guardadas (${mundo.copias.length})`), mundo.copias.map(c => el('div', { class: 'mundo-copia' },
        el('div', {}, el('b', {}, cuando(c.fecha)), el('small', {}, `${c.motivo} · ${c.version || '?'} · ${mb(c.bytes)}`)),
        el('button', { class: 'btn tiny soft', onclick: tarea(async () => { if (!await confirmBox('¿Volver a este mundo?', `El servidor usará el mundo del ${cuando(c.fecha)}. El actual se guarda como otra copia.`, 'Recuperar')) return; const q = await api('POST', '/api/mc/copia/' + c.id); toast(q.arranca ? 'Mundo recuperado. Arrancando…' : 'Mundo recuperado', 'ok'); }) }, 'Recuperar'),
        el('button', { class: 'btn tiny ghost', onclick: tarea(async () => { if (!await confirmBox('¿Borrar la copia?', `Se borra para siempre la copia del ${cuando(c.fecha)} (${mb(c.bytes)}).`, 'Borrar')) return; await api('DELETE', '/api/mc/copia/' + c.id); }) }, 'Borrar')))) : null,
      el('p', { class: 'muted small' }, '¿Quedan trozos de una arena antigua en tu mundo? Ponte al lado y ', el('button', { class: 'enlace', onclick: safe(async () => { const q = await api('POST', '/api/mc/lt', { cmd: 'limpiar 40' }); toast(String(q.result || '').replace(/§./g, '').replace('[LiveTok] ', '') || 'Hecho', 'ok'); }) }, 'bórralos'), '.'));
  }
  function dialogo() {
    const d = $('#mundoDialog'), vivo = st().state !== 'stopped'; let mapa = 'azar';
    const sem = el('input', { placeholder: 'Por ejemplo: 2024', maxlength: 60, 'aria-label': 'Semilla' }), forma = el('select', {}, FORMAS.map(([v, n]) => el('option', { value: v }, n))), guarda = el('input', { type: 'checkbox', checked: true }), ok = el('button', { type: 'button', class: 'btn primary', onclick: tarea(async () => {
      if (mapa === 'semilla' && !sem.value.trim()) { sem.focus(); throw new Error('Escribe la semilla'); }
      if (!guarda.checked && !await confirmBox('¿Borrar el mundo actual?', 'No quedará ninguna copia: lo construido y los inventarios se pierden para siempre.', 'Borrar y reiniciar')) return;
      ok.textContent = vivo ? 'Apagando el servidor…' : 'Preparando…';
      try { const r = await api('POST', '/api/mc/mundo', { mapa, semilla: sem.value.trim(), forma: forma.value, copia: guarda.checked }); d.close(); toast(r.arranca ? 'Mundo nuevo. El servidor está arrancando.' : 'Mundo nuevo. Se genera cuando inicies el servidor.', 'ok'); } finally { ok.textContent = 'Reiniciar el mundo'; }
    }) }, 'Reiniciar el mundo');
    const ops = el('div', { class: 'mundo-mapas', role: 'radiogroup', 'aria-label': 'Mapa' }), pinta = () => { ops.replaceChildren(...MAPAS.map(([v, n, t]) => el('button', { type: 'button', role: 'radio', 'aria-checked': String(v === mapa), class: v === mapa ? 'on' : '', onclick: () => { mapa = v; pinta(); if (v === 'semilla') sem.focus(); } }, el('b', {}, n), el('small', {}, t)))); sem.classList.toggle('hidden', mapa !== 'semilla'); };
    pinta();
    d.replaceChildren(el('div', { class: 'modal-head' }, el('h2', {}, 'Reiniciar el mundo'), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body' }, ops, sem, el('label', { class: 'field mt' }, 'Tipo de mundo', forma), el('label', { class: 'switch' }, guarda, el('i'), 'Guardar antes una copia del mundo actual'),
        el('p', { class: 'muted' }, 'Lo construido, los inventarios y los avances empiezan de cero. Los permisos y los ajustes de los modos se conservan.' + (vivo ? ' El servidor se apaga y vuelve a arrancar solo.' : ''))),
      el('div', { class: 'modal-foot' }, el('button', { type: 'button', class: 'btn ghost', onclick: () => d.close() }, 'Cancelar'), ok));
    d.showModal();
  }

  // ---------- el mod en el juego ----------
  function pintaMod() {
    const h = $('#modBox'); if (!h) return; const s = st(), l = juegos || [], buenos = l.filter(j => j.vale !== false), malos = l.filter(j => j.vale === false), url = S.lan?.enabled && S.lan.ips?.[0] ? `http://${S.lan.ips[0]}:${S.lan.port}/mod` : '';
    const fila = j => el('div', { class: 'mod-fila' }, el('div', {}, el('b', {}, j.nombre), el('small', {}, [j.lanzador, j.mc && 'Minecraft ' + j.mc, j.fabric && 'Fabric'].filter(Boolean).join(' · '))),
      j.vale === false ? null : j.estado === 'ok' ? el('span', { class: 'state-badge running' }, 'Al día') : el('button', { class: 'btn small ' + (j.estado === 'viejo' ? 'primary' : 'soft'), onclick: tarea(async () => { await api('POST', '/api/mc/juegos', { ruta: j.ruta }); toast('Mod instalado. Abre Minecraft con «' + j.nombre + '».', 'ok'); juegos = null; }) }, j.estado === 'viejo' ? 'Actualizar' : 'Instalar'));
    pon(h, el('div', { class: 'card-head' }, el('h2', {}, 'El mod en tu Minecraft'), s.mod ? el('span', { class: 'tag' }, `${s.mod} · Minecraft ${s.modMc}`) : null),
      el('p', { class: 'muted' }, (s.tipo === 'mod' && !LTFuera.fuera() ? 'El servidor ya lo lleva. Instálalo también en' : 'Instálalo en') + ' el Minecraft con el que juegas: ' + (LTFuera.fuera() ? 'une tu juego con LiveTok y dibuja los personajes 3D y los textos.' : 'es lo que dibuja los personajes 3D, las animaciones y los textos.')),
      dentro?.length ? el('div', { class: 'row wrap' }, dentro.map(p => el('span', { class: 'mod-jug' + (p.mod ? ' si' : '') }, el('b', {}, p.n), p.mod ? ' con el mod' + (p.mod !== s.mod ? ' ' + p.mod : '') : ' sin el mod'))) : null,
      juegos == null ? el('p', { class: 'muted' }, 'Buscando tus instalaciones de Minecraft…') : buenos.length ? buenos.map(fila) : el('p', { class: 'mod-nada' }, `En este PC no hay ninguna instalación de Minecraft ${s.modMc || ''} con Fabric. Créala en tu lanzador y vuelve aquí.`),
      malos.length ? el('details', { class: 'mundo-copias' }, el('summary', {}, `Otras instalaciones (${malos.length})`), el('p', { class: 'muted small' }, `No sirven: el mod necesita Minecraft ${s.modMc} con Fabric.`), malos.map(fila)) : null,
      el('div', { class: 'mod-otro' }, el('b', {}, '¿Juegas en otro PC?'), url ? el('p', {}, 'Abre esta dirección en el navegador de ese PC: ', el('code', {}, url), ' ', el('button', { class: 'btn tiny soft', onclick: () => copia(url) }, 'Copiar')) : el('p', {}, 'Activa la red local en Ajustes y aquí saldrá la dirección para descargarlo desde ese PC. ', el('button', { class: 'btn tiny soft', onclick: () => go('settings') }, 'Ir a Ajustes'))),
      LTFuera.fuera() ? null : el('p', { class: 'muted small' }, '¿Juegas en un servidor alquilado, en el de un amigo o en tu mundo? Elige arriba «En otro servidor o en mi mundo».'));
  }

  function pinta() { if (!$('#mcPasa')) return; pintaPasa(); pintaMundo(); pintaMod(); }
  async function carga() {
    const [m, j] = await Promise.all([api('GET', '/api/mc/mundo').catch(() => mundo), api('GET', '/api/mc/juegos').catch(() => juegos || [])]); mundo = m; juegos = j; pinta();
  }
  /** Quién hay dentro del servidor y si lleva el mod (lo pregunta la lista de modos). */
  function gente(l, modo) { const a = JSON.stringify(dentro), b = JSON.stringify(l || null); dentro = l || null; if (a !== b) pintaMod(); if (modo !== jugando) { jugando = modo; pintaMundo(); } }
  let antes = ''; LTX.onMsg.push(d => { if (d.kind === 'mcstatus') { const k = [d.status.state, d.status.bridge, d.status.tipo].join(); if (k !== antes) { const fin = antes.startsWith('installing') && !k.startsWith('installing'); antes = k; setTimeout(() => fin ? carga() : pinta(), 30); } } if (d.kind === 'mcerror') toast(d.error, 'err'); });
  return { carga, gente, pinta, dialogo };
})();
