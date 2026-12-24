// LiveTok · Minecraft en otro servidor: alquilado, de un amigo o tu propio mundo de un jugador.
const LTFuera = (() => {
  const SITIOS = [['En este PC', 'LiveTok crea el servidor y lo maneja por ti.', 'pc'], ['En otro servidor o en mi mundo', 'FalixNodes, HolyHosting, el de un amigo o tu mundo de un jugador.', 'fuera']];
  const HOSTS = [['FalixNodes', 'Tiene plan gratis. Cambia el servidor a Fabric y sube el mod desde su gestor de archivos, si tu plan lo permite. El gratis da poca memoria: empieza por modos pequeños.'],
    ['HolyHosting (holy.gg)', 'Es de pago. Sube el mod con su panel o por FTP.'],
    ['Cualquier otro', 'Vale si te deja elegir Fabric y subir un archivo a la carpeta mods. Aternos no lo permite.']];
  let codigo = null, prueba = null, espera = false;
  const st = () => S.mc || {}, en = () => st().enlace || {}, rc = () => S.settings.fuera?.rcon || {};
  const fuera = () => S.settings?.mcDonde === 'fuera', via = () => S.settings?.fuera?.via === 'rcon' ? 'rcon' : 'juego';
  const copia = t => navigator.clipboard.writeText(t).then(() => toast('Copiado', 'ok'));
  const pon = async d => { S.settings = await api('PUT', '/api/settings', d); renderMcMode(); };
  /** Muestra solo lo que toca según dónde se juega. */
  function reparte() { const d = fuera() ? 'fuera' : 'pc'; $$('#view-minecraft [data-donde]').forEach(x => x.classList.toggle('no-donde', x.dataset.donde !== d)); }
  const cambia = d => safe(async () => { if ((fuera() ? 'fuera' : 'pc') === d) return; await pon({ mcMode: 'java', mcDonde: d }); prueba = null; LTModos.seccion('srv'); LTModos.carga(); });

  function pintaDonde() {
    const d = fuera() ? 'fuera' : 'pc';
    $('#mcDonde').replaceChildren(el('h2', { id: 'mcDondeT' }, '¿Dónde juegas?'), el('div', { class: 'mundo-mapas donde', role: 'radiogroup', 'aria-labelledby': 'mcDondeT' }, SITIOS.map(([n, t, k]) => el('button', { type: 'button', role: 'radio', 'aria-checked': String(k === d), class: k === d ? 'on' : '', onclick: cambia(k) }, el('b', {}, n), el('small', {}, t)))));
  }

  // ---------- por tu Minecraft ----------
  function pasos() {
    const e = en(), s = st(), dentro = e.conectado && !['fuera', 'espera', 'cerrado'].includes(e.falta), lleva = dentro && e.falta !== 'sinmod', yo = e.jugador || 'TuNombre';
    const paso = (ok, t, ...x) => el('li', { class: ok ? 'ok' : '' }, el('b', {}, t), el('div', {}, ...x));
    return el('ol', { class: 'fuera-pasos' },
      paso(lleva, `Crea un servidor Fabric de Minecraft ${s.modMc || ''}`, 'En el panel de tu servidor, elige el cargador Fabric y esa versión.'),
      paso(lleva && e.falta !== 'viejo', 'Sube el mod a su carpeta mods', 'Después reinicia el servidor. ', el('button', { class: 'btn tiny soft', onclick: safe(async () => { const r = await api('POST', '/api/mc/jar'); toast(`Sube «${r.archivo}» a la carpeta mods de tu servidor`, 'ok'); }) }, 'Mostrar el archivo')),
      paso(e.conectado, 'Instala el mod en tu Minecraft', 'En «El mod en tu Minecraft». Al abrir el juego se une solo a LiveTok.'),
      paso(dentro, 'Entra con tu Minecraft', 'Los regalos van al sitio en el que estés jugando.'),
      paso(e.conectado && e.falta === '', 'Hazte operador', 'En la consola del servidor escribe ', el('code', {}, 'op ' + yo), ' ', el('button', { class: 'btn tiny soft', onclick: () => copia('op ' + yo) }, 'Copiar')));
  }
  function otroPc() {
    const lan = S.lan?.enabled;
    return el('details', { class: 'mundo-copias', 'data-k': 'pc' }, el('summary', {}, 'Mi Minecraft está en otro PC'),
      en().lejos ? el('p', { class: 'muted' }, 'Unido con el Minecraft de otro PC.') : null,
      codigo ? el('div', { class: 'fuera-codigo' }, el('code', {}, codigo), el('button', { class: 'btn tiny soft', onclick: () => copia(codigo) }, 'Copiar')) : null,
      el('p', { class: 'muted' }, codigo ? 'Escríbelo en el chat de ese Minecraft. Vale una vez, durante 10 minutos. Después se conecta solo.' : lan ? 'Crea un código y escríbelo en el chat de ese Minecraft, que tiene que llevar el mod.' : 'Los dos PC tienen que estar en la misma red, y LiveTok con la red local activada.'),
      el('button', { class: 'btn soft', disabled: espera, onclick: safe(async () => {
        espera = true; pintaCaja();
        try {
          if (!lan) { await api('PUT', '/api/settings', { lan: { enabled: true } }); toast('Si Windows pregunta, permite el acceso en redes privadas'); let r = null; for (let i = 0; i < 12 && !r?.enabled; i++) { await new Promise(q => setTimeout(q, 500)); r = await api('GET', '/api/lan').catch(() => null); } if (r) S.lan = { enabled: r.enabled, token: r.token, ips: r.ips, port: r.port }; }
          codigo = (await api('POST', '/api/mc/vincular')).orden;
        } finally { espera = false; pintaCaja(); }
      }) }, codigo ? 'Crear otro código' : lan ? 'Crear código' : 'Activar la red y crear código'));
  }
  function porJuego() {
    const e = en(), s = st(), listo = e.conectado && e.falta === '';
    const viejo = listo && s.mod && (e.servidor !== s.mod && !e.solo ? `El servidor lleva el mod ${e.servidor || 'antiguo'} y LiveTok trae el ${s.mod}. Súbelo para tener lo nuevo.` : e.mod !== s.mod ? `Tu Minecraft lleva el mod ${e.mod} y LiveTok trae el ${s.mod}. Actualízalo.` : '');
    const guia = [pasos(), el('p', { class: 'muted small' }, 'En tu mundo de un jugador solo hacen falta los pasos 3 y 4. En servidores con amigos, ellos también ven los personajes 3D si instalan el mod.')];
    return [el('div', { class: 'fuera-estado' + (listo ? ' si' : '') }, el('b', {}, listo ? e.solo ? `Listo: los regalos llegan a tu mundo «${e.sitio}»` : e.sitio ? `Listo: los regalos llegan a «${e.sitio}»` : 'Listo: los regalos llegan a tu servidor' : e.falta === 'espera' ? 'Conectando con tu Minecraft…' : (e.motivo || 'Abre tu Minecraft con el mod de LiveTok') + '.'),
        listo ? el('small', {}, `Juegas como ${e.jugador}` + (e.pausa ? ' · en pausa' : '')) : null, viejo ? el('small', { class: 'ojo' }, viejo) : null),
      listo ? el('details', { class: 'mundo-copias', 'data-k': 'pasos' }, el('summary', {}, 'Ver los pasos'), guia) : guia,
      el('details', { class: 'mundo-copias', 'data-k': 'hosts' }, el('summary', {}, '¿Qué servidores sirven?'), el('ul', { class: 'fuera-hosts' }, HOSTS.map(([n, t]) => el('li', {}, el('b', {}, n), ' ', t))), el('p', { class: 'muted small' }, `Antes de crear o pagar uno, comprueba que ofrece Minecraft ${s.modMc || ''} con Fabric.`)),
      otroPc()];
  }

  // ---------- por RCON ----------
  function porRcon() {
    const r = rc(), v = (k, t, p, x = {}) => el('input', { id: 'fuera_' + k, type: t, value: r[k] ?? '', placeholder: p, autocomplete: 'off', ...x });
    return [el('p', { class: 'muted' }, 'Para servidores que te dan un puerto RCON. No necesita el mod en tu Minecraft, pero sí en el servidor. Los datos están en su ', el('code', {}, 'server.properties'), ': ', el('code', {}, 'enable-rcon=true'), ', ', el('code', {}, 'rcon.port'), ' y ', el('code', {}, 'rcon.password'), '.'),
      el('div', { class: 'fuera-rcon' }, el('label', { class: 'field' }, 'Dirección ', v('host', 'text', 'miservidor.ejemplo.com')), el('label', { class: 'field' }, 'Puerto RCON ', v('port', 'number', '25575', { min: 1, max: 65535 })), el('label', { class: 'field' }, 'Contraseña RCON ', v('password', 'password', ''))),
      el('div', { class: 'row wrap' }, el('button', { class: 'btn primary', disabled: espera, onclick: safe(async () => {
        const host = $('#fuera_host').value.trim(); if (!host) { $('#fuera_host').focus(); throw new Error('Escribe la dirección del servidor'); }
        await pon({ mcDonde: 'fuera', fuera: { via: 'rcon', rcon: { host, port: Number($('#fuera_port').value) || 25575, password: $('#fuera_password').value } } });
        espera = true; prueba = null; pintaCaja(); try { await api('POST', '/api/minecraft/test'); prueba = [true, 'Conectado con tu servidor']; } catch (e) { prueba = [false, /Authentication/.test(e.message) ? 'La contraseña RCON no es correcta' : /sin configurar/.test(e.message) ? 'Falta la contraseña RCON' : 'No se pudo conectar. Revisa la dirección, el puerto y que el servidor esté encendido.']; } finally { espera = false; pintaCaja(); }
      }) }, espera ? 'Probando…' : 'Guardar y probar'), prueba ? el('span', { class: 'mod-jug' + (prueba[0] ? ' si' : ''), role: 'status' }, prueba[1]) : null)];
  }

  function pintaCaja() {
    const h = $('#fueraBox'); if (!h) return; const foco = document.activeElement; if (h.contains(foco) && foco.tagName === 'INPUT') return;
    const abiertos = [...h.querySelectorAll('details[open]')].map(d => d.dataset.k), v = via(), e = en(), listo = v === 'juego' && e.conectado && e.falta === '';
    h.replaceChildren(...[el('div', { class: 'card-head' }, el('h2', {}, 'Tu servidor'), v === 'juego' ? el('span', { class: 'state-badge' + (listo ? ' running' : '') }, listo ? 'Conectado' : e.conectado ? 'Falta un paso' : 'Sin conectar') : null),
      st().state && st().state !== 'stopped' && st().installed ? el('div', { class: 'modo-aviso' }, el('span', {}, 'El servidor de este PC sigue encendido.'), el('button', { class: 'btn soft', onclick: safe(() => api('POST', '/api/mc/stop')) }, 'Detener')) : null,
      el('div', { class: 'seg' }, [['juego', 'Por tu Minecraft'], ['rcon', 'Por RCON']].map(([k, n]) => el('button', { type: 'button', class: k === v ? 'on' : '', 'aria-pressed': String(k === v), onclick: safe(async () => { if (k === v) return; await pon({ fuera: { via: k } }); prueba = null; pinta(); }) }, n))),
      v === 'juego' ? porJuego() : porRcon()].flat(Infinity).filter(Boolean));
    h.querySelectorAll('details').forEach(d => { d.open = abiertos.includes(d.dataset.k); });
  }

  // ---------- a quién le caen los regalos ----------
  let gente = [];
  function pintaQuien() {
    const h = $('#quienBox'); if (!h || h.contains(document.activeElement)) return; const p = S.settings.minecraftPlayer || '@p', juego = via() === 'juego', que = p === '@a' ? 'todos' : p === '@r' ? 'azar' : p.startsWith('@') ? juego ? 'yo' : 'uno' : 'uno';
    const nombre = el('input', { list: 'quienLista', maxlength: 16, placeholder: 'Steve', value: p.startsWith('@') ? '' : p, 'aria-label': 'Nombre del jugador', class: que === 'uno' ? '' : 'hidden', onchange: safe(async e => { const n = e.target.value.trim(); if (!/^\w{2,16}$/.test(n)) throw new Error('Escribe el nombre tal como sale en Minecraft'); await pon({ minecraftPlayer: n }); toast('Guardado', 'ok'); }) });
    const s = el('select', { 'aria-label': 'Quién recibe los regalos', onchange: safe(async e => { const v = e.target.value; nombre.classList.toggle('hidden', v !== 'uno'); if (v === 'uno') return nombre.focus(); await pon({ minecraftPlayer: { yo: '@p', todos: '@a', azar: '@r' }[v] }); toast('Guardado', 'ok'); }) },
      [['yo', 'Yo'], ['todos', 'Todos los que estén dentro'], ['azar', 'Uno al azar en cada regalo'], ['uno', 'Un jugador']].filter(([k]) => juego || k !== 'yo').map(([k, n]) => el('option', { value: k, selected: k === que }, n)));
    h.replaceChildren(el('div', { class: 'card-head' }, el('h2', {}, 'Quién recibe los regalos')), el('p', { class: 'muted' }, 'Si juegas con amigos, elige a quién le cae lo que manda tu público. Los modos con arena los juegan quienes los reciben.'), el('div', { class: 'row' }, s, nombre), el('datalist', { id: 'quienLista' }, gente.map(n => el('option', { value: n }))));
  }
  function pinta() { if (!$('#mcDonde')) return; reparte(); pintaDonde(); pintaCaja(); pintaQuien(); }
  LTX.onMsg.push(d => { if (d.kind === 'mcstatus') setTimeout(() => { if (d.status.enlace?.lejos && codigo) codigo = null; if (fuera()) { pintaCaja(); if (typeof LTModos === 'object') LTModos.avisa(); } }, 20); });
  LTX.onState.push(pinta);
  return { pinta, fuera, via, usa: cambia('fuera'), gente: l => { const n = (l || []).map(j => j.n); if (n.join() !== gente.join()) { gente = n; pintaQuien(); } } };
})();
