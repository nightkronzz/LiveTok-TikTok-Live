// LiveTok · Minecraft: modos de juego (elegir, jugar y personalizar) y secciones de la pestaña.
const LTModos = (() => {
  const GR = { todos: 'Todos', construir: 'Construir', romper: 'Romper', correr: 'Saltar y correr', luchar: 'Sobrevivir y luchar', reflejos: 'Puntería y reflejos' };
  const TX = { titulo: ['Título', 'Sale al empezar, en la barra de arriba y en el marcador'], objetivo: ['Qué hay que hacer', 'Debajo del título'], gana: ['Al ganar', ''], pierde: ['Al perder', ''], cuenta: ['Durante la cuenta atrás', 'Debajo del número grande'], regalo: ['Aviso de cada regalo', '{quien} es el espectador y {que} lo que pasa'] };
  const MINI = Object.fromEntries([...'abcdefghijklmnopqrstuvwxyz'].map((c, i) => [c, [...'ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘǫʀѕᴛᴜᴠᴡхʏᴢ'][i]]));
  const sinTilde = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  const mini = s => [...String(s)].map(c => MINI[sinTilde(c).toLowerCase()] || c).join('');
  let D = null, L = null, cfg = {}, vivo = null, info = null, error = '', timer = null, grupo = 'todos', busca = '', sec = '', ficha = null, guardando = null;

  const datos = async () => { if (!D) [D, L] = await Promise.all([fetch('/modos.json').then(r => r.json()), fetch('/letras.json').then(r => r.json())]); };
  const modo = id => D.modos.find(m => m.id === id);
  const mio = id => cfg[id] || (cfg[id] = { op: {}, t: {}, x: {} });
  const val = (m, k) => { const v = mio(m.id).op?.[k]; return v == null ? m.op[k][0] : v; };
  const txt = (m, k) => mio(m.id).t?.[k] ?? m.t[k];
  const xx = (m, k, d) => mio(m.id).x?.[k] ?? d;

  // ---------- letras 3D ----------
  function letras(s, fam, alto) {
    const box = el('span', { class: 'mc-letras', role: 'img', 'aria-label': s }), k = alto / L.ch, orden = [...L.orden];
    for (const p of s.toUpperCase().split(' ')) {
      const w = el('span');
      for (const c of p) { let i = orden.indexOf(c); if (i < 0) i = orden.indexOf(sinTilde(c)); if (i < 0) continue;
        w.append(el('i', { style: `width:${(L.an[i] + 1) * k}px;height:${alto}px;background-image:url(/img/letras/${fam}.png);background-size:${L.cw * L.col * k}px auto;background-position:-${(i % L.col) * L.cw * k}px -${Math.floor(i / L.col) * alto}px` })); }
      box.append(w);
    }
    return box;
  }
  const familia = m => { const f = xx(m, 'fuente', 'auto'); return f === 'auto' || !L.f[f] && f !== 'no' ? m.fu : f; };

  // ---------- estado del servidor ----------
  /** Qué falta para poder jugar: [texto, botón, acción] o null. */
  function falta() {
    const s = S.mc || {};
    if (vivo && !info?.mod && s.tipo !== 'mod') return ['El servidor que usas lleva el plugin antiguo. Los modos nuevos necesitan el mod de LiveTok.', 'Ver cómo', () => seccion('srv')];
    if ((S.settings.mcMode || 'java') !== 'java') return ['Los modos de juego son para Minecraft Java. En Bedrock tienes los minijuegos del add-on.'];
    if (vivo) return null;
    const e = s.enlace || {};
    if (LTFuera.fuera()) {
      if (LTFuera.via() === 'rcon') return error ? ['Tu servidor no responde por RCON.', 'Revisar', () => seccion('srv')] : ['Conectando con tu servidor…'];
      return e.falta === 'espera' || !e.falta ? ['Conectando con tu servidor…'] : [e.motivo + '.', e.falta === 'pausa' ? '' : 'Ver los pasos', () => seccion('srv')];
    }
    if (e.conectado && e.falta === '' && (s.state === 'stopped' || !s.installed)) return [e.sitio ? `Estás jugando en «${e.sitio}», que ya lleva el mod.` : 'Estás en un servidor que ya lleva el mod.', 'Jugar ahí', LTFuera.usa];
    if (s.installed) {
      if (s.tipo === 'paper') return ['Tu servidor usa el plugin antiguo. Los modos necesitan el mod: LiveTok cambia el servidor y conserva tu mundo.', 'Ver cómo', () => seccion('srv')];
      if (s.state === 'stopped') return s.eula ? ['Tu servidor está apagado.', 'Iniciar servidor', async () => { await api('POST', '/api/mc/start'); toast('Iniciando servidor…'); }] : ['Falta aceptar las condiciones de Minecraft para iniciar tu servidor.', 'Ir al servidor', () => seccion('srv')];
      if (s.state === 'starting') return ['El servidor se está iniciando. Cuando termine, entra en Minecraft con la dirección «localhost».'];
      if (s.state === 'installing') return ['Se está creando el servidor. Puede tardar unos minutos.'];
      if (error) return ['El servidor no responde al mod. Reinícialo y se actualiza solo.', 'Ir al servidor', () => seccion('srv')];
      return ['Conectando con el servidor…'];
    }
    return ['Para jugar necesitas un servidor de Minecraft. LiveTok lo crea por ti.', 'Crear mi servidor', () => seccion('srv')];
  }
  const accion = (id, a, msg) => safe(async e => { const b = e?.currentTarget; if (b) b.disabled = true; try { const r = await api('POST', '/api/mc/modo/' + id, { accion: a }); toast(msg || r.result, 'ok'); } finally { if (b) b.disabled = false; } setTimeout(carga, 500); });

  function pintaVivo() {
    const h = $('#modoVivo'); if (!h || !D) return; const f = falta(), m = vivo?.modo && modo(vivo.modo);
    if (f) return h.replaceChildren(el('div', { class: 'modo-aviso' }, el('span', {}, f[0]), f[1] ? el('button', { class: 'btn primary', onclick: safe(f[2]) }, f[1]) : null));
    if (!m) return h.replaceChildren(el('div', { class: 'modo-aviso lista' }, el('span', {}, LTFuera.fuera() || (S.mc?.players || []).length || !S.mc?.installed ? (info?.jugadores || []).some(j => !j.mod) ? 'Todo listo. ' + info.jugadores.filter(j => !j.mod).map(j => j.n).join(', ') + ' juega sin el mod: verá una versión más sencilla.' : 'Todo listo. Elige un modo y dale a Jugar.' : 'El servidor está en marcha. Entra en Minecraft con la dirección «localhost» y elige un modo.')));
    h.replaceChildren(el('div', { class: 'modo-vivo', style: `--c1:${m.c[0]};--c2:${m.c[1]}` },
      el('img', { src: `/img/modos/${m.id}.webp`, alt: '' }),
      el('div', { class: 'grow' }, el('b', {}, txt(m, 'titulo')), el('small', {}, { PREPARANDO: 'Construyendo la arena…', JUGANDO: vivo.cuenta >= 0 ? `Aguanta: ${vivo.cuenta}` : vivo.info, GANADO: '¡Ronda ganada!', PERDIDO: 'Ronda perdida' }[vivo.estado] || vivo.info || '')),
      el('span', { class: 'modo-cifra' }, el('b', {}, String(vivo.victorias)), el('small', {}, 'victorias')), el('span', { class: 'modo-cifra' }, el('b', {}, String(vivo.derrotas)), el('small', {}, 'derrotas')),
      el('div', { class: 'row', style: 'margin:0' }, el('button', { class: 'btn soft', onclick: accion(m.id, 'reset', 'Otra ronda') }, 'Reiniciar ronda'), el('button', { class: 'btn soft', onclick: () => abre(m.id) }, 'Personalizar'), el('button', { class: 'btn danger', onclick: accion(m.id, 'stop', 'Modo terminado') }, 'Salir del modo'))));
  }

  // ---------- lista ----------
  const juega = m => safe(async e => {
    const b = e.currentTarget; b.disabled = true;
    try { await api('POST', '/api/mc/modo/' + m.id, { accion: 'start' }); toast(`${m.n}: ${m.id === 'tntbox' ? 'generando el mundo de TNT' : ['supervivencia', 'caos', 'borde'].includes(m.id) ? 'empieza en tu mundo' : 'construyendo la arena'}`, 'ok'); } finally { b.disabled = false; }
    setTimeout(carga, 600);
  });
  function pintaLista() {
    const g = $('#modoGrid'); if (!g || !D) return; const q = sinTilde(busca.toLowerCase());
    $('#modoFiltro').replaceChildren(...Object.entries(GR).map(([k, n]) => el('button', { class: k === grupo ? 'on' : '', onclick: () => { grupo = k; pintaLista(); } }, n)));
    const l = D.modos.filter(m => (grupo === 'todos' || m.g === grupo) && (!q || sinTilde((m.n + ' ' + m.d + ' ' + m.ef.map(e => e[1]).join(' ')).toLowerCase()).includes(q)));
    g.replaceChildren(...l.map(m => el('article', { class: 'modo' + (vivo?.modo === m.id ? ' on' : ''), 'data-id': m.id, style: `--c1:${m.c[0]};--c2:${m.c[1]}` },
      el('button', { class: 'modo-img', onclick: () => abre(m.id), 'aria-label': 'Personalizar ' + m.n }, el('img', { src: `/img/modos/${m.id}.webp`, alt: '', loading: 'lazy' }), vivo?.modo === m.id ? el('span', { class: 'modo-on' }, 'En juego') : null),
      el('div', { class: 'modo-txt' }, el('h3', {}, m.n), el('p', {}, m.d)),
      el('div', { class: 'modo-pie' }, el('button', { class: 'btn primary', onclick: juega(m) }, 'Jugar'), el('button', { class: 'btn soft', onclick: () => abre(m.id) }, 'Personalizar')))));
    if (!l.length) g.replaceChildren(el('p', { class: 'muted' }, 'Ningún modo coincide con la búsqueda.'));
  }

  // ---------- ficha de un modo ----------
  const guarda = m => { clearTimeout(guardando); const e = $('#modoGuardado'); if (e) e.textContent = 'Guardando…'; guardando = setTimeout(safe(async () => { const r = await api('PUT', '/api/mc/modo/' + m.id, mio(m.id)); cfg[m.id] = r.cfg; const s = $('#modoGuardado'); if (s) s.textContent = 'Guardado'; }), 500); };
  const pon = (m, k, clave, v, def) => { const o = mio(m.id)[k] || (mio(m.id)[k] = {}); if (v === def || v === '' && k === 't') delete o[clave]; else o[clave] = v; guarda(m); pantalla(m); };

  /** Cómo se verá en Minecraft: barra de arriba, título, aviso y marcador. */
  function pantalla(m) {
    const h = $('#modoPantalla'); if (!h) return; const c1 = xx(m, 'c1', m.c[0]), c2 = xx(m, 'c2', m.c[1]), fam = familia(m), est = xx(m, 'letra', 'mini') === 'mini' ? mini : s => s, avis = xx(m, 'avisos', 'titulo');
    const lleno = s => s.replace('{jugador}', S.settings.minecraftPlayer?.startsWith('@') ? 'Tú' : S.settings.minecraftPlayer || 'Tú').replace('{victorias}', '3').replace('{derrotas}', '1').replace('{meta}', String(val(m, 'meta')));
    const ver = ficha.ver, t = ver === 'gana' ? lleno(txt(m, 'gana')) : ver === 'cuenta' ? '3' : lleno(txt(m, 'titulo')), sub = ver === 'gana' ? est('victorias') + ' 4/' + val(m, 'meta') : est(lleno(txt(m, ver === 'cuenta' ? 'cuenta' : 'objetivo')));
    const gr = s => el('b', { class: 'mc-gr' }, s), aviso = () => { const [a, ...r] = txt(m, 'regalo').split('{quien}'), q = m.ef[0]?.[1] || 'TNT', trozo = s => s.replace('{que}', q); return el('span', {}, trozo(a), r.length ? gr('Ana_99') : null, trozo(r.join(''))); };
    h.style.cssText = `--c1:${c1};--c2:${c2};background-image:url(/img/modos/${m.id}.webp)`;
    h.replaceChildren(
      el('div', { class: 'mc-barra' }, el('span', {}, gr(est(lleno(txt(m, 'titulo')))), ' │ ' + (ver === 'cuenta' ? est('aguanta') + ' 3' : '42%')), el('i', {}, el('i', { style: `width:${ver === 'cuenta' ? 30 : 42}%` }))),
      el('div', { class: 'mc-tit' }, fam === 'no' ? el('b', { class: 'mc-gr grande' }, t.toUpperCase()) : letras(t, fam, ver === 'cuenta' ? 74 : t.length > 18 ? 26 : t.length > 11 ? 34 : 44), el('span', { class: 'mc-sub' }, sub)),
      ver === 'regalo' && avis !== 'no' ? el('div', { class: 'mc-aviso' + (avis === 'barra' ? ' abajo' : '') }, aviso()) : null,
      el('div', { class: 'mc-tabla' }, el('b', { class: 'mc-gr' }, lleno(txt(m, 'titulo')).toUpperCase()), el('span', {}, est('victorias'), el('b', {}, ' 3/' + val(m, 'meta'))), el('span', {}, est('derrotas'), el('b', {}, ' 1')), el('span', {}, gr('Ana_99'), ' ' + (m.ef[0]?.[1] || ''))));
    h.classList.toggle('con-aviso', ver === 'regalo'); $$('#modoVer button').forEach(b => b.classList.toggle('on', b.dataset.v === ver));
  }

  function campoOp(m, k) {
    const [def, min, max, label] = m.op[k], e = label.match(/^([^:]+):\s*(\d+ .+)$/), v = val(m, k), set = x => pon(m, 'op', k, Math.max(min, Math.min(max, Math.round(+x || 0))), def);
    if (e) { const ops = e[2].split(' · ').map(s => s.match(/^(\d+) (.+)$/)).filter(Boolean); return el('label', { class: 'field' }, e[1], el('select', { onchange: ev => set(ev.target.value) }, ops.map(o => el('option', { value: o[1], selected: +o[1] === v }, o[2][0].toUpperCase() + o[2].slice(1))))); }
    if (min === 0 && max === 1) return el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: v > 0, onchange: ev => set(ev.target.checked ? 1 : 0) }), el('i'), ' ' + label);
    const n = el('input', { type: 'number', min, max, value: v, onchange: ev => { set(ev.target.value); ev.target.value = r.value = val(m, k); } }), r = el('input', { type: 'range', min, max, value: v, 'aria-label': label, oninput: ev => { n.value = ev.target.value; }, onchange: ev => set(ev.target.value) });
    return el('div', { class: 'modo-op' }, el('span', {}, label), r, n);
  }
  const PEST = {
    regalos: ['Regalos', m => {
      const p = S.presets.find(x => x.id === 'modo-' + m.id); if (!p) return [el('p', { class: 'muted' }, 'Sin regalos preparados.')];
      const usa = mode => safe(async e => { const b = e.currentTarget; b.disabled = true; if (p.sounds) toast('Descargando los sonidos…'); try { const r = await api('POST', `/api/presets/${p.id}/apply`, { mode }); applyProfiles(r); if (r.media) { S.media = r.media; renderMedia(); } toast(mode === 'new' ? `Perfil «${p.name}» creado y activado` : 'Regalos añadidos a tu perfil', 'ok'); } finally { b.disabled = false; } });
      return [el('p', { class: 'muted' }, 'Estos regalos ya están preparados para este modo, de menos a más. Después puedes cambiarlos en Acciones.'),
        el('div', { class: 'row wrap' }, el('button', { class: 'btn primary', onclick: usa('new') }, 'Usar estos regalos'), el('button', { class: 'btn soft', onclick: usa('append') }, 'Añadirlos a mi perfil actual')),
        el('div', { class: 'modo-reg' }, p.rules.map(r => { const [a, ...b] = r.name.split(' → '), g = giftByName(a); return el('div', {}, g ? giftIcon(g, 30) : el('span', { class: 'modo-pt' }), el('b', {}, g?.name || a), el('span', {}, b.join(' → '))); }))];
    }],
    opciones: ['Opciones', m => [el('p', { class: 'muted' }, 'Los cambios se guardan solos y se aplican en la siguiente ronda.'), el('div', { class: 'modo-ops' }, Object.keys(m.op).map(k => campoOp(m, k))),
      Object.keys(mio(m.id).op || {}).length ? el('button', { class: 'btn ghost', onclick: () => { mio(m.id).op = {}; guarda(m); pinta(m); } }, 'Volver a los valores de fábrica') : null]],
    textos: ['Textos y estilo', m => {
      const sel = (lab, k, def, ops) => el('label', { class: 'field' }, lab, el('select', { onchange: e => { pon(m, 'x', k, e.target.value, def); } }, ops.map(([v, n]) => el('option', { value: v, selected: xx(m, k, def) === v }, n))));
      const fams = [['auto', L.f[m.fu]], ...Object.entries(L.f).filter(([f]) => f !== m.fu), ['no', 'Normal']], el1 = xx(m, 'fuente', 'auto');
      return [el('div', { class: 'modo-tx' }, Object.entries(TX).map(([k, [n, ay]]) => el('label', { class: 'field' }, n, el('input', { value: txt(m, k), maxlength: 80, onfocus: () => { ficha.ver = k === 'gana' ? 'gana' : k === 'cuenta' ? 'cuenta' : k === 'regalo' ? 'regalo' : 'titulo'; pantalla(m); }, oninput: e => pon(m, 't', k, e.target.value, m.t[k]) }), ay ? el('small', { class: 'muted' }, ay) : null))),
        el('p', { class: 'muted small' }, 'Puedes escribir {jugador}, {victorias}, {derrotas} y {meta} en cualquier texto.'),
        el('div', { class: 'lbl' }, 'Letra de los títulos'),
        el('div', { class: 'modo-fams' }, fams.map(([f, n]) => el('button', { type: 'button', class: el1 === f || f === 'auto' && el1 === m.fu ? 'on' : '', 'aria-pressed': String(el1 === f), title: n, onclick: () => { pon(m, 'x', 'fuente', f, 'auto'); pinta(m); } }, f === 'no' ? el('b', { class: 'mc-gr', style: `--c1:${xx(m, 'c1', m.c[0])};--c2:${xx(m, 'c2', m.c[1])}` }, 'ABC') : letras('ABC', f === 'auto' ? m.fu : f, 26), el('small', {}, n)))),
        el('div', { class: 'modo-cols' },
          el('label', { class: 'field' }, 'Color 1', el('input', { type: 'color', value: xx(m, 'c1', m.c[0]), oninput: e => pon(m, 'x', 'c1', e.target.value, m.c[0]) })),
          el('label', { class: 'field' }, 'Color 2', el('input', { type: 'color', value: xx(m, 'c2', m.c[1]), oninput: e => pon(m, 'x', 'c2', e.target.value, m.c[1]) })),
          sel('Paisaje de alrededor', 'amb', 'auto', Object.entries(D.ambientes)), sel('Avisos de regalos', 'avisos', 'titulo', [['titulo', 'En el centro'], ['barra', 'Pequeños, abajo'], ['no', 'No mostrar']]), sel('Textos pequeños', 'letra', 'mini', [['mini', 'Mayúsculas pequeñas'], ['normal', 'Letra normal']])),
        el('p', { class: 'muted small' }, 'Las letras con relieve se ven con el mod puesto en tu Minecraft. Sin él se ve el mismo texto con los colores de arriba.'),
        el('button', { class: 'btn ghost', onclick: () => { mio(m.id).t = {}; mio(m.id).x = {}; guarda(m); pinta(m); pantalla(m); } }, 'Volver a los textos de fábrica')];
    }],
    efectos: ['Probar efectos', m => {
      const T = { x: 'Molestan', a: 'Ayudan', f: 'Fiesta' }, col = { a: 'ayuda', f: 'fiesta' }, enc = (id, n, k) => el('div', { class: 'modo-ef ' + (col[k] || '') },
        el('button', { title: 'Probar ahora', onclick: safe(async () => { const r = await api('POST', '/api/mc/lt', { cmd: `e ${id} ${n} by=LiveTok` }); const t = String(r.result || '').replace(/§./g, '').replace('[LiveTok] ', ''); toast(t || 'Enviado', /§c/.test(r.result) ? 'err' : 'ok'); }) }, nomEf(m, id, n)),
        el('button', { class: 'mas', title: 'Asignar a un regalo', 'aria-label': 'Asignar a un regalo', onclick: () => regla(m, id, n) }, '+'));
      const lista = (t, arr) => arr.length ? [el('h3', { class: 'rbx-group' }, t), el('div', { class: 'modo-efs' }, arr.map(a => enc(...a)))] : [];
      const filtra = e => { const q = sinTilde(e.target.value.toLowerCase()); $$('#modoCuerpo .modo-efs').forEach(g => { let n = 0; g.querySelectorAll('.modo-ef').forEach(x => { const si = sinTilde(x.textContent.toLowerCase()).includes(q); x.classList.toggle('hidden', !si); n += si; }); g.classList.toggle('hidden', !n); g.previousElementSibling.classList.toggle('hidden', !n); }); };
      return [el('p', { class: 'muted' }, 'Toca un efecto para probarlo en la partida. Con + lo asignas a un regalo.'), el('input', { type: 'search', placeholder: 'Buscar efecto', 'aria-label': 'Buscar efecto', oninput: filtra }), ...lista('Solo de este modo', m.ef.map(([id, , n, k]) => [id, n, k])), ...['x', 'a', 'f'].flatMap(k => lista('En todos los modos · ' + T[k], Object.entries(D.comunes).filter(([, c]) => c[3] === k).map(([id, c]) => [id, c[1], k])))
        , ...lista('Criaturas con el nombre del espectador', Object.keys(D.mobs).map(id => [id, 1, 'x']))];
    }]
  };
  function nomEf(m, id, n) { const p = m?.ef.find(e => e[0] === id), c = D.comunes[id], t = p?.[1] || c?.[0] || D.mobs[id] || id; return !p && c?.[2] === 's' ? `${t} (${n} s)` : n > 1 ? `${t} ×${n}` : t; }
  /** Abre una regla nueva con el efecto puesto, para elegir solo el regalo. */
  function regla(m, id, n) {
    $('#modoDialog').close(); go('rules'); openRule(-1); const t = nomEf(m, id, n);
    draft.name = t; F().name.value = t; draft.actions = [{ type: 'alert', title: '{nick}', text: `envió {count}× {gift} → ${t}`, image: 'gift', duration: 4, style: 'gift' }, { type: 'minecraft', command: `lt e ${id} ${n} by={user} p={player}`, repeat: 1 }]; renderActions(); $('#giftSelect').click();
  }
  function pinta(m) {
    $('#modoPest').replaceChildren(...Object.entries(PEST).map(([k, [n]]) => el('button', { type: 'button', role: 'tab', class: ficha.p === k ? 'on' : '', onclick: () => { ficha.p = k; ficha.ver = 'titulo'; pinta(m); pantalla(m); } }, n)));
    $('#modoCuerpo').replaceChildren(...PEST[ficha.p][1](m).filter(Boolean));
  }
  function abre(id) {
    const m = modo(id), d = $('#modoDialog'); ficha = { id, p: ficha?.p || 'regalos', ver: 'titulo' };
    d.replaceChildren(el('div', { class: 'modal-head' }, el('h2', {}, m.n), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body modo-ficha' },
        el('div', { class: 'modo-izq' }, el('div', { class: 'mc-pantalla', id: 'modoPantalla' }), el('div', { class: 'seg', id: 'modoVer' }, [['titulo', 'Al empezar'], ['regalo', 'Con un regalo'], ['cuenta', 'Cuenta atrás'], ['gana', 'Al ganar']].map(([k, n]) => el('button', { type: 'button', 'data-v': k, onclick: () => { ficha.ver = k; pantalla(m); } }, n))),
          el('p', {}, m.d), el('div', { class: 'row wrap' }, el('button', { class: 'btn primary lg', onclick: juega(m) }, 'Jugar'), el('span', { class: 'muted small', id: 'modoGuardado' }))),
        el('div', { class: 'modo-der' }, el('div', { class: 'seg', id: 'modoPest', role: 'tablist' }), el('div', { id: 'modoCuerpo' }))));
    pinta(m); if (!d.open) d.showModal(); pantalla(m); d.querySelector('.modal-body').scrollTop = 0;
  }

  // ---------- secciones de la pestaña ----------
  const SEC = [['modos', 'Modos de juego'], ['srv', 'Mi servidor'], ['mas', 'Herramientas']];
  function seccion(s) {
    sec = s; const java = (S.settings.mcMode || 'java') === 'java';
    $('#mcSec').classList.toggle('hidden', !java); $('#mcSec').replaceChildren(...SEC.map(([k, n]) => el('button', { class: k === sec ? 'on' : '', onclick: () => seccion(k) }, n)));
    $$('#view-minecraft [data-sec]').forEach(d => { if (!d.dataset.pasa || d.dataset.sec !== sec) d.classList.toggle('hidden', java ? d.dataset.sec !== sec : d.dataset.sec !== 'mas' || !d.dataset.bedrock); });
    if (s === 'modos') carga(); if (s === 'srv') { LTFuera.pinta(); LTMundo.pinta(); LTMundo.carga(); } else LTFuera.pinta();
  }
  async function carga() {
    try {
      await datos();
      // Con el servidor apagado la respuesta tarda unos segundos: lo que ya se sabe se enseña al momento.
      if (!$('#modoGrid').children.length) { cfg = S.settings.modos || cfg; pintaLista(); if (S.mc?.installed && S.mc.state !== 'running') pintaVivo(); }
      const r = await api('GET', '/api/mc/modo'); if (!ficha || !$('#modoDialog').open) cfg = r.cfg || {}; const antes = vivo?.modo; vivo = r.estado; info = r.info; LTMundo.gente(info?.jugadores, vivo?.modo || ''); LTFuera.gente(info?.jugadores); error = r.error || ''; if (!$('#modoGrid').children.length || antes !== vivo?.modo) pintaLista();
    } catch (e) { error = e.message; vivo = null; if (D && !$('#modoGrid').children.length) pintaLista(); }
    pintaVivo();
  }
  const viejo = LTX.onView.minecraft;
  LTX.onView.minecraft = () => {
    viejo?.(); seccion(sec || 'modos'); clearInterval(timer);
    timer = setInterval(() => { if (!$('#view-minecraft').classList.contains('active')) { clearInterval(timer); return; } if (!document.hidden && (sec === 'modos' || sec === 'srv' && (S.mc?.state === 'running' || LTFuera.fuera()))) carga(); }, 2500);
  };
  $('#modoBusca').addEventListener('input', e => { busca = e.target.value; pintaLista(); });
  $('#modosSuma').addEventListener('change', safe(async e => { S.settings = await api('PUT', '/api/settings', { modosSuma: e.target.checked }); }));
  LTX.onState.push(() => { $('#modosSuma').checked = S.settings.modosSuma !== false; });
  $$('#mcMode button').forEach(b => b.addEventListener('click', () => setTimeout(() => seccion(sec || 'modos'), 400)));
  return { abre, seccion, carga, avisa: () => { if (sec === 'modos') pintaVivo(); }, enJuego: () => vivo?.modo || '' };
})();