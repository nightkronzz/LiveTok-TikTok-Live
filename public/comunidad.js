// LiveTok 2.5 · Presets y diseños de la comunidad: ver, copiar, dar like, publicar y compartir con un código.
'use strict';
(() => {
  const ORDEN = [['populares', 'Más populares'], ['nuevos', 'Nuevos'], ['copiados', 'Más copiados'], ['mios', 'Lo que publiqué']];
  const F = { tipo: 'reglas', orden: 'populares', q: '', juego: '' };
  let R = null, lista = [], falla = '', pide = 0;
  const cerrarX = d => el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕');
  function ventana(titulo, cls, ...cuerpo) {
    const d = el('dialog', { class: 'modal ' + cls, onclick: e => { if (e.target === d) d.close(); }, onclose: () => d.remove() });
    d.append(el('div', { class: 'modal-head' }, el('h2', {}, titulo), cerrarX(d)), ...cuerpo.filter(Boolean)); document.body.append(d); d.showModal(); return d;
  }
  const hace = t => { const d = Math.floor((Date.now() - new Date(t)) / 864e5); return d < 1 ? 'hoy' : d < 2 ? 'ayer' : d < 31 ? `hace ${d} días` : d < 365 ? `hace ${Math.round(d / 30)} ${Math.round(d / 30) === 1 ? 'mes' : 'meses'}` : 'hace más de un año'; };
  const ovNombre = ov => { const id = ovId(ov), l = ovGroups().flatMap(g => g[2]), x = l.find(x => ovId(x[2]) === id) || l.find(x => ovId(x[2]).split('?')[0] === id.split('?')[0]); return x ? sinEmoji(x[0]) : id.split('?')[0].replace('.html', ''); };

  // ============ likes y copias ============
  function corazon(x) {
    const b = el('button', { type: 'button', class: 'cm-like' + (x.gusta ? ' on' : ''), 'aria-pressed': String(!!x.gusta), title: x.gusta ? 'Quitar me gusta' : 'Me gusta' }, ico('pulgar'), el('b', {}, fmt(x.likes)));
    b.onclick = safe(async e => {
      e.stopPropagation(); if (!R?.cuenta) return cuenta('dar like');
      const si = !x.gusta, r = await api('POST', '/api/comunidad/' + x.id, { op: 'gusta', si });
      Object.assign(x, { gusta: si, likes: r.likes ?? x.likes + (si ? 1 : -1) }); $$(`.cm-like[data-id="${x.id}"]`).forEach(o => o.replaceWith(corazon(x)));
    });
    b.dataset.id = x.id; return b;
  }
  const cuenta = que => ventana('Hace falta tu cuenta', 'tiny', el('div', { class: 'modal-body' }, el('p', {}, `Para ${que} inicia sesión en LiveTok. Así cada persona cuenta una sola vez.`), el('p', { class: 'muted small' }, 'Ver y copiar no necesita cuenta.')),
    el('div', { class: 'modal-foot' }, el('span'), el('button', { class: 'btn primary', onclick: e => { e.target.closest('dialog').close(); go('account'); } }, 'Iniciar sesión')));
  const copiado = x => { if (x?.id) api('POST', '/api/comunidad/' + x.id, { op: 'copia' }).then(r => { if (r.copias != null) x.copias = r.copias; }).catch(() => {}); };

  // ============ ver un preset y ponerlo ============
  function verReglas(p, codigo, x) {
    const pon = modo => safe(async e => {
      const b = e.currentTarget; b.disabled = true; if (p.rules.some(r => r.actions.some(a => a.file || a.sound))) toast('Descargando los sonidos…');
      try { const r = await api('POST', '/api/compartir/pon', { codigo, modo }); copiado(x); await loadState(); d.close(); toast((modo === 'new' ? `Perfil «${r.nombre}» creado y activado` : 'Reglas añadidas a tu perfil') + (r.sounds?.failed?.length ? ` · ${r.sounds.failed.length} sonidos sin descargar` : ''), 'ok'); go('rules'); }
      finally { b.disabled = false; }
    });
    const d = ventana(p.name || 'Preset', 'small', el('div', { class: 'modal-body' },
      el('p', { class: 'muted' }, [x?.autor ? 'De ' + x.autor : '', p.game, `${p.rules.length} ${p.rules.length === 1 ? 'regla' : 'reglas'}`].filter(Boolean).join(' · ')), p.desc ? el('p', { class: 'cm-desc' }, p.desc) : null,
      el('div', { class: 'cm-reglas' }, p.rules.map(r => el('div', {}, el('b', {}, r.name), el('small', { class: 'muted' }, describeTrigger(r.trigger, r)), el('div', { class: 'chips-inline' }, r.actions.map(a => describeAction(a)))))),
      p.faltan?.length ? el('p', { class: 'muted small' }, `Usa ${p.faltan.length} ${p.faltan.length === 1 ? 'archivo que no tienes' : 'archivos que no tienes'}: podrás elegir los tuyos en cada regla.`) : null,
      p.quitado ? el('p', { class: 'muted small' }, `Por seguridad se quitaron ${p.quitado} cosas que no se pueden compartir, como enlaces o archivos de otro PC.`) : null),
    el('div', { class: 'modal-foot' }, el('button', { class: 'btn ghost', onclick: () => navigator.clipboard.writeText(codigo).then(() => toast('Código copiado', 'ok')) }, 'Copiar código'),
      el('div', { class: 'row' }, el('button', { class: 'btn soft', onclick: pon('append') }, 'Añadir a mi perfil'), el('button', { class: 'btn primary', onclick: pon('new') }, 'Usar'))));
  }
  /** Vista en vivo de un diseño, encajada en su tarjeta. */
  function muestra(ov, m) {
    const path = ov === 'goal.html' ? 'goal.html?id=' + encodeURIComponent(S.goals[0]?.id || '') : ov === 'dock.html' ? 'dock.html?id=1' : ov, mod = ovModel(path, m), [w, h] = mod.size(), f = el('iframe', { loading: 'lazy', tabindex: -1, title: 'Vista previa' }), box = el('div', { class: 'prev cm-prev' }, f);
    const cabe = () => { const a = box.clientWidth || 300, s = Math.min(a / w, 200 / h); Object.assign(f.style, { width: w + 'px', height: h + 'px', left: Math.round((a - w * s) / 2) + 'px', top: Math.round((200 - h * s) / 2) + 'px', transform: `scale(${s})` }); };
    new ResizeObserver(cabe).observe(box); f.src = mod.src(); return box;
  }
  function ponDiseno(p, x) {
    const a = p.ov === 'goal.html' ? S.goals.map(g => ['goal.html?id=' + encodeURIComponent(g.id), g.label]) : p.ov === 'dock.html' ? [['dock.html?id=1', 'Dock 1'], ['dock.html?id=2', 'Dock 2']] : [[p.ov, ovNombre(p.ov)]], o = { ov: a[0]?.[0] };
    if (!o.ov) return toast('Crea antes una meta', 'err');
    const usar = () => { const antes = ovSaved(o.ov); ovSend(ovId(o.ov), ovModel(o.ov, p.m).entry()); copiado(x); d.close(); toast('Diseño puesto en «' + a.find(y => y[0] === o.ov)[1] + '»', 'ok'); if (antes) deshacer(o.ov, antes); };
    const d = ventana(p.name || 'Diseño', 'small', el('div', { class: 'modal-body' }, muestra(o.ov, p.m), el('p', { class: 'muted' }, ['Para «' + ovNombre(p.ov === 'goal.html' ? a[0][0] : p.ov) + '»', x?.autor ? 'de ' + x.autor : ''].filter(Boolean).join(' · ')), p.desc ? el('p', { class: 'cm-desc' }, p.desc) : null,
      a.length > 1 ? fld('Ponerlo en', sel(o, 'ov', a)) : null, el('p', { class: 'muted small' }, 'Cambia el diseño que tenga ahora ese overlay. La URL que pusiste en OBS no cambia.')), el('div', { class: 'modal-foot' }, el('span'), el('button', { class: 'btn primary', onclick: usar }, 'Usar este diseño')));
  }
  function deshacer(ov, antes) { const t = el('div', { class: 'toast ok cm-des' }, 'Puedes volver al de antes ', el('button', { class: 'btn tiny soft', onclick: () => { ovSend(ovId(ov), antes); t.remove(); toast('Diseño anterior recuperado', 'ok'); } }, 'Deshacer')); $('#toasts').append(t); setTimeout(() => t.remove(), 15000); }
  const abrir = safe(async (codigo, x) => { const p = await api('POST', '/api/compartir/mira', { codigo }); p.tipo === 'diseno' ? ponDiseno(p, x) : verReglas(p, codigo, x); });
  const verDe = safe(async x => { const c = x.codigo || (await api('GET', '/api/comunidad/' + x.id)).codigo; await abrir(c, x); });
  window.LT_codigo = () => {
    const c = { t: '' }, d = ventana('Tengo un código', 'small', el('div', { class: 'modal-body' }, el('p', { class: 'muted' }, 'Pega el código que te pasaron. Antes de ponerlo verás lo que trae.'), el('textarea', { rows: 5, placeholder: 'LT1.…', 'aria-label': 'Código', oninput: e => { c.t = e.target.value; } })),
      el('div', { class: 'modal-foot' }, el('span'), el('button', { class: 'btn primary', onclick: safe(async () => { const t = c.t.trim(); if (!t) throw new Error('Pega el código'); await api('POST', '/api/compartir/mira', { codigo: t }); d.close(); abrir(t); }) }, 'Ver')));
  };

  // ============ compartir lo mío ============
  const JUEGOS = ['General', 'Minecraft', 'Roblox', 'GTA V', 'Fortnite', 'Terraria', 'Valheim', 'Subathon', 'Charla'];
  window.LT_compartir = (tipo = 'reglas') => {
    const o = { tipo, name: '', desc: '', game: 'General', ov: '', ids: new Set(S.rules.map(r => r.id)), autor: (S.settings.username || '').replace(/^@/, '') };
    const mios = Object.entries(S.overlays?.d || {}).filter(([, v]) => v?.m).map(([k]) => [k, k.startsWith('goal.html') ? 'Meta: ' + (S.goals.find(g => k.includes(encodeURIComponent(g.id)))?.label || 'barra') : ovNombre(k)]); o.ov = mios[0]?.[0] || '';
    const cuerpo = el('div', { class: 'modal-body' }), pie = el('div', { class: 'modal-foot' }), d = ventana('Compartir', 'small', cuerpo, pie);
    const manda = () => o.tipo === 'diseno' ? { tipo: 'diseno', ov: o.ov, m: ovSaved(o.ov)?.m, name: o.name, desc: o.desc } : { tipo: 'reglas', reglas: [...o.ids], name: o.name, desc: o.desc, game: o.game };
    const crea = safe(async () => {
      if (o.name.trim().length < 3) throw new Error('Ponle un nombre'); if (o.tipo === 'reglas' && !o.ids.size) throw new Error('Marca al menos una regla');
      const r = await api('POST', '/api/compartir', manda()); listo(r);
    });
    const paso1 = () => {
      const n = el('span', { class: 'muted small' }), cuenta = () => { n.textContent = `${o.ids.size} de ${S.rules.length}`; }; cuenta();
      cuerpo.replaceChildren(...[el('div', { class: 'seg' }, [['reglas', 'Mis reglas'], ['diseno', 'Un diseño de overlay']].map(([k, t]) => el('button', { class: k === o.tipo ? 'on' : '', onclick: () => { o.tipo = k; paso1(); } }, t))),
        el('div', { class: 'row mt' }, fld('Nombre', inp(o, 'name', { ph: o.tipo === 'reglas' ? 'Caos en Minecraft' : 'Top en azul neón' })), o.tipo === 'reglas' ? fld('Juego', el('span', {}, el('input', { list: 'cmJuegos', value: o.game, oninput: e => { o.game = e.target.value; } }), el('datalist', { id: 'cmJuegos' }, JUEGOS.map(j => el('option', { value: j }))))) : null),
        fld('Qué hace', el('textarea', { rows: 2, maxlength: 300, placeholder: 'Cuenta en una frase para qué sirve', oninput: e => { o.desc = e.target.value; } }, o.desc)),
        o.tipo === 'diseno' ? (mios.length ? fld('Overlay', sel(o, 'ov', mios, paso1)) : el('div', { class: 'empty' }, 'Primero cambia el diseño de un overlay con «Editar».'))
          : el('div', {}, el('div', { class: 'row' }, el('b', {}, 'Reglas'), n, el('button', { class: 'btn tiny ghost', onclick: () => { const t = o.ids.size < S.rules.length; o.ids = new Set(t ? S.rules.map(r => r.id) : []); paso1(); } }, o.ids.size < S.rules.length ? 'Marcar todas' : 'Quitar todas')),
            el('div', { class: 'cm-marca' }, S.rules.length ? S.rules.map(r => el('label', {}, el('input', { type: 'checkbox', checked: o.ids.has(r.id), onchange: e => { e.target.checked ? o.ids.add(r.id) : o.ids.delete(r.id); cuenta(); } }), el('span', {}, sinEmoji(r.name) || r.name))) : el('div', { class: 'empty' }, 'Este perfil no tiene reglas.'))),
        o.tipo === 'diseno' && o.ov ? muestra(o.ov, ovSaved(o.ov)?.m) : null].filter(Boolean));
      pie.replaceChildren(el('span', { class: 'muted small' }, 'Tus contraseñas y enlaces nunca se incluyen.'), el('button', { class: 'btn primary', disabled: (o.tipo === 'diseno' && !o.ov) || null, onclick: crea }, 'Crear código'));
    };
    const listo = r => {
      cuerpo.replaceChildren(...[el('p', {}, 'Tu código está listo. Quien lo tenga lo pega en LiveTok y le aparece igual.'), el('textarea', { rows: 4, readonly: true, class: 'mono', onclick: e => e.target.select() }, r.codigo),
        r.preset.quitado ? el('p', { class: 'muted small' }, `Se quitaron ${r.preset.quitado} cosas que no se pueden compartir: enlaces, webhooks, OBS o archivos de tu PC.`) : null,
        el('h3', { class: 'mt' }, 'Publicarlo para todos'), el('p', { class: 'muted small' }, 'Aparece en «De la comunidad» y la gente puede darle like y copiarlo. Se ve el nombre que escribas aquí. Al publicarlo aceptas las ', el('a', { href: '#legal', onclick: e => { e.preventDefault(); e.target.closest('dialog').close(); go('legal'); } }, 'condiciones'), '.'), fld('Tu nombre', inp(o, 'autor', { ph: 'Cómo quieres aparecer' }))].filter(Boolean));
      pie.replaceChildren(el('button', { class: 'btn ghost', onclick: paso1 }, 'Volver'), el('div', { class: 'row' }, el('button', { class: 'btn soft', onclick: () => navigator.clipboard.writeText(r.codigo).then(() => toast('Código copiado', 'ok')) }, 'Copiar código'),
        el('button', { class: 'btn primary', onclick: safe(async () => {
          const a = await api('GET', '/api/account').catch(() => ({})); if (!a.loggedIn) return cuenta('publicar');
          if (o.autor.trim().length < 2) throw new Error('Escribe tu nombre'); if (o.desc.trim().length < 10) { paso1(); throw new Error('Explica en una frase qué hace'); }
          await api('POST', '/api/comunidad', { codigo: r.codigo, autor: o.autor }); d.close(); toast('Publicado. ¡Gracias por compartir!', 'ok'); Object.assign(F, { tipo: o.tipo, orden: 'nuevos', q: '', juego: '' }); go('galeria');
        }) }, 'Publicar')));
    };
    paso1();
  };

  // ============ la galería ============
  function tarjeta(x) {
    const mal = !x.preset && x.tipo === 'diseno';
    const menu = x.mio || R.admin ? el('button', { class: 'btn tiny ghost', onclick: safe(async () => { if (await confirmBox('¿Quitar de la comunidad?', `«${x.nombre}» deja de verse. Quien lo haya copiado lo conserva.`, 'Quitar')) { await api('DELETE', `/api/comunidad/${x.id}/quita`); trae(); } }) }, 'Quitar')
      : el('button', { class: 'btn tiny ghost', title: 'Avisar de que algo está mal', onclick: safe(async () => { if (!R.cuenta) return cuenta('avisar'); const m = await ask('¿Qué pasa con esto?', 'Lo revisará el creador de LiveTok.', ''); if (m) { await api('POST', '/api/comunidad/' + x.id, { op: 'reporta', motivo: m }); toast('Gracias, se revisará', 'ok'); } }) }, 'Avisar');
    return el('div', { class: 'cm-card' + (x.oculto ? ' oculto' : '') }, x.tipo === 'diseno' && x.preset ? muestra(x.preset.ov, x.preset.m) : null,
      el('div', { class: 'cm-top' }, el('h3', {}, x.nombre), corazon(x)), el('p', { class: 'cm-de' }, `${x.autor} · ${hace(x.at)}`), el('p', { class: 'cm-desc' }, x.desc),
      el('div', { class: 'cm-pie' }, el('span', { class: 'tag' }, x.tipo === 'diseno' ? ovNombre(x.juego) : x.juego), x.tipo === 'reglas' ? el('span', { class: 'muted small' }, `${x.reglas} ${x.reglas === 1 ? 'regla' : 'reglas'}`) : null, x.copias ? el('span', { class: 'muted small' }, `copiado ${fmt(x.copias)} ${x.copias === 1 ? 'vez' : 'veces'}`) : null),
      x.oculto ? el('p', { class: 'muted small' }, 'Oculto hasta que se revise.') : null,
      el('div', { class: 'row' }, el('button', { class: 'btn primary', disabled: mal || null, onclick: () => verDe(x) }, x.tipo === 'diseno' ? 'Usar' : 'Ver y copiar'), R.admin && x.oculto ? el('button', { class: 'btn tiny soft', onclick: safe(async () => { await api('POST', '/api/comunidad/' + x.id, { op: 'oculta', si: false }); trae(); }) }, 'Volver a mostrar') : null, el('span', { class: 'grow' }), menu));
  }
  function pinta() {
    const h = $('#cmLista'); if (!h) return;
    $$('#cmTipo button').forEach(b => b.classList.toggle('on', b.dataset.t === F.tipo));
    const j = $('#cmJuego'); j.hidden = F.tipo !== 'reglas' || !R?.juegos?.length; if (R?.juegos) j.replaceChildren(el('option', { value: '' }, 'Todos los juegos'), ...R.juegos.map(x => el('option', { value: x, selected: x === F.juego }, x)));
    $('#cmOrden').value = F.orden;
    if (falla) return h.replaceChildren(el('div', { class: 'card vacio' }, ico('gente'), el('h2', {}, 'La comunidad no está disponible'), el('p', { class: 'muted' }, falla), el('div', { class: 'row cm-centro' }, el('button', { class: 'btn soft', onclick: () => trae() }, 'Reintentar'), el('button', { class: 'btn soft', onclick: LT_codigo }, 'Tengo un código'))));
    if (!R) return h.replaceChildren(el('p', { class: 'muted' }, 'Cargando…'));
    if (!lista.length) return h.replaceChildren(el('div', { class: 'card vacio' }, ico('gente'), el('h2', {}, F.q || F.juego ? 'No hay nada con eso' : F.orden === 'mios' ? 'Todavía no has publicado nada' : 'Todavía no hay nada aquí'), el('p', { class: 'muted' }, F.q || F.juego ? 'Prueba con otra palabra.' : 'Comparte lo tuyo y lo verá toda la comunidad.'), el('button', { class: 'btn primary', onclick: () => LT_compartir(F.tipo) }, 'Compartir lo mío')));
    h.replaceChildren(el('div', { class: 'cm-grid' }, lista.map(tarjeta)), ...(R.mas ? [el('div', { class: 'row cm-centro' }, el('button', { class: 'btn soft', onclick: () => trae(true) }, 'Ver más'))] : []));
  }
  async function trae(mas) {
    const n = ++pide; if (!mas) { R = null; falla = ''; pinta(); }
    try {
      const q = new URLSearchParams({ tipo: F.tipo, orden: F.orden, q: F.q, juego: F.tipo === 'reglas' ? F.juego : '', desde: mas ? lista.length : 0 }), r = await api('GET', '/api/comunidad?' + q);
      if (n !== pide) return; lista = mas ? [...lista, ...r.list] : r.list; R = { ...r, juegos: mas ? R?.juegos : r.juegos };
    } catch (e) { if (n !== pide) return; falla = e.message; }
    pinta();
  }
  let espera = 0;
  $('#cmTipo').append(...[['reglas', 'Presets'], ['diseno', 'Diseños de overlays']].map(([k, t]) => el('button', { 'data-t': k, onclick: () => { F.tipo = k; F.juego = ''; trae(); } }, t)));
  $('#cmOrden').append(...ORDEN.map(([k, t]) => el('option', { value: k }, t))); $('#cmOrden').onchange = e => { F.orden = e.target.value; trae(); };
  $('#cmJuego').onchange = e => { F.juego = e.target.value; trae(); };
  $('#cmQ').oninput = e => { F.q = e.target.value.trim(); clearTimeout(espera); espera = setTimeout(() => trae(), 350); };
  $('#cmComparte').onclick = () => LT_compartir(F.tipo); $('#cmCodigo').onclick = () => LT_codigo();
  LTX.onView.galeria = () => trae();
  // Accesos desde Reglas y Overlays.
  $('#view-rules .page-head .row')?.prepend(el('button', { class: 'btn soft', onclick: () => LT_codigo() }, 'Tengo un código'), el('button', { class: 'btn soft', onclick: () => LT_compartir('reglas') }, 'Compartir'));
  $('#btnDisenos') && ($('#btnDisenos').onclick = () => { F.tipo = 'diseno'; go('galeria'); });
})();
