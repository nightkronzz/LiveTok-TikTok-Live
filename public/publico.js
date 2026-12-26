// LiveTok 2.5 · Pausa general, clips, cadenas, retos, juegos del chat, tienda, logros, rachas, clanes, bienvenida y ficha de cada espectador.
'use strict';
(() => {
  // ============ acciones nuevas para las reglas ============
  const JUEGOS = [['trivia', 'Trivia'], ['ahorcado', 'Ahorcado'], ['numero', 'Adivina el número']];
  Object.assign(ACT, { juego: ['🎮', 'Juego del chat'], clip: ['🎬', 'Guardar un clip en OBS'], pausa: ['⏸', 'Pausar todo'] });
  Object.assign(FIELDS, { juego: [['juego', 'Juego', 'select', () => [['azar', 'Uno al azar'], ...JUEGOS]]], clip: [['name', 'Nombre del momento', 'text']], pausa: [] });
  Object.assign(DEFAULTS, { juego: { juego: 'azar' }, clip: { name: '' }, pausa: {} });
  TOOLS.push(['juegos', 'Juegos del chat'], ['tienda', 'Tienda de puntos'], ['cadenas', 'Reglas en cadena'], ['retos', 'Retos del live'], ['logros', 'Logros y rachas'], ['clanes', 'Clanes'], ['bienvenida', 'Bienvenida'], ['momentos', 'Pausa, clips y avisos']);

  const nuevoId = p => p + Date.now().toString(36) + (Math.random() * 1296 | 0).toString(36);
  const quitar = f => el('button', { type: 'button', class: 'btn tiny ghost', title: 'Quitar', 'aria-label': 'Quitar', onclick: f }, '✕');
  const activo = (obj, key, on) => el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: obj[key] !== false, 'aria-label': 'Activo', onchange: e => { obj[key] = e.target.checked; on?.(); } }), el('i'));
  const nota = t => el('p', { class: 'muted small' }, t);
  const boton = (t, cls, f) => el('button', { type: 'button', class: 'btn ' + cls, onclick: safe(f) }, t);
  const dibujo = (n, cls = 'pu-ico') => LTI.img(LTI.has(n) ? n : 'star', '', cls);
  const nivelN = n => el('span', { class: 'n' }, n);
  const Moneda = () => FX.currency.charAt(0).toUpperCase() + FX.currency.slice(1);
  /** Ventana con las imágenes de LiveTok para elegir una. */
  function elegirIcono(cb) {
    const d = el('dialog', { class: 'modal small', onclick: e => { if (e.target === d) d.close(); }, onclose: () => d.remove() },
      el('div', { class: 'modal-head' }, el('h2', {}, 'Elegir imagen'), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body' }, el('div', { class: 'ico-grid' }, LTI.list.map(i => el('button', { type: 'button', class: 'ico-opt', title: i.label, onclick: () => { cb(i.name); d.close(); } }, LTI.img(i.name, i.label, 'ico-big'), el('small', {}, i.label))))));
    document.body.append(d); d.showModal();
  }
  const botonIcono = (obj, on) => { const b = el('button', { type: 'button', class: 'pu-pic', title: 'Cambiar imagen', onclick: () => elegirIcono(n => { obj.icon = n; b.replaceChildren(dibujo(n)); on(); }) }, dibujo(obj.icon)); return b; };
  /** Panel de un overlay o herramienta que se guarda solo; espera a tener los ajustes. */
  const conFX = f => { const box = el('div'), pon = () => box.replaceChildren(f()); FX ? pon() : loadFX().then(pon).catch(() => {}); return box; };
  const solo = (key, f) => () => conFX(() => { const h = el('div'), put = autoSave(h, key, FX[key]); h.append(...[f(FX[key], put)].flat().filter(Boolean)); return h; });

  // ============ juegos del chat ============
  let JUEGO = null;
  function pintaJuego() {
    const h = $('#puJuego'); if (!h) return;
    const j = JUEGO?.activo ? JUEGO : null, u = JUEGO && !JUEGO.activo ? JUEGO : null;
    const que = x => x.tipo === 'trivia' ? x.pregunta : x.tipo === 'ahorcado' ? `${x.pista}: ${x.letras.map(l => l || '_').join(' ')}` : `Entre ${fmt(x.lo)} y ${fmt(x.hi)}`;
    h.replaceChildren(...(j ? [el('span', { class: 'tag' }, 'Jugando ahora'), el('p', {}, que(j)), boton('Terminar juego', 'soft', () => api('POST', '/api/juego/para'))]
      : [el('div', { class: 'row wrap' }, ...JUEGOS.map(([k, n]) => boton(n, 'soft', () => api('POST', '/api/juego/' + k))), boton('Uno al azar', 'primary', () => api('POST', '/api/juego/azar'))),
        u?.ganador ? nota(`Último: ganó ${u.ganador.nick || u.ganador}`) : null].filter(Boolean)));
  }
  TOOL_FN.juegos = () => {
    const c = FX.juegos, card = el('div', { class: 'card' }), put = autoSave(card, 'juegos', c), lista = el('div');
    const draw = () => lista.replaceChildren(...c.preguntas.map((p, i) => el('div', { class: 'pu-preg' }, el('div', { class: 'row' }, inp(p, 'q', { ph: 'Pregunta', cls: 'grow' }), quitar(() => { c.preguntas.splice(i, 1); draw(); put(); })),
      el('div', { class: 'row wrap' }, inp(p, 'a', { ph: 'Respuesta buena', cls: 'bien' }), ...[0, 1, 2].map(k => inp(p.m ||= ['', '', ''], k, { ph: 'Respuesta mala' }))))),
      el('button', { type: 'button', class: 'btn tiny soft', onclick: () => { c.preguntas.push({ q: '', a: '', m: ['', '', ''] }); draw(); } }, '＋ Pregunta'));
    draw();
    card.append(head('Ajustes', guardado()),
      row(fld('Premio en ' + FX.currency, inp(c, 'premio', { type: 'number', min: 0 })), fld('Tiempo (s)', inp(c, 'segundos', { type: 'number', min: 15, max: 600 })), fld('El número llega a', inp(c, 'hasta', { type: 'number', min: 10 }))),
      row(sw(c, 'auto', 'Que salga uno solo mientras estás en directo'), fld('Cada (min)', inp(c, 'cada', { type: 'number', min: 3 }))),
      el('div', { class: 'row wrap' }, el('span', { class: 'muted small' }, 'Cuáles salen:'), ...JUEGOS.map(([k, n]) => el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: c.tipos.includes(k), onchange: e => { c.tipos = e.target.checked ? [...c.tipos, k] : c.tipos.filter(x => x !== k); } }), el('i'), n))),
      el('div', { class: 'mas-lista' },
        mas('ju-mias', 'Mis preguntas y palabras', c.preguntas.length ? `${c.preguntas.length} ${c.preguntas.length === 1 ? 'pregunta' : 'preguntas'}` : 'además de las que trae LiveTok', lista,
          fld('Palabras para el ahorcado, una por línea', el('textarea', { rows: 4, placeholder: 'Mi mascota: Rocky', oninput: e => { c.palabras = e.target.value; } }, c.palabras || ''), 'Escribe «pista: palabra»'),
          sw(c, 'soloMias', 'Usar solo las mías')),
        mas('ju-regla', 'Cuando alguien gana', 'lanzar además una regla', fld('Regla', sel(c, 'rule', ruleOpts)))));
    setTimeout(async () => { JUEGO = (await api('GET', '/api/juego').catch(() => ({}))).juego; pintaJuego(); });
    return el('div', { class: 'grid-2' }, el('div', { class: 'card' }, head('Juegos del chat'), nota('El chat responde escribiendo y quien acierta gana puntos. Trae 110 preguntas y 124 palabras.'), el('div', { id: 'puJuego' }), urlBox('juego.html')), card);
  };

  // ============ tienda de puntos ============
  const TIPOS = [['efecto', 'Efecto'], ['sonido', 'Sonido'], ['voz', 'Leer su mensaje'], ['susto', 'Susto'], ['regla', 'Una regla mía']];
  const EFECTOS = [['confetti', 'Confeti'], ['fireworks', 'Fuegos artificiales'], ['hearts', 'Corazones'], ['rain', 'Lluvia'], ['shake', 'Temblor'], ['flash', 'Destello']];
  TOOL_FN.tienda = () => {
    const c = FX.tienda, card = el('div', { class: 'card' }), put = autoSave(card, 'tienda', c), lista = el('div', { class: 'pu-lista' });
    const extra = (x, d) => x.tipo === 'efecto' ? sel(x, 'arg', EFECTOS) : x.tipo === 'regla' ? sel(x, 'arg', ruleOpts('(elige una regla)'))
      : x.tipo === 'sonido' ? el('span', { class: 'row pu-son' }, sel(x, 'arg', [['', audioFiles().length ? '(elige un sonido)' : '(busca uno)'], ...audioFiles().map(f => [f, f])]), el('button', { type: 'button', class: 'btn tiny soft', onclick: () => openSoundSearch(f => { x.arg = f; d(); put(); }, x.name) }, 'Buscar')) : el('span', { class: 'muted small' }, x.tipo === 'voz' ? 'Lee lo que escriba detrás' : 'Imagen y grito');
    const draw = () => lista.replaceChildren(...c.list.map((x, i) => el('div', { class: 'pu-item' + (x.on === false ? ' off' : '') }, activo(x, 'on', draw), botonIcono(x, put), inp(x, 'name', { ph: 'Nombre' }),
      sel(x, 'tipo', TIPOS, () => { x.arg = x.tipo === 'efecto' ? 'confetti' : ''; draw(); }), extra(x, draw), fld('Cuesta', inp(x, 'cost', { type: 'number', min: 1 })), fld('Espera (s)', inp(x, 'cooldown', { type: 'number', min: 0 })),
      el('span', { class: 'pu-fin' }, boton('Probar', 'tiny soft', async () => { await put(); await api('POST', '/api/tienda/prueba', { id: x.id }); }), quitar(() => { c.list.splice(i, 1); draw(); put(); })))));
    draw();
    card.append(head('Tienda de puntos', guardado(), sw(c, 'enabled', 'Abierta')),
      nota(`El chat escribe ${FX.commands.shop} para ver la lista y ${FX.commands.buy} con el número para canjear. Los sonidos y efectos salen en el overlay de alertas.`), lista,
      row(boton('＋ Añadir premio', 'primary', () => { c.list.push({ id: nuevoId('t'), on: true, name: 'Nuevo premio', icon: 'gift', cost: 100, cooldown: 10, tipo: 'efecto', arg: 'confetti' }); draw(); put(); })), urlBox('tienda.html'));
    return card;
  };

  // ============ reglas en cadena ============
  TOOL_FN.cadenas = () => {
    const l = FX.cadenas, card = el('div', { class: 'card' }), put = autoSave(card, 'cadenas', l), lista = el('div');
    const draw = () => lista.replaceChildren(...(l.length ? l.map((c, i) => el('div', { class: 'pu-cadena' + (c.enabled === false ? ' off' : '') },
      el('div', { class: 'row' }, activo(c, 'enabled', draw), inp(c, 'name', { ph: 'Nombre de la cadena', cls: 'grow' }), quitar(() => { l.splice(i, 1); draw(); put(); })),
      el('div', { class: 'row wrap pu-regs' }, ...c.gifts.flatMap((g, k) => [k ? el('span', { class: 'muted' }, '+') : null, el('span', { class: 'pu-reg' }, giftField(g, 'gift', 'giftCoins', put), c.gifts.length > 2 ? quitar(() => { c.gifts.splice(k, 1); draw(); put(); }) : null)].filter(Boolean)),
        c.gifts.length < 6 ? el('button', { type: 'button', class: 'btn tiny soft', onclick: () => { c.gifts.push({ gift: '' }); draw(); } }, '＋ Regalo') : null),
      row(fld('En menos de (s)', inp(c, 'seconds', { type: 'number', min: 5, max: 3600 })), fld('Hace esto', sel(c, 'rule', ruleOpts('(elige una regla)')))),
      row(sw(c, 'same', 'Los tiene que mandar la misma persona'), sw(c, 'aviso', 'Avisar en pantalla al completarla'))))
      : [el('div', { class: 'empty' }, 'Aún no tienes ninguna. Por ejemplo: Rosa + GG + Perfume en un minuto = tu regla más loca.')]));
    draw();
    card.append(head('Reglas en cadena', guardado()), nota('Cuando llegan todos estos regalos en poco tiempo se lanza una regla especial. El orden da igual.'), lista,
      row(boton('＋ Nueva cadena', 'primary', () => { l.push({ id: nuevoId('c'), name: 'Cadena ' + (l.length + 1), enabled: true, gifts: [{ gift: 'Rose' }, { gift: 'GG' }], seconds: 60, same: false, aviso: true, rule: '' }); draw(); put(); })));
    return card;
  };

  // ============ retos del live ============
  const METRICAS = [['coins', 'monedas'], ['likes', 'likes'], ['follows', 'seguidores nuevos'], ['viewers', 'espectadores a la vez'], ['shares', 'veces compartido'], ['gifts', 'regalos'], ['subs', 'suscripciones'], ['chats', 'mensajes']];
  let RETOS = [];
  const metrica = m => METRICAS.find(x => x[0] === m)?.[1] || m;
  function filaReto(r) {
    const p = r.target ? Math.min(100, r.valor / r.target * 100) : 0, op = o => safe(() => api('POST', '/api/retos/' + encodeURIComponent(r.id), { op: o }));
    return el('div', { class: 'pu-reto' + (r.hecho ? ' hecho' : r.listo ? ' listo' : '') }, el('div', { class: 'pu-reto-t' }, el('b', {}, r.text), el('small', { class: 'muted' }, r.hecho ? 'Hecho' : r.listo ? 'Conseguido: te toca cumplirlo' : `${fmt(r.valor)} de ${fmt(r.target)} ${metrica(r.metric)}`)),
      el('i', { class: 'pu-barra', style: `--p:${p}%` }), r.hecho ? el('button', { type: 'button', class: 'btn tiny ghost', onclick: op('pendiente') }, 'Deshacer') : r.listo ? el('button', { type: 'button', class: 'btn tiny primary', onclick: op('hecho') }, 'Ya lo hice') : null);
  }
  function pintaRetos() { for (const h of $$('.pu-retos')) h.replaceChildren(...(RETOS.length ? RETOS.map(filaReto) : [el('div', { class: 'empty' }, 'Aquí verás cómo van.')])); const c = $('#dlRetos'); if (c) c.hidden = !RETOS.length; }
  TOOL_FN.retos = () => {
    const l = FX.retos, card = el('div', { class: 'card' }), put = autoSave(card, 'retos', l), lista = el('div');
    const draw = () => lista.replaceChildren(...(l.length ? l.map((r, i) => el('div', { class: 'pu-cadena' + (r.on === false ? ' off' : '') },
      el('div', { class: 'row' }, activo(r, 'on', draw), inp(r, 'text', { ph: 'Qué vas a hacer', cls: 'grow' }), quitar(() => { l.splice(i, 1); draw(); put(); })),
      row(fld('Al llegar a', inp(r, 'target', { type: 'number', min: 1 })), fld('De', sel(r, 'metric', METRICAS)), fld('Además lanzar', sel(r, 'rule', ruleOpts)))))
      : [el('div', { class: 'empty' }, 'Por ejemplo: «Canto una canción» al llegar a 5.000 monedas.')]));
    draw();
    card.append(head('Retos del live', guardado()), nota('Cosas que prometes hacer cuando el live llegue a una cantidad. Empiezan de cero en cada live.'), lista,
      row(boton('＋ Nuevo reto', 'primary', () => { l.push({ id: nuevoId('r'), on: true, text: '', metric: 'coins', target: 5000, rule: '' }); draw(); put(); })), urlBox('retos.html'));
    setTimeout(pintaRetos);
    return el('div', { class: 'grid-2' }, card, el('div', { class: 'card' }, head('Cómo van ahora'), el('div', { class: 'pu-retos' })));
  };

  // ============ logros y rachas ============
  const LOGRO_M = [['gifts', 'regalos enviados'], ['coins', 'monedas en total'], ['single', 'monedas de un solo regalo'], ['likes', 'likes en total'], ['chats', 'mensajes escritos'], ['streak', 'lives seguidos'], ['visits', 'lives visitados'], ['hours', 'horas en tus lives'], ['level', 'nivel de puntos'], ['wins', 'juegos ganados'], ['follow', 'seguir (1)'], ['shop', 'canjes en la tienda']];
  TOOL_FN.logros = () => {
    const c = FX.logros, r = FX.racha, card = el('div', { class: 'card' }), put = autoSave(card, 'logros', c), lista = el('div', { class: 'pu-lista' });
    const draw = () => lista.replaceChildren(...c.list.map((x, i) => el('div', { class: 'pu-item logro' + (x.on === false ? ' off' : '') }, activo(x, 'on', draw), botonIcono(x, put), inp(x, 'name', { ph: 'Nombre' }), inp(x, 'n', { type: 'number', min: 1 }), sel(x, 'metric', LOGRO_M), quitar(() => { c.list.splice(i, 1); draw(); put(); }))));
    draw();
    card.append(head('Logros', guardado(), sw(c, 'enabled', 'Activados')), nota('Medallas que cada espectador gana una sola vez. Se ven en su ficha y en el overlay de avisos.'),
      row(fld(Moneda() + ' por cada logro', inp(c, 'puntos', { type: 'number', min: 0 })), sw(c, 'aviso', 'Anunciarlos en el live')), lista,
      row(boton('＋ Nuevo logro', 'primary', () => { c.list.push({ id: nuevoId('l'), on: true, name: 'Nuevo logro', icon: 'medal-1', metric: 'coins', n: 5000 }); draw(); put(); })));
    const cr = el('div', { class: 'card' }); autoSave(cr, 'racha', r);
    cr.append(head('Racha de asistencia', guardado(), sw(r, 'enabled', 'Activada')), nota(`Quien viene varios lives seguidos gana más cada vez. Lo consulta con ${FX.commands.streak}.`),
      row(fld(Moneda() + ' por live seguido', inp(r, 'puntos', { type: 'number', min: 0 })), fld('Deja de subir a los', inp(r, 'max', { type: 'number', min: 1 }))), nota('Con 10 y 7, el tercer live seguido da 30 y a partir del séptimo da 70.'), urlBox('avisos.html'));
    return el('div', { class: 'grid-2 pu-ancho' }, card, cr);
  };

  // ============ clanes ============
  let CLANES = null;
  function pintaClanes() {
    const h = $('#puClanes'); if (!h || !CLANES) return;
    const haz = (id, b) => safe(async () => { CLANES = { ...CLANES, ...await api('POST', '/api/clanes/' + encodeURIComponent(id), b) }; pintaClanes(); })();
    h.replaceChildren(...(CLANES.clanes?.length ? CLANES.clanes.map((c, i) => el('div', {}, nivelN(i + 1), el('input', { type: 'color', value: c.color, 'aria-label': 'Color', onchange: e => haz(c.id, { color: e.target.value }) }), el('span', { class: 'name' }, el('b', {}, c.name), el('small', { class: 'muted' }, ` ${fmt(c.n)} ${c.n === 1 ? 'persona' : 'personas'} · ${fmt(c.total)} en total`)), el('span', { class: 'v' }, fmt(c.pts)),
      el('button', { type: 'button', class: 'btn tiny ghost', title: 'Cambiar nombre', onclick: async () => { const n = await ask('Cambiar nombre', 'Nombre del clan', c.name); if (n) haz(c.id, { name: n }); } }, 'Nombre'),
      quitar(async () => { if (await confirmBox('¿Borrar el clan?', `${c.name} y sus puntos. Sus miembros se quedan sin clan.`, 'Borrar')) haz(c.id, { borra: true }); }))) : [el('div', { class: 'empty' }, 'Todavía no hay clanes. Crea los primeros o deja que los cree el chat.')]));
  }
  TOOL_FN.clanes = () => {
    const c = FX.clanes, card = el('div', { class: 'card' }), nuevo = { n: '' }; autoSave(card, 'clanes', c);
    card.append(head('Clanes', guardado(), sw(c, 'enabled', 'Activados')), nota(`Cada quien entra en un clan escribiendo ${FX.commands.clan} y el nombre. Sus regalos y likes suman puntos para el clan.`),
      sw(c, 'libres', 'El chat puede crear clanes nuevos'), urlBox('clanes.html'));
    const crea = async () => { if (!nuevo.n.trim()) throw new Error('Escribe un nombre'); CLANES = await api('POST', '/api/clanes', { name: nuevo.n }); nuevo.n = ''; txt.value = ''; pintaClanes(); };
    const txt = inp(nuevo, 'n', { ph: 'Nombre del clan nuevo', cls: 'grow' });
    setTimeout(async () => { CLANES = await api('GET', '/api/clanes').catch(() => null); pintaClanes(); });
    return el('div', { class: 'grid-2' }, card, el('div', { class: 'card' }, head('Puntos en este live'), el('div', { class: 'row' }, txt, boton('Crear', 'soft', crea)), el('div', { class: 'toplist', id: 'puClanes' })));
  };

  // ============ bienvenida ============
  TOOL_FN.bienvenida = () => {
    const c = FX.bienvenida, card = el('div', { class: 'card' }), put = autoSave(card, 'bienvenida', c), son = el('span');
    const draw = () => son.replaceChildren(fld('Sonido de entrada', el('span', { class: 'row pu-son' }, sel(c, 'sound', [['', '(ninguno)'], ...audioFiles().map(f => [f, f])]), el('button', { type: 'button', class: 'btn tiny soft', onclick: () => openSoundSearch(f => { c.sound = f; draw(); put(); }, 'fanfarria') }, 'Buscar')))); draw();
    card.append(head('Bienvenida para quienes más apoyan', guardado(), sw(c, 'enabled', 'Activada')), nota('Cuando entra a tu live alguien que ha donado mucho, se le recibe como se merece. Una vez por live.'),
      row(fld('Los mejores (puestos)', inp(c, 'top', { type: 'number', min: 1, max: 100 })), fld('Que hayan donado al menos (monedas)', inp(c, 'minCoins', { type: 'number', min: 1 }))),
      sw(c, 'alerta', 'Alerta en pantalla'), fld('Texto', inp(c, 'text'), 'Puedes usar {nick} y {puesto}'),
      sw(c, 'voz', 'Saludar con la voz'), fld('Qué dice', inp(c, 'dice')), son, fld('Además lanzar', sel(c, 'rule', ruleOpts)));
    return card;
  };

  // ============ pausa, clips y avisos ============
  TOOL_FN.momentos = () => {
    const p = FX.pausa, c = FX.clip, a = FX.animo, cp = el('div', { class: 'card' }), cc = el('div', { class: 'card' }), ca = el('div', { class: 'card' });
    autoSave(cp, 'pausa', p); autoSave(cc, 'clip', c); autoSave(ca, 'animo', a);
    cp.append(head('Pausa general', guardado()), nota('Detiene de golpe acciones, sonidos y voz. Los regalos se siguen contando.'),
      row(fld('Tecla', hotkeyInput(p, 'key'), 'Funciona aunque estés dentro del juego'), fld('Al volver', sel(p, 'alSeguir', [['sigue', 'Hacer lo que quedó esperando'], ['olvida', 'Olvidar lo que quedó esperando']]))));
    const obs = !!S.settings.obs?.enabled;
    cc.append(head('Guardar el momento', guardado(), sw(c, 'enabled', 'Activado')), nota('Con un regalo grande, OBS guarda los últimos segundos como video, listo para subir.'),
      obs ? null : el('div', { class: 'pu-aviso' }, el('span', {}, 'Falta conectar OBS.'), boton('Ir a Ajustes', 'tiny soft', () => go('settings'))),
      row(fld('Desde (monedas)', inp(c, 'minCoins', { type: 'number', min: 1 })), fld('Esperar (s)', inp(c, 'espera', { type: 'number', min: 0, max: 20 }), 'Para que salga tu reacción'), fld('Descanso (s)', inp(c, 'cooldown', { type: 'number', min: 5 }))),
      row(fld('Tecla para guardar cuando quieras', hotkeyInput(c, 'key')), sw(c, 'aviso', 'Avisar en el overlay')),
      nota('Cuánto dura cada clip se elige en OBS: Ajustes → Salida → Búfer de repetición. Tiene que estar activado.'));
    ca.append(head('Cuando se va la gente', guardado(), sw(a, 'enabled', 'Avisarme')), nota('Si bajan de golpe los espectadores, te avisa en «En directo» con una idea que se lanza con un botón.'),
      row(fld('Si baja un (%)', inp(a, 'baja', { type: 'number', min: 10, max: 90 })), fld('Solo si había al menos', inp(a, 'minimo', { type: 'number', min: 2 })), fld('Sin repetir durante (min)', inp(a, 'espera', { type: 'number', min: 3 }))));
    return el('div', { class: 'grid-2' }, cp, cc, ca);
  };

  // ============ ajustes dentro del editor de cada overlay ============
  const reinicia = (que, txt) => boton(txt, 'soft', async () => { if (await confirmBox(txt, 'Se empieza de cero.', 'Empezar de cero')) { await api('POST', '/api/escena/' + que, { op: 'reinicia' }); toast('Listo', 'ok'); } });
  const abierto = nota('Solo cuenta mientras este overlay está abierto en OBS o LIVE Studio.');
  Object.assign(OV_PANEL, {
    'jefe.html': solo('jefe', c => [abierto.cloneNode(true), row(fld('Nombre', inp(c, 'nombre')), fld('Vida del primero', inp(c, 'vida', { type: 'number', min: 10 })), fld('Cada uno, más fuerte (%)', inp(c, 'sube', { type: 'number', min: 0, max: 300 }))),
      row(fld('Likes por punto de daño', inp(c, 'likes', { type: 'number', min: 1 })), fld('Puntos a los 3 mejores', inp(c, 'puntos', { type: 'number', min: 0 })), fld('Al caer, lanzar', sel(c, 'rule', ruleOpts))), nota('Cada moneda quita un punto de vida.'), row(reinicia('jefe', 'Volver al primer jefe'), guardado())]),
    'mascota.html': solo('mascota', c => [row(fld('Nombre', inp(c, 'nombre')), fld('Qué es', sel(c, 'especie', [['dragon', 'Dragón'], ['gato', 'Gato'], ['robot', 'Robot'], ['fantasma', 'Fantasma']]))), nota('Crece con regalos, likes, seguidores y compartidos, y lo que crece se guarda para el próximo live.'), row(reinicia('mascota', 'Volver al huevo'), guardado())]),
    'carrera.html': solo('carrera', c => [abierto.cloneNode(true), row(fld('Pasos hasta la meta', inp(c, 'meta', { type: 'number', min: 10 })), fld('Pasos por moneda', inp(c, 'monedas', { type: 'number', min: 0 })), fld('Puntos para quien gana', inp(c, 'premio', { type: 'number', min: 0 }))), nota('Cada like es un paso.'), fld('Al ganar, lanzar', sel(c, 'rule', ruleOpts)), row(reinicia('carrera', 'Empezar otra carrera'), guardado())]),
    'mapa.html': solo('mapa', c => [abierto.cloneNode(true), row(fld('Monedas para verlo entero', inp(c, 'monedas', { type: 'number', min: 10 })), fld('Al completarlo, lanzar', sel(c, 'rule', ruleOpts))), row(reinicia('mapa', 'Empezar otro mapa'), guardado())]),
    'creditos.html': () => el('div', {}, nota('Ponlos en una escena aparte, o déjalos encima de la tuya: salen al pulsar el botón.'), boton('Lanzar los créditos', 'primary', () => api('POST', '/api/escena/creditos', { op: 'lanza' }))),
  });

  // ============ en directo: pausa, clip y avisos ============
  let P = { on: false, espera: 0 };
  function pintaPausa() {
    const b = $('#btnPausa'); if (b) { b.replaceChildren(ico(P.on ? 'jugar' : 'pausa'), P.on ? 'Seguir' : 'Pausar todo'); b.className = 'btn ' + (P.on ? 'primary' : 'soft'); }
    const a = $('#avisoPausa'); if (!a) return;
    a.hidden = !P.on; a.replaceChildren(...(P.on ? [ico('pausa'), el('b', {}, 'Todo en pausa'), el('span', {}, P.espera ? `${fmt(P.espera)} ${P.espera === 1 ? 'acción espera' : 'acciones esperan'}` : 'Sin acciones, sonidos ni voz'), boton('Seguir', 'tiny primary', () => pausa(false))] : []));
  }
  async function pausa(on) { P = await api('POST', '/api/pausa', on == null ? {} : { on }); pintaPausa(); }
  const clip = async () => { const r = await api('POST', '/api/clip'); toast(r.si ? 'Guardando el momento…' : 'Acabas de guardar uno. Espera unos segundos', r.si ? 'ok' : ''); };
  const bP = el('button', { class: 'btn soft', id: 'btnPausa', title: 'Detiene acciones, sonidos y voz', onclick: safe(() => pausa()) }), bC = el('button', { class: 'btn soft', id: 'btnClip', title: 'Guarda en OBS los últimos segundos', onclick: safe(clip) }, ico('video'), 'Guardar momento');
  $('#view-directo .page-head > .row, #view-directo .page-head > div:last-child')?.prepend(bP, bC);
  document.querySelector('main')?.prepend(el('div', { id: 'avisoPausa', class: 'aviso-pausa', hidden: true }));
  $('#dlHead')?.after(el('div', { id: 'dlAnimo', class: 'card dl-animo', hidden: true }), el('div', { id: 'dlRetos', class: 'card', hidden: true }, head('Retos'), el('div', { class: 'pu-retos' })));
  pintaPausa();
  function animo(m) {
    const h = $('#dlAnimo'); if (!h) return;
    const fuera = () => { h.hidden = true; };
    h.hidden = false; clearTimeout(animo.t); animo.t = setTimeout(fuera, 8 * 60000);
    h.replaceChildren(ico('bajar'), el('div', {}, el('b', {}, `Bajaron los espectadores: de ${fmt(m.antes)} a ${fmt(m.ahora)}`), el('p', { class: 'muted' }, m.idea.text)), boton(m.idea.btn, 'primary', async () => { await api('POST', '/api/animo/' + m.idea.id); toast('Lanzado', 'ok'); fuera(); }), el('button', { class: 'btn ghost', onclick: fuera }, 'Ahora no'));
  }
  LTX.onState.push(async () => {
    const r = await api('GET', '/api/movil').catch(() => null); if (!r) return;
    P = { on: r.pausa, espera: r.espera }; RETOS = r.retos || []; JUEGO = r.juego; pintaPausa(); pintaRetos(); $('#btnClip').hidden = !r.clip;
  });
  LTX.onMsg.push(m => {
    if (m.kind === 'pausa') { P = m; pintaPausa(); }
    else if (m.kind === 'animo') { animo(m); if (!$('#view-directo').classList.contains('active')) toast(`Bajaron los espectadores: de ${fmt(m.antes)} a ${fmt(m.ahora)}. Mira la idea en «En directo»`); }
    else if (m.kind === 'retos') { RETOS = m.retos || []; pintaRetos(); }
    else if (m.kind === 'stats' && RETOS.length) { let c = false; for (const r of RETOS) { const v = m.stats[r.metric === 'viewers' ? 'peakViewers' : r.metric] || 0; if (v !== r.valor) { r.valor = v; c = true; } } if (c) pintaRetos(); }
    else if (m.kind === 'juego') { JUEGO = m.juego; pintaJuego(); }
    else if (m.kind === 'clanes') { CLANES = m; if (!document.activeElement?.closest('#puClanes')) pintaClanes(); }
    else if (m.kind === 'clip') toast('Momento guardado: ' + (m.clip.archivo || m.clip.motivo), 'ok');
  });

  // ============ ficha de un espectador ============
  const dia = t => t ? new Date(t).toLocaleDateString('es', { day: 'numeric', month: 'long', year: 'numeric' }) : '—';
  window.LT_ficha = safe(async id => {
    if (!FX) await loadFX();
    const f = await api('GET', `/api/users/${encodeURIComponent(id)}/ficha`); if (!f?.u) throw new Error('Todavía no hay datos de esa persona');
    const u = f.u, pr = { como: f.pronuncia || '' };
    const dato = (t, v) => el('div', { class: 'fi-dato' }, el('b', {}, v), el('span', {}, t));
    const d = el('dialog', { class: 'modal small ficha', onclick: e => { if (e.target === d) d.close(); }, onclose: () => d.remove() },
      el('div', { class: 'modal-head' }, el('div', { class: 'fi-quien' }, /^https?:/.test(u.avatar || '') ? el('img', { src: u.avatar, alt: '', referrerpolicy: 'no-referrer', onerror: e => e.target.remove() }) : null,
        el('div', {}, el('h2', {}, u.nick || id), el('span', { class: 'muted' }, ['@' + id, f.puesto ? `puesto ${fmt(f.puesto)} de siempre` : '', f.clan ? 'clan ' + (f.clan.name || f.clan) : ''].filter(Boolean).join(' · ')))), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body' },
        el('div', { class: 'fi-datos' }, dato('monedas en total', fmt(u.coins)), dato('en este live', fmt(f.live)), dato('esta semana', fmt(f.semana)), dato('este mes', fmt(f.mes)), dato(f.moneda, fmt(u.points)), dato('nivel', fmt(u.level || 1)), dato('likes', fmt(u.likes)), dato('regalos', fmt(u.reg)), dato('mensajes', fmt(u.msgs)), dato('en tus lives', LT_rato(u.tv?.t)), dato('lives visitados', fmt(u.asis?.n)), dato('lives seguidos', fmt(u.asis?.r)), dato('juegos ganados', fmt(u.gana))),
        el('p', { class: 'muted small' }, `Llegó el ${dia(u.firstSeen)} · visto por última vez el ${dia(u.lastSeen)}`),
        u.mejor?.c ? el('p', {}, 'Su mejor regalo: ', el('b', {}, `${u.mejor.x > 1 ? u.mejor.x + ' × ' : ''}${giftByName(u.mejor.n)?.name || u.mejor.n}`), ` (${fmt(u.mejor.c)} monedas)`) : null,
        el('h3', {}, 'Logros'), el('div', { class: 'fi-logros' }, ...f.logros.map(l => el('div', { class: l.t ? 'si' : '', title: l.t ? 'Conseguido el ' + dia(l.t) : `${fmt(Math.min(l.valor, l.n))} de ${fmt(l.n)}` }, dibujo(l.icon), el('span', {}, l.name), l.t ? null : el('i', { style: `--p:${Math.min(100, l.valor / l.n * 100)}%` })))),
        el('h3', { class: 'mt' }, 'Cómo se dice su nombre'), el('div', { class: 'row' }, inp(pr, 'como', { ph: 'Como lo leerías en voz alta', cls: 'grow' }), boton('Escuchar', 'soft', () => api('POST', '/api/voices/preview', { text: pr.como || u.nick || id, voice: FX.tts.voice, rate: FX.tts.rate, pitch: FX.tts.pitch, volume: FX.tts.volume })),
          boton('Guardar', 'primary', async () => { FX.tts.pronuncia = await api('PUT', `/api/users/${encodeURIComponent(id)}/pronuncia`, { como: pr.como }); toast('Guardado', 'ok'); })),
        f.tx.length ? mas('fi-tx', 'Movimientos', `los últimos ${f.tx.length}`, el('div', { class: 'feed mono corto' }, ...f.tx.map(t => el('div', {}, el('span', { class: 'time' }, new Date(t.t).toLocaleString('es')), el('span', { class: t.amount >= 0 ? 'plus' : 'minus' }, (t.amount >= 0 ? ' +' : ' ') + fmt(t.amount)), el('span', { class: 'muted' }, ' ' + (t.reason || '')))))) : null));
    document.body.append(d); d.showModal();
  });
  /** Quién apoyó más: semana, mes y siempre. */
  let topDe = 'semana';
  window.LT_tops = async host => {
    const t = await api('GET', '/api/tops').catch(() => null); if (!t) return;
    const draw = () => host.replaceChildren(head('Quién apoya más'), el('div', { class: 'seg' }, [['semana', 'Esta semana'], ['mes', 'Este mes'], ['siempre', 'Desde siempre']].map(([k, n]) => el('button', { class: k === topDe ? 'on' : '', onclick: () => { topDe = k; draw(); } }, n))),
      el('div', { class: 'toplist mt' }, ...(t[topDe].length ? t[topDe].slice(0, 10).map((u, i) => el('div', { class: 'tocable', role: 'button', tabindex: 0, onclick: () => LT_ficha(u.id), onkeydown: e => { if (e.key === 'Enter') LT_ficha(u.id); } }, nivelN(i + 1), el('span', { class: 'name' }, u.nick), el('span', { class: 'v' }, fmt(u.coins)))) : [el('div', { class: 'empty' }, 'Nadie todavía.')])), urlBox('top.html?mode=' + topDe));
    draw();
  };
  /** Lista de nombres que la voz lee mal. */
  window.LT_pronuncia = (t, put) => {
    const l = t.pronuncia ||= [], box = el('div');
    const draw = () => box.replaceChildren(...l.map((p, i) => el('div', { class: 'row' }, inp(p, 'de', { ph: 'Nombre o palabra' }), el('span', { class: 'muted' }, 'se dice'), inp(p, 'como', { ph: 'Cómo suena' }), quitar(() => { l.splice(i, 1); draw(); put(); }))),
      el('button', { type: 'button', class: 'btn tiny soft', onclick: () => { l.push({ de: '', como: '' }); draw(); } }, '＋ Añadir'));
    draw(); return box;
  };
})();
