// LiveTok 2.10 · Luces, comentario destacado, barra de energía, votación del modo de Minecraft, copias de los ajustes y buscador.
'use strict';
(() => {
  const boton = (t, cls, f) => el('button', { type: 'button', class: 'btn ' + cls, onclick: safe(f) }, t);
  const nota = t => el('p', { class: 'muted small' }, t);
  const quitar = (que, f) => el('button', { type: 'button', class: 'btn tiny ghost', title: 'Quitar', 'aria-label': 'Quitar ' + que, onclick: safe(f) }, '✕');

  // Con otra ventana delante, el fondo del panel deja de moverse.
  const foco = si => document.documentElement.classList.toggle('sin-foco', !si);
  addEventListener('focus', () => foco(true)); addEventListener('blur', () => foco(false));

  // ============ acciones nuevas para las reglas ============
  const EFECTOS = [['fijo', 'Color fijo'], ['parpadeo', 'Parpadeo'], ['respira', 'Respira'], ['arcoiris', 'Arcoíris'], ['sirena', 'Sirena'], ['fiesta', 'Fiesta']];
  let LUCES = { on: true, lista: [] }, MODOS = [];
  Object.assign(ACT, { luces: ['💡', 'Luces'], destaca: ['💬', 'Destacar el comentario'], azar: ['🎲', 'Una regla al azar'], mcvoto: ['🗳', 'Votar el modo de Minecraft'], mcmodo: ['⛏', 'Modo de Minecraft'], perfil: ['📁', 'Cambiar de perfil'] });
  Object.assign(FIELDS, {
    luces: [['luz', 'Cuál', 'select', () => [['', 'Todas'], ...LUCES.lista.map(l => [l.id, l.nombre])]], ['color', 'Color', 'luz'], ['efecto', 'Efecto', 'select', () => EFECTOS], ['brillo', 'Brillo (1-100)', 'number'], ['segundos', 'Duración (s)', 'number']],
    destaca: [['seconds', 'Duración (s; 0 = hasta que lo quites)', 'number']],
    azar: [['reglas', 'Cuáles pueden salir', 'reglas', null, 'wide']],
    mcvoto: [['cuantos', 'Entre cuántos modos', 'number'], ['seconds', 'Tiempo para votar (s)', 'number']],
    mcmodo: [['modo', 'Modo', 'select', () => MODOS.map(m => [m.id, m.n])], ['op', 'Qué hacer', 'select', () => [['start', 'Empezar'], ['stop', 'Parar'], ['reset', 'Reiniciar']]]],
    perfil: [['perfil', 'Perfil', 'select', () => S.profiles.map(p => [p.id, p.name])]],
  });
  Object.assign(DEFAULTS, { luces: { color: '#a855f7', efecto: 'parpadeo', brillo: 100, segundos: 5 }, destaca: { seconds: 12 }, azar: { reglas: [] }, mcvoto: { cuantos: 4, seconds: 45 }, mcmodo: { op: 'start' }, perfil: {} });
  const elegirColor = (a, k = 'color') => {
    const c = el('input', { type: 'color', 'aria-label': 'Color', value: /^#/.test(a[k] || '') ? a[k] : '#a855f7', oninput: e => { a[k] = e.target.value; } });
    const ver = () => c.classList.toggle('hidden', !/^#/.test(a[k] || '#'));
    const s = el('select', { 'aria-label': 'De dónde sale el color', onchange: e => { a[k] = e.target.value || c.value; ver(); } }, [['', 'Elegir'], ['azar', 'Al azar'], ['monedas', 'Según el regalo']].map(([v, t]) => el('option', { value: v, selected: v ? a[k] === v : /^#/.test(a[k] || '#') }, t)));
    ver(); return el('div', { class: 'luz-color' }, s, c);
  };
  CAMPOS.luz = (a, k, t, cls) => el('div', { class: 'field ' + (cls || '') }, t, elegirColor(a, k));
  CAMPOS.reglas = (a, k, t, cls) => {
    const l = (FX_RULES || []).filter(r => r.id !== S.rules[editing]?.id), si = new Set(a[k] || []);
    return el('div', { class: 'field ' + (cls || '') }, t, l.length ? el('div', { class: 'azar-lista' }, l.map(r => el('label', {}, el('input', { type: 'checkbox', checked: si.has(r.id), onchange: e => { e.target.checked ? si.add(r.id) : si.delete(r.id); a[k] = [...si]; } }), (r.profile ? r.profile + ' › ' : '') + r.name))) : nota('Todavía no hay otras reglas. Crea antes las que quieras que puedan salir.'));
  };
  const cargaModos = async () => { if (!MODOS.length) MODOS = (await fetch('/modos.json').then(r => r.json())).modos || []; };
  LTX.describe = { luces: a => (EFECTOS.find(x => x[0] === a.efecto) || EFECTOS[0])[1].toLowerCase(), destaca: () => '', azar: a => `${(a.reglas || []).length} reglas`, mcvoto: a => `entre ${a.cuantos || 4}`, mcmodo: a => MODOS.find(m => m.id === a.modo)?.n || a.modo, perfil: a => S.profiles.find(p => p.id === a.perfil)?.name || '' };

  // ============ Ajustes → Luces ============
  const TIPO = { wled: 'WLED', hue: 'Philips Hue', govee: 'Govee', lifx: 'LIFX' };
  let halladas = null, buscando = false;
  const luz = async x => { LUCES = await api('POST', '/api/luces', x); pintaLuces(); };
  function filaLuz(l) {
    const falta = l.tipo === 'hue' && !l.lista;
    const cual = l.tipo === 'hue' && l.lista ? el('select', { 'aria-label': 'Qué bombillas', onchange: safe(e => luz({ op: 'edita', id: l.id, luz: e.target.value })) }, el('option', { value: l.luz }, l.luz ? 'Las que elegiste' : 'Todas')) : null;
    if (cual) cual.onpointerdown = cual.onfocus = async () => { cual.onpointerdown = cual.onfocus = null; try { const b = await api('POST', '/api/luces', { op: 'bombillas', id: l.id }); cual.replaceChildren(...b.map(([v, t]) => el('option', { value: v, selected: v === l.luz }, t))); } catch (e) { toast(e.message, 'err'); } };
    return el('div', { class: 'luz' }, el('input', { value: l.nombre, 'aria-label': 'Nombre de la luz', onchange: safe(e => luz({ op: 'edita', id: l.id, nombre: e.target.value })) }), el('span', { class: 'tag' }, TIPO[l.tipo] || l.tipo), el('span', { class: 'muted small' }, l.ip), cual,
      el('div', { class: 'row' }, falta ? boton('Enlazar', 'tiny primary', async () => { await luz({ op: 'enlaza', id: l.id }); toast('Puente enlazado', 'ok'); }) : boton('Probar', 'tiny soft', async () => { await api('POST', '/api/luces', { op: 'prueba', id: l.id, color: 'azar', efecto: 'parpadeo', segundos: 4 }); toast('Mira la luz', 'ok'); }), quitar(l.nombre, () => luz({ op: 'quita', id: l.id }))),
      falta ? el('p', { class: 'muted small' }, 'Pulsa el botón redondo del puente Hue y luego «Enlazar».') : null);
  }
  function pintaLuces() {
    const h = $('#setLuces'); if (!h || h.contains(document.activeElement) && document.activeElement.matches('input:not([type=checkbox])')) return;
    const ip = el('input', { placeholder: '192.168.1.40', 'aria-label': 'Dirección IP de la luz' });
    const pon = x => safe(async () => { await luz({ op: 'pon', ...x }); if (halladas) halladas = halladas.map(y => y.ip === x.ip ? { ...y, puesta: true } : y); pintaLuces(); toast('Luz añadida', 'ok'); });
    h.replaceChildren(...[el('div', { class: 'card-head' }, el('h2', {}, 'Luces'), LUCES.lista.length ? el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: LUCES.on, onchange: safe(e => luz({ op: 'on', si: e.target.checked })) }), el('i'), 'Activadas') : null),
      nota('Tus luces cambian con los regalos y luego vuelven a como estaban. Valen WLED, Philips Hue, Govee y LIFX en la misma red que este PC. En Govee activa antes «Control por LAN» en su app.'),
      ...LUCES.lista.map(filaLuz),
      el('div', { class: 'row wrap' }, el('button', { type: 'button', class: 'btn ' + (LUCES.lista.length ? 'soft' : 'primary'), disabled: buscando, onclick: safe(async () => { buscando = true; halladas = null; pintaLuces(); try { halladas = await api('POST', '/api/luces/busca'); } finally { buscando = false; pintaLuces(); } }) }, buscando ? 'Buscando…' : 'Buscar luces'), ip, boton('Añadir por IP', 'soft', () => { const v = ip.value.trim(); if (!v) throw new Error('Escribe la dirección de la luz'); ip.blur(); return pon({ ip: v })(); })),
      halladas ? halladas.length ? el('div', {}, halladas.map(x => el('div', { class: 'luz hallada' }, el('b', {}, x.nombre), el('span', { class: 'tag' }, TIPO[x.tipo]), el('span', { class: 'muted small' }, x.ip), x.puesta ? el('span', { class: 'muted small' }, 'Ya está') : boton('Añadir', 'tiny primary', pon(x))))) : nota('No encontré ninguna. Comprueba que esté encendida y en la misma red, o escribe su IP.') : null,
      LUCES.lista.length ? nota('Para usarlas, crea una regla y añade la acción «Luces».') : null].filter(Boolean));
  }

  // ============ Ajustes → Copias ============
  const MOTIVO = { dia: 'Automática', version: 'Al actualizar', antes: 'Antes de un cambio', manual: 'Hecha por ti' };
  const cuando = t => new Date(t).toLocaleString('es', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
  let COPIAS = null;
  const copia = async x => { COPIAS = await api('POST', '/api/copias', x); pintaCopias(); };
  function pintaCopias() {
    const h = $('#setCopias'); if (!h || !COPIAS) return; const ab = h.querySelector('details')?.open;
    h.replaceChildren(el('h3', { class: 'mt' }, 'Copias automáticas'), nota(COPIAS.lista.length ? `LiveTok guarda una al día y otra antes de cada cambio grande. La última es del ${cuando(COPIAS.lista[0].t)}.` : 'LiveTok guarda una al día y otra antes de cada cambio grande.'),
      el('div', { class: 'row' }, boton('Hacer una ahora', 'soft', async () => { await copia({ op: 'crea' }); toast('Copia guardada', 'ok'); })),
      COPIAS.lista.length ? el('details', { class: 'mas', open: ab || null }, el('summary', {}, el('b', {}, 'Volver a una copia'), el('span', { class: 'muted small' }, `${COPIAS.lista.length} guardadas`)), el('div', { class: 'mas-c' }, COPIAS.lista.map(c => el('div', { class: 'copia' },
        el('div', {}, el('b', {}, cuando(c.t)), el('small', { class: 'muted' }, `${MOTIVO[c.motivo] || c.motivo} · ${c.reglas} ${c.reglas === 1 ? 'regla' : 'reglas'}`)),
        boton('Recuperar', 'tiny soft', async () => { if (await confirmBox('¿Volver a esta copia?', `Todo queda como estaba el ${cuando(c.t)}: reglas, overlays, puntos y ajustes. Antes se guarda una copia de lo que tienes ahora.`, 'Recuperar')) await copia({ op: 'recupera', id: c.id }); }),
        quitar('la copia', async () => { if (await confirmBox('¿Borrar esta copia?', cuando(c.t), 'Borrar')) await copia({ op: 'borra', id: c.id }); }))))) : null);
  }
  function avisoRescate() {
    if (!COPIAS?.rescate) return;
    confirmBox('Tus ajustes estaban dañados', `El archivo no se podía leer, quizá por un apagón. LiveTok usa la copia del ${cuando(COPIAS.rescate)}: revisa lo que cambiaste después.`, 'Entendido').then(() => copia({ op: 'visto' })).catch(() => {});
  }

  // ============ Dinámicas → Barra de energía ============
  TOOLS.push(['energia', 'Barra de energía']); TOOL_G[0][1].splice(4, 0, 'energia');
  let EN = null;
  const pintaEnergia = () => { const h = $('#enViva'); if (!h) return; const f = EN && EN.fiesta > Date.now(); h.replaceChildren(el('div', { class: 'en-barra' + (f ? ' llena' : '') }, el('i', { style: `width:${EN?.v || 0}%` })), el('small', { class: 'muted' }, f ? '¡Llena!' : `${Math.round(EN?.v || 0)} %` + (EN?.veces ? ` · se ha llenado ${EN.veces} ${EN.veces === 1 ? 'vez' : 'veces'}` : ''))); };
  TOOL_FN.energia = () => {
    const c = FX.energia, h = el('div', { class: 'card' }); autoSave(h, 'energia', c); setTimeout(pintaEnergia);
    h.append(el('div', { class: 'card-head' }, el('h2', {}, 'Ajustes'), guardado()),
      row(fld('Nombre', inp(c, 'nombre')), fld('Fiesta al llenarse (s)', inp(c, 'segundos', { type: 'number', min: 3, max: 120 }))),
      fld('Al llenarse, lanzar', sel(c, 'rule', ruleOpts)),
      sw(c, 'adapta', 'Que cueste más cuando haya más gente'),
      el('div', { class: 'mas-lista' }, mas('en-suma', 'Cuánto suma cada cosa', 'en % de la barra', row(...[['monedas', 'Cada moneda'], ['likes', 'Cada 100 likes'], ['chat', 'Un mensaje'], ['follow', 'Un seguidor'], ['share', 'Un compartido'], ['sub', 'Una suscripción']].map(([k, t]) => fld(t, inp(c, k, { type: 'number', min: 0, step: .1 })))), fld('Lo que baja cada segundo', inp(c, 'baja', { type: 'number', min: 0, max: 50, step: .1 })))));
    return el('div', { class: 'grid-2' }, el('div', { class: 'card' }, el('div', { class: 'card-head' }, el('h2', {}, 'Barra de energía')), nota('Todo lo que hace tu público la carga, y baja sola si se quedan quietos. Al llenarse hay fiesta y puede lanzar una regla. Funciona mientras su overlay está abierto.'), el('div', { id: 'enViva', class: 'en-viva' }), urlBox('energia.html')), h);
  };

  // ============ Minecraft: que elija el chat ============
  function votar() {
    const o = { cuantos: 4, seconds: 45 };
    const d = el('dialog', { class: 'modal tiny', onclick: e => { if (e.target === d) d.close(); }, onclose: () => d.remove() },
      el('div', { class: 'modal-head' }, el('h2', {}, 'Que el chat elija el modo'), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body' }, el('p', { class: 'muted' }, 'Salen varios modos al azar y tu público vota escribiendo el número. El que gane empieza solo. Se ve en el overlay «Encuesta por chat».'), row(fld('Entre cuántos', inp(o, 'cuantos', { type: 'number', min: 2, max: 6 })), fld('Tiempo para votar (s)', inp(o, 'seconds', { type: 'number', min: 10, max: 900 })))),
      el('div', { class: 'modal-foot' }, el('span'), boton('Empezar la votación', 'primary', async () => { await api('POST', '/api/mc/voto', o); d.close(); toast('Votación abierta: el chat escribe 1, 2, 3…', 'ok'); })));
    document.body.append(d); d.showModal();
  }
  $('.modo-busca')?.append(el('button', { type: 'button', class: 'btn soft', id: 'btnModoVoto', onclick: votar }, 'Que vote el chat'));

  // ============ comentario destacado ============
  let D = null;
  const barra = el('div', { class: 'card dest hidden', id: 'destacado' }); $('#dlHead')?.after(barra);
  function pintaDestacado() {
    const si = D && (!D.hasta || D.hasta > Date.now()); barra.classList.toggle('hidden', !si); if (!si) return;
    barra.replaceChildren(el('span', { class: 'tag' }, 'En pantalla'), el('p', {}, el('b', {}, D.user.nick + ' '), D.comment), boton('Quitar', 'tiny soft', () => api('POST', '/api/destaca', { quita: true })));
    if (D.hasta) { clearTimeout(pintaDestacado.t); pintaDestacado.t = setTimeout(pintaDestacado, D.hasta - Date.now() + 60); }
  }
  window.LT_destaca = e => api('POST', '/api/destaca', { user: e.user, comment: e.comment, platform: e.platform }).then(() => toast('Se ve en el overlay «Comentario destacado»', 'ok')).catch(x => toast(x.message, 'err'));

  // ============ buscador ============
  const norm = s => String(s).toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  function destello(n) { if (!n) return; for (let p = n.parentElement; p; p = p.parentElement) if (p.tagName === 'DETAILS') p.open = true; n.scrollIntoView({ block: 'center' }); n.classList.remove('destello'); void n.offsetWidth; n.classList.add('destello'); setTimeout(() => n.classList.remove('destello'), 1800); }
  function indice() {
    const o = [], pon = (t, de, f, mas = '') => o.push({ t, de, f, n: norm(t), m: norm(mas) });
    for (const [v, , nombre, tabs] of LT_MENU) { if (v === 'panel') continue; if (!tabs) { pon(nombre, 'Apartado', () => go(v)); continue; } for (const [t, n] of tabs) pon(n, nombre, () => go(t)); }
    for (const [k, n] of TOOLS) pon(sinEmoji(n), 'Dinámicas', () => { toolTab = k; go('tools'); });
    for (const [, , l] of ovGroups()) for (const [n, d, p] of l) pon(sinEmoji(n), 'Overlay', () => { ovCat = 'all'; go('overlays'); setTimeout(() => destello($$('#overlayGrid [data-ruta]').find(c => c.dataset.ruta === p) || $$('#overlayGrid [data-ruta]').find(c => c.dataset.ruta.split('?')[0] === p.split('?')[0])), 60); }, d);
    S.rules.forEach((r, i) => pon(r.name, 'Regla', () => { go('rules'); openRule(i); }));
    for (const h of $$('#view-settings .card h2')) pon(sinEmoji(h.textContent), 'Ajustes', () => { go('settings'); setTimeout(() => destello(h.closest('.card')), 60); }, h.closest('.card').querySelector('p')?.textContent);
    for (const p of S.presets || []) pon(p.name, 'Preset', () => { gameFilter = 'Todos'; go('presets'); renderPresets(); setTimeout(() => destello($$('#presetGrid .preset').find(c => c.querySelector('h3')?.textContent === p.name)), 60); }, p.description);
    for (const [, l] of window.LT_FAQ || []) for (const [q, a] of l) pon(q, 'Pregunta', () => { go('faq'); setTimeout(() => { $('#faqQ').value = q; $('#faqQ').dispatchEvent(new Event('input')); $('#faqList details')?.setAttribute('open', ''); }, 250); }, a);
    return o;
  }
  const PESO = { Apartado: 6, Dinámicas: 5, Overlay: 4, Ajustes: 4, Regla: 3, Preset: 2, Pregunta: 0 };
  function busca(l, q) {
    const w = norm(q).split(/\s+/).filter(Boolean); if (!w.length) return l.filter(x => PESO[x.de] === undefined || x.de === 'Apartado').slice(0, 40);
    return l.map(x => { let s = 0; for (const p of w) { const k = (' ' + x.n).includes(' ' + p) ? 6 : x.n.includes(p) ? 4 : p.length > 3 && x.m.includes(p) ? 1 : 0; if (!k) return null; s += k; } return [s * 4 + (PESO[x.de] ?? 5) - x.n.length / 60, x]; }).filter(Boolean).sort((a, b) => b[0] - a[0]).slice(0, 40).map(x => x[1]);
  }
  let abierta = null;
  function buscador() {
    if (abierta) return abierta.close(); if (document.querySelector('dialog[open]')) return;
    const l = indice(), q = el('input', { type: 'search', placeholder: 'Busca un apartado, un overlay, una regla o una duda', 'aria-label': 'Buscar en LiveTok', autocomplete: 'off' }), lista = el('div', { class: 'bus-lista', role: 'listbox' }); let i = 0, r = [];
    const marca = () => [...lista.children].forEach((b, k) => { b.classList.toggle('on', k === i); if (k === i) b.scrollIntoView({ block: 'nearest' }); });
    const abre = x => { d.close(); x.f(); };
    const pinta = () => { r = busca(l, q.value); i = 0; lista.replaceChildren(...(r.length ? r.map(x => el('button', { type: 'button', role: 'option', onclick: () => abre(x) }, el('span', {}, x.t), el('small', {}, x.de))) : [el('p', { class: 'empty' }, 'Nada con esas palabras')])); marca(); lista.scrollTop = 0; };
    q.oninput = pinta;
    const d = abierta = el('dialog', { class: 'modal small busca', 'aria-label': 'Buscar', onclick: e => { if (e.target === d) d.close(); }, onclose: () => { abierta = null; d.remove(); }, onkeydown: e => {
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); if (r.length) { i = (i + (e.key === 'ArrowDown' ? 1 : -1) + r.length) % r.length; marca(); } } else if (e.key === 'Enter' && r[i]) { e.preventDefault(); abre(r[i]); } } }, q, lista);
    document.body.append(d); pinta(); d.showModal(); q.focus();
  }
  $('#btnBusca').onclick = buscador;
  document.addEventListener('keydown', e => { if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === 'k') { e.preventDefault(); buscador(); } });

  // ============ arranque ============
  let visto = false;
  LTX.onState.push(async () => {
    cargaModos().catch(() => {});
    if (!panelLocal) { $('#setLuces')?.remove(); $('#setCopias')?.remove(); return; }
    LUCES = await api('GET', '/api/luces').catch(() => LUCES); pintaLuces();
    COPIAS = await api('GET', '/api/copias').catch(() => null); pintaCopias(); if (!visto) { visto = true; avisoRescate(); }
  });
  LTX.onMsg.push(m => {
    if (m.kind === 'energia') { EN = m; pintaEnergia(); }
    if (m.kind === 'destaca') { D = m.d; pintaDestacado(); }
  });
})();
