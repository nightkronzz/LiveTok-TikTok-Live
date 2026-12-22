// LiveTok · Roblox: juego elegido, código de conexión, estado y acción «Roblox» en el editor de reglas.
const LTRoblox = (() => {
  // Los juegos coinciden con Juegos.luau y con GAMES de roblox.rs.
  const GAMES = { torre: ['🗼', 'Torre', 'escalón', 'Llega arriba sin caerte'], rey: ['👑', 'Rey de la Montaña', 'segundo', 'Aguanta en la cima'], isla: ['🌋', 'Isla de Desastres', 'segundo', 'Sobrevive a los desastres'],
    autopista: ['🚗', 'Autopista', 'metro', 'Corre 400 m entre el tráfico'], rieles: ['🚂', 'Rieles', 'metro', 'Esquiva trenes y barreras'], cielo: ['☁', 'Carrera al Cielo', 'metro', 'Sube entre nubes y molinos'],
    parkour: ['🏙', 'Parkour', 'plataforma', 'Salta de azotea en azotea'], bola: ['🔮', 'Bola Loca', 'metro', 'Rueda sin caerte'], domino: ['🎴', 'Dominó', 'ficha', 'Pon 250 fichas en pie'] };
  // [acción, icono, nombre, qué significa la cantidad (null = no usa), cantidad al probar]
  const GROUPS = [
    ['Avance', [['subir', '🚀', 'Avanzar', 'Escalones, metros, fichas o segundos', 5], ['bajar', '🥊', 'Retroceder', 'Escalones, metros, fichas o segundos', 5], ['inicio', '⏮', 'Volver a cero', null], ['final', '🏁', 'Ir a la meta', null]]],
    ['Poderes de anime', [['esfera', '🔵', 'Esfera Estelar', null], ['rayoenergia', '🔆', 'Rayo Destructor', null], ['puno', '👊', 'Puño Colosal', null], ['corte', '🗡', 'Mil Cortes', null], ['clones', '👥', 'Clones de humo', 'Clones', 5], ['agujero', '🕳', 'Agujero Negro', 'Segundos', 5], ['ilusion', '🌀', 'Ilusión Carmesí', 'Segundos', 8], ['aura', '🔥', 'Aura Dorada (ayuda)', 'Segundos', 12], ['dragon', '🐉', 'Dragón Esmeralda (avanza)', 'Escalones, metros, fichas o segundos', 20], ['fenix', '🦅', 'Fénix (te salva una caída)', null]]],
    ['Desastres naturales', [['tornado', '🌪', 'Tornado', 'Segundos', 10], ['tsunami', '🌊', 'Tsunami', null], ['volcan', '🌋', 'Erupción', 'Segundos', 8], ['tormenta', '⛈', 'Tormenta eléctrica', 'Rayos', 6], ['meteoritos', '☄', 'Meteoritos', 'Meteoritos', 8], ['ventisca', '❄', 'Ventisca', 'Segundos', 8], ['temblor', '🏚', 'Terremoto', 'Segundos', 5]]],
    ['Trampas', [['rival', '👾', 'Rivales con el nombre del espectador', 'Rivales', 2], ['empujon', '💥', 'Empujón', null], ['tnt', '🧨', 'TNT', null], ['lluvia', '🛢', 'Lluvia de objetos', 'Objetos', 15], ['congelar', '🧊', 'Congelar', 'Segundos', 3], ['lento', '🐌', 'Cámara lenta', 'Segundos', 6], ['invertir', '🔀', 'Controles al revés', 'Segundos', 6], ['niebla', '🌫', 'Niebla', 'Segundos', 10], ['mini', '🐜', 'Hacerte mini', 'Segundos', 8], ['baile', '🕺', 'Ponerte a bailar', 'Segundos', 5]]],
    ['Ayudas y fiesta', [['escudo', '🛡', 'Escudo (bloquea ataques)', 'Ataques que bloquea', 1], ['turbo', '⚡', 'Turbo', 'Segundos', 8], ['supersalto', '🦘', 'Súper salto', 'Segundos', 8], ['gravedad', '🌙', 'Gravedad lunar', 'Segundos', 8], ['gigante', '🦍', 'Hacerte gigante', 'Segundos', 8], ['confeti', '🎉', 'Confeti', null], ['fuegos', '🎆', 'Fuegos artificiales', 'Cohetes', 8]]],
  ];
  const ACTIONS = GROUPS.flatMap(g => g[1]);
  const STYLES = { subir: [['cohete', 'Cohete'], ['globo', 'Globos'], ['resorte', 'Resorte'], ['cometa', 'Cometa'], ['fenix', 'Fénix'], ['dragon', 'Dragón']], bajar: [['guante', 'Guante'], ['ola', 'Ola'], ['rayo', 'Rayo'], ['ovni', 'Ovni'], ['puno', 'Puño gigante']] };
  const get = id => ACTIONS.find(a => a[0] === id) || ACTIONS[0];
  const describe = a => { const x = get(a.accion || 'subir'); return x[2] + (x[3] ? ` (${a.cantidad || 1})` : ''); };

  FIELDS.roblox = [
    ['accion', 'Qué pasa en el juego', 'select', () => ACTIONS.map(a => [a[0], a[1] + ' ' + a[2]])],
    ['cantidad', 'Cantidad (escalones, metros, fichas, segundos u objetos)', 'number'],
    ['estilo', 'Animación al avanzar o retroceder', 'select', () => [['', 'Al azar'], ...STYLES.subir.map(([v, t]) => [v, 'Avanzar: ' + t]), ...STYLES.bajar.map(([v, t]) => [v, 'Retroceder: ' + t])]],
  ];
  DEFAULTS.roblox = { accion: 'subir', cantidad: 5, estilo: '' };

  let st = null, error = '', timer = null;
  const run = (accion, cantidad) => safe(async () => { await api('POST', '/api/test-action', { type: 'roblox', accion, cantidad }); toast('Enviado al juego', 'ok'); });
  const pick = id => safe(async () => { if (st?.game === id) return; st = await api('POST', '/api/roblox/game', { juego: id }); error = ''; paint(); toast(`Juego elegido: ${GAMES[id][1]}`, 'ok'); });

  function paint() {
    const game = GAMES[st?.game] ? st.game : 'torre', G = GAMES[game], seen = st?.online && st.seen ? st.seen : null, map = seen && GAMES[seen.mapa];
    const dot = $('#navRbxDot'); if (dot) dot.className = 'dot-mini' + (st?.online ? ' on' : '');
    const badge = st?.other ? ['', '⚠ Otro juego abierto'] : map ? ['running', '✔ Jugando'] : ['', st?.loggedIn ? 'Esperando al juego…' : 'Sin conectar'];
    const head = el('div', { class: 'card-head' }, el('h2', {}, 'Conexión'), el('span', { class: 'state-badge ' + badge[0] }, badge[1]));
    $('#rbxPick').replaceChildren(...Object.entries(GAMES).map(([id, [ic, name, , sub]]) => el('button', { class: 'rbx-game' + (st && id === game ? ' on' : ''), 'aria-pressed': String(!!st && id === game), disabled: !st, onclick: pick(id) }, el('span', { class: 'ic' }, ic), el('b', {}, name), el('small', {}, sub))));
    if (error) $('#rbxConn').replaceChildren(head, el('p', { class: 'muted' }, '⚠ ' + error), el('button', { class: 'btn soft', onclick: load }, 'Reintentar'));
    else if (!st) $('#rbxConn').replaceChildren(head, el('p', { class: 'muted' }, 'Cargando…'));
    else if (!st.loggedIn) $('#rbxConn').replaceChildren(head,
      el('p', {}, 'Para tener tu código de juego necesitas iniciar sesión. Así solo tú puedes mandar eventos a tu partida.'),
      el('button', { class: 'btn primary', onclick: () => go('account') }, 'Ir a iniciar sesión'));
    else $('#rbxConn').replaceChildren(...[head,
      st.other ? el('p', { class: 'rbx-warn' }, `En Roblox estás en ${map[1]}, pero aquí está elegido ${G[1]}. Los eventos no llegan hasta que coincidan. `, el('button', { class: 'btn soft', onclick: pick(seen.mapa) }, `Elegir ${map[1]}`)) : null,
      el('p', { class: 'muted' }, 'Tu código para ', el('b', {}, `${G[0]} ${G[1]}`)),
      el('div', { class: 'row rbx-code' }, el('code', {}, st.code), el('button', { class: 'btn primary', onclick: () => navigator.clipboard.writeText(st.code).then(() => toast('Código copiado', 'ok')) }, 'Copiar')),
      map && !st.other ? el('p', {}, `${seen.jugador || 'Jugador'} · ${map[1]}` + (seen.total ? ` · ${map[2]} ${seen.paso || 0} de ${seen.total}` : '')) : null,
      el('p', { class: 'muted small' }, 'Si alguien ve el código en tu directo no puede mandarte nada: solo sirve para recibir. Aun así puedes cambiarlo.'),
      el('button', { class: 'btn ghost', onclick: safe(async () => { if (await confirmBox('¿Cambiar el código?', 'El juego que esté abierto se desconecta y tendrás que pegar el código nuevo.', 'Cambiar')) { st = await api('POST', '/api/roblox/code'); paint(); } }) }, 'Cambiar código')].filter(Boolean));
    $('#rbxGame').replaceChildren(el('h2', {}, 'Cómo se juega'),
      el('ol', { class: 'steps' },
        el('li', {}, 'Elige arriba el juego: su código solo sirve en ese juego.'),
        el('li', {}, 'Abre ', el('b', {}, 'LiveTok Mundo'), ' en Roblox y acércate al portal de ', el('b', {}, G[1]), '.'),
        el('li', {}, 'Al llegar, pega el código y dale a ', el('b', {}, 'Conectar'), '. La próxima vez se conecta solo.'),
        el('li', {}, 'Añade el preset ', el('b', {}, `Roblox: ${G[1]}`), ' o crea tus reglas con la acción «Roblox».')),
      el('button', { class: 'btn soft', onclick: () => { gameFilter = 'Roblox'; renderPresets(); go('presets'); } }, 'Ver presets de Roblox'));
    $('#rbxTest').replaceChildren(el('div', { class: 'card-head' }, el('h2', {}, 'Probar en el juego'), el('span', { class: 'tag' }, 'sin estar en vivo')),
      ...GROUPS.flatMap(([t, list]) => [el('h3', { class: 'rbx-group' }, t), el('div', { class: 'row wrap' }, list.map(([id, ic, name, unit, n]) => el('button', { class: 'btn soft', disabled: !st?.loggedIn, onclick: run(id, n || 1) }, `${ic} ${name}${unit ? ' ×' + n : ''}`)))]));
  }
  async function load() { try { st = await api('GET', '/api/roblox'); error = ''; } catch (e) { error = e.message; } paint(); }
  // Solo se pregunta mientras la pestaña está abierta.
  LTX.onView.roblox = () => {
    load(); clearInterval(timer);
    timer = setInterval(() => { if (!$('#view-roblox').classList.contains('active')) { clearInterval(timer); return; } if (!document.hidden) load(); }, 6000);
  };
  paint();
  return { describe, ACTIONS, name: id => GAMES[id]?.[1], GAMES, GROUPS };
})();
