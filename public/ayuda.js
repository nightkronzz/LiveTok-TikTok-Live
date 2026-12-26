// LiveTok 1.9 · Ayuda: bienvenida, tutorial, videos, guías, preguntas y textos legales.
'use strict';
(() => {
  const FECHA = '24 de diciembre de 2026', VERSION = 1; // sube VERSION si cambian las condiciones
  const goBtn = (v, t = 'Ir ahí') => el('span', { class: 'ir' }, el('button', { class: 'btn soft', onclick: () => go(v) }, t));
  const nombreVista = v => { const g = LTX.group(v); if (!g) return 'Ir ahí'; const t = g[3]?.find(x => x[0] === v); return 'Abrir ' + (t ? t[1] : g[2]); };

  // ================= INICIO: primeros pasos =================
  const marca = k => { try { localStorage.setItem('lt_paso_' + k, '1'); } catch {} paintSteps(); }, hecho = k => { try { return localStorage.getItem('lt_paso_' + k) === '1'; } catch { return false; } };
  function paintSteps() {
    const box = $('#empezar'); if (!box) return;
    const P = [
      [!!S.settings?.username || !!S.settings?.kick?.channel || !!S.settings?.twitch?.channel, 'Conecta tu live', 'Escribe tu usuario arriba y pulsa Conectar.', 'Escribir usuario', () => $('#username').focus()],
      [hecho('preset') || (S.profiles || []).length > 1, 'Elige a qué juegas', 'Roblox, Minecraft, cualquier juego o solo charlar.', 'Ver juegos', () => go('presets')],
      [hecho('overlay'), 'Pon las alertas en tu live', 'Copia la URL y pégala en OBS o TikTok LIVE Studio.', 'Ver overlays', () => go('overlays')],
    ];
    const n = P.filter(p => p[0]).length;
    box.replaceChildren(el('div', { class: 'card-head' }, el('h2', {}, n === 3 ? 'Todo listo' : 'Primeros pasos'), el('span', { class: 'tag' }, `${n} de 3`)),
      ...P.map(([ok, t, d, b, f], i) => el('div', { class: 'paso' + (ok ? ' ok' : '') }, el('i', {}, ok ? '✓' : i + 1), el('div', {}, el('b', {}, t), el('small', {}, d)), el('button', { class: 'btn ' + (ok ? 'ghost' : 'soft'), onclick: f }, b))),
      el('div', { class: 'row', style: 'margin-top:14px' }, el('button', { class: 'btn ghost', onclick: tutorial }, 'Hacer el tutorial'), el('button', { class: 'btn ghost', onclick: () => go('faq') }, 'Tengo una duda')));
  }
  document.addEventListener('click', e => {
    const b = e.target.closest('button'); if (!b) return;
    if (/copiar/i.test(b.textContent) && b.closest('#view-overlays, .url-row, .oved')) marca('overlay');
    if (b.closest('.preset .btns')) marca('preset');
  });
  LTX.onState.push(paintSteps); LTX.onView.home = paintSteps;

  // ================= BIENVENIDA =================
  const pregunta = (o, k, t, d) => { const seg = el('div', { class: 'seg' }); const draw = () => seg.replaceChildren(...[[true, 'Sí'], [false, 'No, gracias']].map(([v, n]) => el('button', { class: o[k] === v ? 'on' : '', 'aria-pressed': String(o[k] === v), onclick: () => { o[k] = v; draw(); } }, n))); draw(); return el('div', { class: 'elige' }, el('b', {}, t), el('p', {}, d), seg); };
  const Q_USO = ['¿Quieres compartir cómo usas LiveTok?', 'El creador de la app vería el nombre de tu canal, tu versión, el preset que usas y a qué juegas, para saber qué mejorar. Nunca tus ganancias, tu chat ni tus espectadores.'];
  const Q_LIVES = ['¿Quieres aparecer en LIVES cuando transmitas?', 'Otras personas verían el nombre de tu canal, tus enlaces, cuántos te ven y a qué juegas. Solo mientras estás en directo y con la sesión iniciada.'];
  function bienvenida() {
    const o = { uso: S.settings.privacidad?.uso ?? null, lives: S.settings.privacidad?.lives ?? null };
    const d = el('dialog', { class: 'modal bien', oncancel: e => e.preventDefault(), onclose: () => d.remove() });
    const leer = () => { d.close(); go('legal'); toast('Cuando termines, vuelve a Inicio para continuar'); pendiente = true; };
    const seguir = tuto => safe(async () => { S.settings.privacidad = await api('POST', '/api/privacidad', { condiciones: VERSION, uso: o.uso === true, lives: o.lives === true }); pendiente = false; d.close(); go('home'); if (tuto) tutorial(); })();
    d.append(el('div', { class: 'modal-body' }, el('img', { class: 'marca', src: '/icon.png', alt: '' }), el('h1', {}, 'Te damos la bienvenida a LiveTok'), el('p', { class: 'muted' }, 'Es gratis y todo funciona igual respondas lo que respondas. Puedes cambiarlo cuando quieras en Ayuda.'),
      pregunta(o, 'uso', ...Q_USO), pregunta(o, 'lives', ...Q_LIVES),
      el('p', { class: 'muted small elige' }, 'Al continuar aceptas las ', el('a', { href: '#legal', onclick: e => { e.preventDefault(); leer(); } }, 'condiciones de uso y la política de privacidad'), '.')),
      el('div', { class: 'modal-foot' }, el('button', { class: 'btn ghost', onclick: () => seguir(false) }, 'Continuar sin tutorial'), el('button', { class: 'btn primary', onclick: () => seguir(true) }, 'Continuar con el tutorial')));
    document.body.append(d); d.showModal(); d.querySelector('.modal-body').scrollTop = 0;
  }
  let pendiente = false, visto = false;
  const local = ['localhost', '127.0.0.1'].includes(location.hostname);
  LTX.onState.push(() => { if (visto || !local) return; visto = true; if ((S.settings.privacidad?.condiciones || 0) < VERSION) setTimeout(bienvenida, 400); });
  const casa = LTX.onView.home; LTX.onView.home = () => { casa(); if (pendiente) { pendiente = false; setTimeout(bienvenida, 200); } };

  // ================= TUTORIAL =================
  // [vista, qué se ilumina, título, texto]
  const PASOS = [
    ['home', '.hero', 'Conecta tu live', 'Empieza tu directo, escribe tu usuario de TikTok y pulsa Conectar. No se pide contraseña. Más abajo puedes añadir Kick y Twitch.'],
    ['home', '#simGifts', 'Prueba sin estar en vivo', 'Con el simulador mandas regalos de mentira para ver qué pasaría en tu live.'],
    ['presets', '#presetGrid .preset', 'Elige a qué juegas', 'Cada tarjeta es un paquete de reglas listo. Pulsa «Usar» y ya funciona.'],
    ['rules', '#rulesList .rule, #btnNewRule', 'Cambia lo que quieras', 'Una regla dice «cuando pase esto, haz esto otro». Aquí las editas o creas las tuyas.'],
    ['overlays', '#overlayGrid .ov', 'Ponlo en tu live', 'Copia la URL de «Alertas» y añádela en OBS o TikTok LIVE Studio como fuente de navegador. Con «Editar» cambias su diseño y se ve al momento, sin copiarla otra vez.'],
    ['directo', '#dlHead', 'Mira tu live en tiempo real', 'Aquí tienes el chat, las donaciones, los likes, quién entra y cuánto tiempo llevas.'],
    ['lives', '#nav [data-group="lives"]', 'Descubre quién transmite', 'En LIVES ves a otras personas que usan LiveTok y entras a su directo con un clic.'],
    ['ayuda', '#nav [data-group="ayuda"]', '¿Dudas? Todo está en Ayuda', 'Videos cortos, guías, un buscador de preguntas y este mismo tutorial para repetirlo cuando quieras.'],
  ];
  function tutorial() {
    if ($('.tuto')) return;
    const hueco = el('div', { class: 'tuto-hueco' }), tapa = el('div', { class: 'tuto-tapa' }), caja = el('div', { class: 'tuto', role: 'dialog', 'aria-live': 'polite' });
    document.body.append(tapa, hueco, caja); let i = 0, obj = null;
    const fin = () => { removeEventListener('resize', poner); removeEventListener('keydown', teclas, true); $('#main').removeEventListener('scroll', poner); tapa.remove(); hueco.remove(); caja.remove(); };
    const poner = () => {
      if (!obj?.isConnected) return;
      const r = obj.getBoundingClientRect(), m = 6, W = innerWidth, H = innerHeight, top = Math.max(r.top - m, 46), bot = Math.min(r.bottom + m, H - 8), left = Math.max(r.left - m, 4), right = Math.min(r.right + m, W - 6);
      Object.assign(hueco.style, { left: left + 'px', top: top + 'px', width: right - left + 'px', height: Math.max(20, bot - top) + 'px' });
      const cw = 350, ch = caja.offsetHeight; let x, y;
      if (W - right > cw + 30) { x = right + 16; y = top; } else if (H - bot > ch + 20) { x = left; y = bot + 14; } else if (top > ch + 60) { x = left; y = top - ch - 14; } else if (left > cw + 30) { x = left - cw - 16; y = top; } else { x = right - cw - 14; y = bot - ch - 14; }
      Object.assign(caja.style, { left: Math.min(Math.max(12, x), W - cw - 12) + 'px', top: Math.min(Math.max(52, y), H - ch - 12) + 'px' });
    };
    const ver = async n => {
      if (n >= PASOS.length) { fin(); go('home'); toast('¡Listo! Si tienes dudas, entra en Ayuda', 'ok'); return; }
      i = Math.max(0, n); const [v, sel, t, d] = PASOS[i];
      if (!$('#view-' + v).classList.contains('active')) go(v);
      caja.replaceChildren(el('small', {}, `Paso ${i + 1} de ${PASOS.length}`), el('h2', {}, t), el('p', {}, d), el('div', { class: 'row' }, el('button', { class: 'btn ghost', onclick: () => { fin(); go('home'); } }, 'Saltar tutorial'),
        el('div', { class: 'row' }, i ? el('button', { class: 'btn soft', onclick: () => ver(i - 1) }, 'Atrás') : null, el('button', { class: 'btn primary', onclick: () => ver(i + 1) }, i === PASOS.length - 1 ? 'Terminar' : 'Siguiente'))));
      for (let k = 0; k < 20 && !(obj = $(sel)); k++) await new Promise(r => setTimeout(r, 100));
      obj ||= $('#view-' + v); obj.scrollIntoView({ block: 'center' }); poner(); setTimeout(poner, 480); caja.querySelector('.primary').focus();
    };
    const teclas = e => { if (e.key === 'Escape') { e.preventDefault(); fin(); go('home'); } if (e.key === 'ArrowRight') ver(i + 1); if (e.key === 'ArrowLeft' && i) ver(i - 1); };
    addEventListener('resize', poner); addEventListener('keydown', teclas, true); $('#main').addEventListener('scroll', poner); ver(0);
  }
  window.LTAyuda = { tutorial, bienvenida };

  // ================= APRENDER =================
  const GUIAS = [
    ['Poner las alertas en OBS', 'overlays', ['Abre Overlays y pulsa «URL para OBS» en «Alertas».', 'En OBS, en Fuentes, pulsa + y elige Navegador.', 'Pega la URL y pon el ancho y alto que indica la tarjeta (1920 × 1080).', 'Activa «Controlar audio a través de OBS» y pulsa Aceptar.', 'Deja la fuente por encima del juego en la lista.', 'Vuelve a LiveTok y pulsa «Probar»: tiene que verse la alerta.']],
    ['Poner las alertas en TikTok LIVE Studio', 'overlays', ['Copia la URL de «Alertas» en Overlays.', 'En LIVE Studio añade una fuente nueva de tipo enlace o navegador.', 'Pega la URL y ajusta el tamaño a toda la pantalla.', 'Pulsa «Probar» en LiveTok para comprobarlo.']],
    ['Que un regalo haga algo', 'rules', ['Entra en Acciones → Reglas y pulsa «Nueva regla».', 'Elige «Regalo» y busca el que quieras.', 'Añade una acción: alerta, sonido, texto a voz, Minecraft, Roblox, teclas…', 'Guarda y pulsa «Probar».']],
    ['Poner «Chicas contra chicos» en tu live', 'duelo', ['En Juegos → Chicas contra chicos elige horizontal o vertical y pulsa «Abrir el juego».', 'En TikTok LIVE Studio añade una captura de ventana y elige «LiveTok - Chicas contra chicos».', 'En OBS es más fácil con la URL: añádela como Navegador a 60 FPS, sin abrir la ventana.', 'Pulsa «Al borde» en Probar para ver la cuenta atrás. Antes de empezar, dale a «Reiniciar».']],
    ['Jugar en Roblox con tu público', 'roblox', ['Inicia sesión en Ajustes → Mi cuenta (solo la primera vez).', 'En Juegos → Roblox elige el juego y copia su código.', 'Abre «LiveTok Mundo» en Roblox y camina hasta el portal de ese juego.', 'Pega el código y pulsa Conectar.', 'En LiveTok añade el preset de ese juego en Listos para usar.', 'Usa los botones «Probar en el juego» para ver que llega.']],
    ['Jugar en Minecraft Java con tu público', 'minecraft', ['En Juegos → Minecraft → Mi servidor pulsa «Crear servidor».', 'Lee y acepta el EULA de Minecraft y pulsa «Iniciar».', 'En «El mod en tu Minecraft» pulsa «Instalar» en la instalación con la que juegas.', 'Ábrela y entra a Multijugador → Conexión directa → localhost.', 'Vuelve a LiveTok, elige un modo de juego y pulsa «Jugar»: la arena se construye sola.', 'En «Personalizar» pulsa «Usar estos regalos» para que tu público juegue contigo.']],
    ['Jugar en Minecraft Bedrock', 'minecraft', ['En Juegos → Minecraft elige Bedrock.', 'Descarga el complemento y ábrelo: se instala en Minecraft.', 'Crea o edita un mundo, activa los trucos y añade el complemento como paquete de comportamiento.', 'Dentro del mundo escribe el comando /connect que muestra LiveTok.', 'Añade un preset de Minecraft Bedrock.']],
    ['Leer y moderar el chat mientras juegas', 'directo', ['Abre En directo y pulsa «Abrir chat flotante». Se queda encima del juego y no se ve en tu live.', 'Muévelo desde la barra de arriba y cambia el tamaño desde la esquina.', 'Toca un mensaje para silenciar, bloquear o borrar.', 'Para que también valga en TikTok, pulsa «Iniciar sesión en TikTok». Solo se hace una vez: después su chat aparece solo al empezar tu live.', 'Si no lo ves encima de un juego, pon ese juego en «ventana sin bordes».']],
    ['Copiar un preset de otra persona', 'galeria', ['Entra en Juegos → De la comunidad.', 'Pulsa «Ver y copiar» en el que te guste: verás qué hace cada regla.', 'Pulsa «Usar» para tenerlo en un perfil nuevo, o «Añadir a mi perfil» para sumarlo al que tienes.', 'Si te gustó, dale like: así lo encuentran los demás.']],
    ['Compartir mis reglas', 'rules', ['En Acciones → Reglas pulsa «Compartir» y marca cuáles.', 'Ponle nombre, cuenta para qué sirve y pulsa «Crear código».', 'Copia el código y mándaselo a quien quieras.', 'Para que lo vea todo el mundo, inicia sesión, escribe tu nombre y pulsa «Publicar».']],
    ['Manejar el live desde el móvil', 'directo', ['En En directo pulsa «Usar el móvil» y activa el acceso. Si Windows pregunta, permítelo en redes privadas.', 'Conecta el móvil al mismo WiFi que el PC.', 'Apunta con la cámara al código y toca el enlace.', 'Guárdalo en la pantalla de inicio para abrirlo con un toque.']],
    ['Guardar los mejores momentos en video', 'tools', ['En OBS abre Ajustes → Salida → Búfer de repetición y actívalo. Ahí eliges cuántos segundos guarda.', 'En LiveTok conecta OBS en Ajustes.', 'En Comunidad → Dinámicas → Durante el live enciende «Guardar el momento» y elige desde cuántas monedas.', 'Los videos quedan en la carpeta de OBS y salen en En directo → Mis lives.']],
    ['Dejar un overlay simple, sin adornos', 'overlays', ['En Overlays pulsa «Editar» en el que quieras.', 'Pulsa la versión simple: quita marcos, fondo y colores.', 'Cambia la letra, el tamaño y el color a tu gusto; lo ves al momento a la derecha.', 'Guarda. Si ya estaba en OBS, actualiza la fuente.']],
    ['Que tus luces cambien con los regalos', 'settings', ['En Ajustes → Luces pulsa «Buscar luces» y añade las tuyas.', 'Pulsa «Probar» para ver que responden.', 'En Juegos → Listos para usar añade el preset «Luces del live», o pon la acción «Luces» en tus reglas.', 'Elige el color, el efecto y cuántos segundos dura.']],
    ['Mostrar en grande un mensaje del chat', 'directo', ['Añade a OBS o LIVE Studio el overlay «Mensaje destacado».', 'En En directo pasa el ratón por el mensaje y pulsa el bocadillo.', 'Para quitarlo antes de tiempo, pulsa «Quitar» arriba.']],
    ['Leer el chat en voz alta', 'voz', ['En Sonido y chat → Voz del chat enciende «Activada».', 'Elige la voz y pulsa Probar.', 'Marca a quién se lee en cada plataforma: todos, seguidores, club de fans, moderadores…', 'Elige si lee todos los comentarios o solo los que empiecen por un comando. Se guarda solo.']],
    ['Hacer un subathon', 'tools', ['En Comunidad → Dinámicas abre Subathon.', 'Pon el tiempo inicial y cuánto suma cada cosa. Guarda.', 'Añade a OBS los overlays «Temporizador» y «Valores del subathon».', 'Cuando empiece el live, pulsa Iniciar en la tarjeta «Temporizador» de En directo.']],
    ['Transmitir en TikTok, Kick y Twitch a la vez', 'home', ['En Inicio conecta TikTok con tu usuario.', 'En la tarjeta de plataformas escribe tus canales de Kick y Twitch.', 'Pulsa «Conectar todo». Las próximas veces se conectan solos con tu live de TikTok.', 'Si quieres seguidores y puntos del canal de Twitch, pega tu Client ID gratuito en Ajustes, en la tarjeta Twitch, y vincula tu cuenta.']],
    ['Premiar a tu público más fiel', 'fidelidad', ['En Comunidad → Fidelidad mira quién pasa más tiempo en tus lives y a cuántos viene.', 'Copia la URL de «Ranking de fidelidad» y añádela a OBS o a LIVE Studio.', 'En Dinámicas → Logros y rachas crea un logro con «horas en tus lives» y elige cuántos puntos da.']],
    ['Pasar todo a otro PC', 'account', ['En el PC viejo inicia sesión en Ajustes → Mi cuenta y pulsa «Guardar ahora».', 'Instala LiveTok en el nuevo e inicia sesión con la misma cuenta.', 'Pulsa «Traer de mi cuenta».', 'Copia también tus imágenes y sonidos: están en Overlays → Mis archivos → Abrir carpeta.']],
  ];
  function verVideo(v) {
    const vid = el('video', { controls: true, autoplay: true, playsinline: true }, el('track', { kind: 'subtitles', srclang: 'es', label: 'Español', src: `/ayuda/${v.id}.vtt`, default: true }));
    // Subtítulos en su propia franja (dentro del video se mezclan con el texto de la pantalla); en pantalla completa, los del reproductor.
    let conSub = localStorage.ltSubs !== '0';
    const sub = el('div', { class: 'vid-sub' }), pista = vid.textTracks[0];
    const subs = () => { const full = document.fullscreenElement === vid; pista.mode = conSub && full ? 'showing' : 'hidden'; sub.classList.toggle('hidden', !conSub); bSub.textContent = conSub ? 'Quitar subtítulos' : 'Poner subtítulos'; };
    const bSub = el('button', { class: 'btn ghost', onclick: () => { conSub = !conSub; localStorage.ltSubs = conSub ? '1' : '0'; subs(); } });
    pista.oncuechange = () => { sub.textContent = [...(pista.activeCues || [])].map(c => c.text).join(' '); };
    vid.onfullscreenchange = vid.onloadedmetadata = subs; subs();
    const d = el('dialog', { class: 'modal vid-modal', onclick: e => { if (e.target === d) d.close(); }, onclose: () => { vid.pause(); if (vid.src) URL.revokeObjectURL(vid.src); d.remove(); } },
      el('div', { class: 'modal-head' }, el('h2', {}, v.titulo), el('button', { class: 'x', 'aria-label': 'Cerrar', onclick: () => d.close() }, '✕')), el('div', { class: 'modal-body' }, vid, sub, el('p', { class: 'muted' }, v.texto)),
      el('div', { class: 'modal-foot' }, bSub, el('button', { class: 'btn soft', onclick: () => { d.close(); go(v.vista); } }, nombreVista(v.vista))));
    document.body.append(d); d.showModal();
    // Entero en memoria: así se puede avanzar y retroceder.
    fetch(`/ayuda/${v.id}.mp4`).then(r => { if (!r.ok) throw 0; return r.blob(); }).then(b => { vid.src = URL.createObjectURL(b); }).catch(() => { d.close(); toast('No se pudo abrir el video', 'err'); });
  }
  let videos = null;
  LTX.onView.ayuda = async () => {
    videos ??= await fetch('/ayuda/videos.json').then(r => r.ok ? r.json() : []).catch(() => []);
    $('#ayudaBody').replaceChildren(
      el('div', { class: 'card ay-hero' }, el('div', {}, el('h2', {}, 'Tutorial guiado'), el('p', {}, 'Ocho pasos dentro de la app. Puedes saltarlo o repetirlo cuando quieras.')), el('button', { class: 'btn primary lg', onclick: tutorial }, 'Hacer el tutorial')),
      ...(videos.length ? [el('h2', {}, 'Videos'), el('div', { class: 'vid-grid' }, videos.map(v => el('button', { class: 'vid', onclick: () => verVideo(v) }, el('span', { class: 'img' }, el('img', { src: `/ayuda/${v.id}.jpg`, alt: '', loading: 'lazy' }), el('em', {}, v.dura)), el('b', {}, v.titulo), el('small', {}, v.texto))))] : []),
      el('h2', {}, 'Guías paso a paso'), ...GUIAS.map(([t, v, l]) => el('details', { class: 'guia' }, el('summary', {}, t), el('ol', {}, l.map(x => el('li', {}, x)), goBtn(v, nombreVista(v))))),
      el('div', { class: 'card ay-hero', style: 'margin-top:22px' }, el('div', {}, el('h2', {}, '¿No encuentras algo?'), el('p', {}, 'Busca en las preguntas o escríbenos.')), el('div', { class: 'row' }, el('button', { class: 'btn soft', onclick: () => go('faq') }, 'Buscar en las preguntas'), el('button', { class: 'btn ghost', onclick: () => go('account') }, 'Escribir un mensaje'))));
  };

  // ================= PREGUNTAS =================
  const sin = sinEmoji;
  const QUE_ACCION = {
    alert: 'Muestra una tarjeta con título, texto e imagen en el overlay de alertas. Puedes elegir su estilo y cuántos segundos dura.', effect: 'Llena la pantalla con un efecto: confeti, corazones, fuegos artificiales… en el overlay de alertas.', sound: 'Reproduce uno de tus sonidos en el overlay de alertas.',
    media: 'Muestra una imagen, un GIF o un video en pantalla. Sirve para sustos a pantalla completa.', tts: 'Lee en voz alta el texto que escribas. Puedes usar {nick} para decir el nombre.', minecraft: 'Ejecuta uno o varios comandos en tu servidor de Minecraft, por ejemplo hacer aparecer una criatura con el nombre de quien envió el regalo.',
    roblox: 'Manda algo a tu partida de «LiveTok Mundo»: avanzar, retroceder, un desastre, un poder…', keys: 'Pulsa teclas en el juego que tengas en pantalla. Puedes combinar varias y mantenerlas el tiempo que quieras.', wheel: 'Hace girar una de tus ruletas en el overlay de alertas y ejecuta el premio que salga.', obs: 'Cambia de escena o muestra y oculta una fuente en OBS.',
    points: 'Da o quita puntos a la persona que activó la regla.', webhook: 'Avisa a otra dirección web o programa tuyo. Es para usuarios avanzados.', wait: 'Hace una pausa antes de la siguiente acción. 1000 milisegundos son 1 segundo.', goal: 'Suma, resta, fija o reinicia una meta personalizada.', timer: 'Suma o resta tiempo al temporizador del subathon, lo pausa o lo reinicia.', drop: 'Lanza una lluvia de puntos para tu chat.',
    chat: 'Muestra un mensaje de LiveTok en el overlay del chat y en el de respuestas a comandos. Si vinculaste tu cuenta en Comandos, también lo escribe en el chat de la plataforma.', streamerbot: 'Ejecuta una acción de Streamer.bot, si usas ese programa.', rule: 'Ejecuta otra de tus reglas. Sirve para no repetir las mismas acciones.', battle: 'Empieza, termina o reinicia la batalla de regalos.', wins: 'Suma o resta victorias y derrotas en el contador.', poll: 'Abre o cierra una encuesta en la que se vota desde el chat.',
    frenzy: 'Empieza un reto de likes contrarreloj.', bonus: 'Durante unos segundos multiplica los puntos y el tiempo que suma tu público.', captcha: 'Te pone una prueba en pantalla que tienes que resolver para seguir.', spinner: 'Abre una ruleta de rareza: el premio sale según si es común, raro, épico o legendario.',
    luces: 'Cambia el color de tus luces inteligentes unos segundos y luego las deja como estaban. Se añaden en Ajustes → Luces.', destaca: 'Enseña en grande, en el overlay «Mensaje destacado», el mensaje que activó la regla.', azar: 'Ejecuta una de las reglas que elijas, cada vez una distinta.', mcvoto: 'Abre una votación para que tu chat elija a qué modo de Minecraft se juega. El que gana empieza solo.', mcmodo: 'Empieza, para o reinicia un modo de Minecraft.', perfil: 'Cambia el perfil activo, y con él todas tus reglas. Sirve para pasar de un juego a otro.',
  };
  const QUE_TRIG = {
    gift: 'Se activa cuando llega un regalo. Puedes elegir uno concreto, cualquiera o solo los que cuesten a partir de cierta cantidad.', like: 'Se activa cada vez que se juntan los likes que indiques, por ejemplo cada 100.', follow: 'Se activa cuando alguien te empieza a seguir.', share: 'Se activa cuando alguien comparte tu live.', chat: 'Se activa cuando alguien escribe en el chat la palabra que elijas.',
    join: 'Se activa cuando alguien entra a tu live. Pon una espera para que no salte demasiado.', subscribe: 'Se activa cuando alguien se suscribe a ti.', redeem: 'Se activa cuando alguien canjea una recompensa con puntos del canal de Twitch. Necesita tu cuenta de Twitch vinculada en Ajustes.', raid: 'Se activa cuando otro streamer te manda a su público con un raid.',
    hito: 'Se activa cuando el live llega a la cifra que pongas: likes, monedas, seguidores nuevos, espectadores, minutos… Una sola vez o cada vez que se junta otra vez esa cantidad.', suma: 'Se activa cuando una misma persona junta las monedas que indiques, aunque sean muchos regalos pequeños.', live: 'Se activa sola al empezar o al terminar tu live. Sirve para una bienvenida, cambiar de escena o despedirte.', tecla: 'Se activa cuando pulsas la tecla que elijas, también dentro del juego.',
  };
  let faq = null;
  function construir() {
    const F = window.LT_FAQ.map(([c, l]) => [c, [...l]]), de = c => F.find(f => f[0] === c)[1];
    for (const [k, v] of Object.entries(TRIG)) if (QUE_TRIG[k]) de('Reglas y regalos').push([`¿Cuándo se activa «${sin(v[1])}»?`, QUE_TRIG[k], 'rules']);
    for (const [k, v] of Object.entries(ACT)) if (QUE_ACCION[k]) de('Reglas y regalos').push([`¿Qué hace la acción «${sin(v[1])}»?`, QUE_ACCION[k], 'rules']);
    if (typeof ovGroups === 'function') { const m = S.goals.length; F.push(['Qué hace cada overlay', ovGroups().flatMap(([, t, l]) => l.filter(x => !/^goal\.html/.test(x[2]) || !m).map(([n, d]) => [`¿Qué es el overlay «${sin(n)}»?`, sin(d).replace(/\s*\?\w+=[^\s]*(\s*·\s*)?/g, ' ').trim() + ` Está en el grupo «${sin(t)}».`, 'overlays']))]); }
    if (typeof LTRoblox === 'object' && LTRoblox.GAMES) {
      const r = de('Roblox'); for (const [, n, u, d] of Object.values(LTRoblox.GAMES)) r.push([`¿De qué trata «${n}»?`, `${d}. El progreso se cuenta en ${/z$/.test(u) ? u.replace(/z$/, 'ces') : /[aeiou]$/.test(u) ? u + 's' : u + 'es'}. Hay un preset listo llamado «Roblox: ${n}».`, 'roblox']);
      for (const [g, l] of LTRoblox.GROUPS) for (const [, , n, u] of l) r.push([`¿Qué hace «${n}» en Roblox?`, `Es una acción del grupo «${g}».${u ? ` La cantidad son: ${u.toLowerCase()}.` : ' No lleva cantidad.'} Pruébala con el botón del mismo nombre en Juegos → Roblox, sin estar en directo.`, 'roblox']);
    }
    F.push(['Presets', (S.presets || []).map(p => [`¿Qué hace el preset «${p.name}»?`, [p.description, p.requirements && 'Necesitas: ' + p.requirements].filter(Boolean).join(' '), 'presets'])]);
    F.push(['Comandos del chat', [['help', 'muestra los comandos disponibles'], ['score', 'dice cuántos puntos y qué nivel tiene quien lo escribe'], ['send', 'regala puntos a otra persona, por ejemplo «!dar 50 @amigo»'], ['spin', 'gira la ruleta de puntos'], ['drop', 'atrapa un premio cuando hay lluvia de puntos'], ['list', 'muestra tus comandos personalizados'], ['songPlay', 'pide una canción'], ['songRevoke', 'quita la canción que pediste'], ['songSkip', 'salta la canción que suena']].filter(([k]) => FX?.commands?.[k]).map(([k, d]) => [`¿Qué hace ${FX.commands[k]}?`, `Tu espectador lo escribe en el chat y ${d}. Puedes cambiar la palabra o apagarlo.`, k.startsWith('song') ? 'songs' : 'chat'])]);
    return F.filter(f => f[1].length);
  }
  const norm = s => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  const VACIAS = new Set('el la los las un una unos unas de del al a en y o que no se me mi tu su es por para con como cuando donde cual hay si lo le muy mas este esta esto'.split(' '));
  let cat = 'Todas';
  function pintarFaq() {
    const palabras = norm($('#faqQ').value).split(/[^a-z0-9]+/).filter(w => w.length > 1 && !VACIAS.has(w)).map(w => w.length > 5 ? w.replace(/(es|s|ar|er|ir|an|o|a)$/, '') : w);
    $('#faqCats').replaceChildren(...['Todas', ...faq.map(f => f[0])].map(c => el('button', { class: c === cat ? 'on' : '', onclick: () => { cat = c; pintarFaq(); } }, c)));
    const item = ([q, a, v]) => el('details', { class: 'guia' }, el('summary', {}, q), el('div', {}, a, v ? goBtn(v, nombreVista(v)) : null));
    const host = $('#faqList');
    if (palabras.length) {
      const r = faq.filter(f => cat === 'Todas' || f[0] === cat).flatMap(f => f[1]).map(x => { const q = norm(x[0]), a = norm(x[1]); let s = 0, n = 0; for (const w of palabras) { const e = q.includes(w) ? 3 : a.includes(w) ? 1 : 0; s += e; if (e) n++; } const f = q.replace(/[^a-z0-9ñ ]/g, ' ').replace(/ +/g, ' ').trim(), b = norm($('#faqQ').value).replace(/[^a-z0-9ñ ]/g, ' ').replace(/ +/g, ' ').trim(); if (b.length > 5 && f.includes(b)) s += 40; return [n * 10 + s, n, x]; }).filter(x => x[1] >= Math.max(1, Math.ceil(palabras.length / 2))).sort((a, b) => b[0] - a[0]).slice(0, 40);
      return host.replaceChildren(...(r.length ? [el('h2', {}, `${r.length} respuesta${r.length === 1 ? '' : 's'}`), ...r.map(x => item(x[2]))] : [el('div', { class: 'card vacio' }, ico('buscar'), el('h2', {}, 'No encontré nada con esas palabras'), el('p', { class: 'muted' }, 'Prueba con otras o escríbenos y te respondemos.'), el('button', { class: 'btn soft', onclick: () => go('account') }, 'Escribir un mensaje'))]));
    }
    host.replaceChildren(...faq.filter(f => cat === 'Todas' || f[0] === cat).flatMap(([c, l]) => [el('h2', {}, c), ...l.slice(0, cat === 'Todas' ? 5 : 999).map(item), cat === 'Todas' && l.length > 5 ? el('button', { class: 'btn ghost', onclick: () => { cat = c; pintarFaq(); $('#main').scrollTop = 0; } }, `Ver las ${l.length} de ${c}`) : null]).filter(Boolean));
  }
  $('#faqQ').oninput = () => faq && pintarFaq();
  LTX.onView.faq = safe(async () => { if (!FX) await loadFX(); faq = construir(); $('#faqInfo').textContent = `${faq.reduce((a, f) => a + f[1].length, 0)} respuestas. Escribe tu duda o elige un tema.`; pintarFaq(); });

  // ================= CONDICIONES Y PRIVACIDAD =================
  const P = (...t) => el('p', {}, ...t), H = t => el('h2', {}, t);
  function permisos() {
    const o = { uso: S.settings.privacidad?.uso === true, lives: S.settings.privacidad?.lives === true };
    const guardar = new Proxy(o, { set(t, k, v) { t[k] = v; safe(async () => { S.settings.privacidad = await api('POST', '/api/privacidad', { [k]: v }); toast('Guardado', 'ok'); })(); return true; } });
    return el('div', { class: 'card' }, el('h2', { style: 'margin-top:0' }, 'Lo que compartes'), pregunta(guardar, 'uso', ...Q_USO), pregunta(guardar, 'lives', ...Q_LIVES));
  }
  const DATOS = [
    ['Tu cuenta (Google)', 'Nombre, correo y foto que entrega Google, y tus ajustes: perfiles, reglas, metas y diseños. Nunca contraseñas, claves ni datos de tus espectadores.', 'Hasta que lo borres.'],
    ['Roblox', 'Tu código y los eventos que mandas a tu partida, con el nombre de quien los envió.', 'Se borran en cuanto el juego los recibe o a los pocos minutos.'],
    ['LIVES (solo si lo activas)', 'Nombre y enlaces de tus canales, espectadores, hora de inicio y juego.', 'Deja de verse a los 3 minutos de terminar.'],
    ['De la comunidad (solo si publicas o das like)', 'Lo que publicas, el nombre que escribes y tus likes.', 'Hasta que lo quites o borres tu cuenta.'],
    ['Uso de la app (solo si lo activas)', 'Un número al azar de tu instalación, nombre de tu canal, versión, preset activo, juego y plataformas conectadas.', '30 días sin abrir LiveTok.'],
    ['Avisos del creador', 'Nada. LiveTok solo pregunta si hay avisos nuevos.', 'No se guarda nada.'],
    ['Comentarios', 'Lo que escribas en el formulario y tu correo si lo pones. Se envía con Web3Forms.', 'El tiempo necesario para responderte.'],
  ];
  LTX.onView.legal = () => $('#legalBody').replaceChildren(
    permisos(),
    el('h1', {}, 'Condiciones de uso'), P(el('span', { class: 'muted' }, 'Última actualización: ' + FECHA)),
    H('1. Qué es LiveTok'), P('LiveTok es un programa gratuito para Windows creado por Nightkronz. Lee los eventos de tus directos y los convierte en alertas, sonidos, overlays y acciones en juegos. Al usarlo aceptas estas condiciones. Si no estás de acuerdo, no lo uses.'),
    H('2. Lo que puedes hacer'), P('Puedes instalarlo en tus equipos y usarlo en tus directos, también si ganas dinero con ellos. Lo que crees con LiveTok (tus reglas, diseños y directos) es tuyo.'), P('LiveTok es de código abierto: puedes ver su código, modificarlo y compartirlo con la licencia AGPL-3.0. Si publicas una versión tuya, debe llevar esa misma licencia, ofrecer su código, decir que está modificada y mostrar en su pantalla principal «Creado por Nightkronz · TikTok @nightkronzz». ', el('a', { href: 'https://github.com/nightkronzz/LiveTok-TikTok-Live/blob/main/CREDITOS.md', target: '_blank', rel: 'noopener' }, 'Créditos obligatorios'), ' · ', el('a', { href: 'https://github.com/nightkronzz/LiveTok-TikTok-Live', target: '_blank', rel: 'noopener' }, 'Código y licencia en GitHub'), '.'),
    H('3. Lo que no puedes hacer'), P('Si compartes LiveTok o una versión tuya, no puedes quitar, tapar ni cambiar el crédito a Nightkronz y su TikTok, hacerla pasar por la oficial ni usar el nombre o el logo de LiveTok para ella. Quien no lo cumpla pierde el permiso para compartirla. En los servicios de LiveTok (LIVES, De la comunidad, Roblox y ajustes en la nube) no se permite acosar, engañar, enviar mensajes masivos, saltarse las normas de una plataforma ni hacer algo ilegal.'),
    H('4. Las plataformas'), P('LiveTok no está afiliado a TikTok, Kick, Twitch, Roblox, Mojang, Microsoft, Spotify, OBS ni Google, y no cuenta con su aprobación. Sus nombres y logos son de sus dueños y solo sirven para señalar cada conexión. La conexión con TikTok no es oficial: puede dejar de funcionar si la plataforma cambia. Eres responsable de cumplir las normas de cada servicio que uses, incluidas las de edad mínima para transmitir y recibir regalos.'),
    H('5. Tu contenido'), P('Eres responsable de lo que muestras y de tener permiso para usar las imágenes, videos, música y sonidos que añadas, también los que encuentres con el buscador de sonidos. También respondes de lo que el programa lea en voz alta o muestre en tu directo: usa los filtros y bloquea a quien moleste.'), P('Al publicar algo en «De la comunidad» dejas que cualquiera lo vea, lo copie y lo cambie. Publica solo lo que sea tuyo, sin nombres ni textos ofensivos. Puedes quitarlo cuando quieras; quien ya lo copió lo conserva. Lo que incumpla estas condiciones se puede ocultar.'),
    H('6. Puntos, ruletas y subastas'), P('Los puntos no tienen valor económico y no se cambian por dinero. Si ofreces premios o sorteos, eres quien los organiza y debes cumplir las leyes de tu país y las normas de la plataforma.'),
    H('7. LIVES'), P('Aparecer es voluntario. No se permiten nombres ofensivos ni hacerse pasar por otra persona; quien lo haga puede ser retirado de la lista. Los directos de otras personas son responsabilidad de quien los hace.'),
    H('8. Apoyos voluntarios'), P('Las donaciones son voluntarias, no compran funciones ni soporte y se pagan en la página de cada servicio, con sus condiciones.'),
    H('9. Sin garantías'), P('LiveTok se ofrece tal como está. Se trabaja para que funcione bien, pero no se garantiza que esté siempre disponible ni libre de errores. Hasta donde permita la ley, Nightkronz no responde por ingresos perdidos, sanciones de una plataforma, partidas o mundos dañados ni datos perdidos. Guarda copias de lo que te importe. Nada de esto limita los derechos que la ley de tu país te da como consumidor.'),
    H('10. Cambios'), P('Si estas condiciones cambian de forma importante, LiveTok te lo dirá y te pedirá que las aceptes de nuevo.'),
    el('hr'), el('h1', {}, 'Política de privacidad'), P(el('span', { class: 'muted' }, 'Última actualización: ' + FECHA)),
    H('En pocas palabras'), P('Casi todo se queda en tu PC. No hay anuncios, no se venden datos y no se hace seguimiento. Lo que sale es lo necesario para la función que uses, y las dos cosas opcionales están arriba para que decidas.'),
    H('Quién es responsable'), P('Nightkronz, creador de LiveTok. Puedes escribir desde Ajustes → Mi cuenta → Comentarios.'),
    H('Lo que se queda en tu PC'), P('Tu usuario de cada plataforma, tus reglas, tus archivos, el chat, los regalos, tus espectadores y sus puntos, el registro de acciones y todas tus contraseñas y claves. Si inicias sesión en TikTok, Kick o Twitch para usar su chat oficial, esa sesión también se queda en tu PC: lo haces en la página de la plataforma y LiveTok no ve tu contraseña.'),
    H('Lo que se guarda en el servidor'), P('Se usa Supabase, un proveedor de bases de datos. Solo hay esto:'),
    el('table', {}, el('thead', {}, el('tr', {}, ['Para qué', 'Qué datos', 'Cuánto tiempo'].map(t => el('th', {}, t)))), el('tbody', {}, DATOS.map(f => el('tr', {}, f.map((x, i) => el('td', {}, i ? x : el('b', {}, x))))))),
    H('Servicios con los que habla tu PC'), P('Cada uno recibe tu dirección IP y lo necesario para responder, y tiene su propia política: TikTok y Euler Stream (conexión y catálogo de regalos), Kick, Twitch, Spotify si lo conectas, Deezer y Apple para reconocer las canciones que pide tu chat (reciben solo el nombre de la canción), YouTube si eliges poner ahí la música (lo abre tu navegador), Discord si pones un webhook para avisar de tus lives, Google si inicias sesión, GitHub (actualizaciones y enlaces de apoyo), Mojang, Fabric, Adoptium y Modrinth si creas un servidor de Minecraft, y MyInstants si buscas sonidos.'),
    P('Si activas las voces de TikTok, el texto que se lee se envía a un servicio público gratuito (weilnet) que no pertenece a LiveTok ni a TikTok. Viene apagado.'),
    H('Datos de tus espectadores'), P('LiveTok trata en tu PC los nombres, fotos y mensajes públicos de quienes participan en tu directo, para mostrarlos, llevar sus puntos y logros y guardar el resumen de cada live. Puedes borrar a cualquiera en Usuarios y puntos. Si te lo pide alguien de tu público, hazlo.'),
    H('Tus derechos'), P('Puedes ver, corregir, exportar y borrar tus datos. Los ajustes se exportan en Ajustes → General y los de la nube se borran en Ajustes → Mi cuenta. Los permisos de arriba se cambian cuando quieras y, al decir que no a los dos, se borra lo que hubiera de tu instalación. Para cualquier otra petición, escribe.'),
    H('Menores'), P('LiveTok no está dirigido a menores de 13 años. Si eres menor de edad, úsalo con permiso de tu madre, padre o tutor y respeta la edad mínima de cada plataforma.'),
    H('Seguridad'), P('Las conexiones van cifradas y cada persona solo puede leer sus propios datos. Ningún sistema es perfecto: si hubiera un problema que te afecte, se avisará en la app.'));
})();