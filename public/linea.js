// Línea de arriba: avisos del creador, recomendaciones según lo que tengas puesto y consejos.
// Cada consejo es [texto, pantalla que abre, condición]. Con condición es una recomendación: solo sale si se cumple.
const CONSEJOS = [
  // ---------- según lo que te falte ----------
  ['Escribe tu usuario en Inicio y pulsa Conectar cuando estés en directo.', 'home', c => !c.usuario],
  ['Tu perfil no tiene reglas. Añade un preset y empieza con todo hecho.', 'presets', c => !c.reglas.length],
  ['Tienes reglas apagadas en este perfil. Enciéndelas si las quieres usar.', 'rules', c => c.reglas.some(r => r.enabled === false)],
  ['Ninguna regla agradece a tus nuevos seguidores. Crea una con el disparador «Seguidor».', 'rules', c => c.reglas.length && !c.dispara('follow')],
  ['Nada pasa cuando comparten tu live. Prueba una regla con «Compartir».', 'rules', c => c.reglas.length && !c.dispara('share')],
  ['Haz que los likes también cuenten: crea una regla cada 100 likes.', 'rules', c => c.reglas.length && !c.dispara('like')],
  ['Tus reglas no tienen sonido. Añade uno a tu regalo más enviado.', 'rules', c => c.reglas.length && !c.hace('sound')],
  ['Guarda en video los mejores momentos: OBS lo hace solo cuando llega un regalo grande.', 'tools', c => c.obs && c.fx?.clip && !c.fx.clip.enabled],
  ['Tu público junta puntos y no tiene en qué gastarlos. Abre la tienda de puntos.', 'tools', c => c.fx?.tienda && !c.fx.tienda.enabled],
  ['Crea un comando para tu chat, por ejemplo !susto, con el disparador «Comando».', 'rules', c => c.reglas.length && !c.dispara('chat')],
  ['Da las gracias a quien se suscribe: crea una regla con «Suscripción».', 'rules', c => c.reglas.length && !c.dispara('subscribe')],
  ['Aún no usas ruletas. Haz que un regalo gire una con premios tuyos.', 'wheel', c => c.reglas.length && !c.hace('wheel')],
  ['Añade confeti o fuegos artificiales a tu regalo más caro con la acción «Efecto».', 'rules', c => c.reglas.length && !c.hace('effect')],
  ['Solo tienes un perfil. Crea uno por juego y cambia con un clic.', 'rules', c => c.perfiles === 1 && c.reglas.length > 5],
  ['Inicia sesión para guardar una copia de tus ajustes en tu cuenta.', 'account', c => c.cuenta === false],
  ['La voz del chat está apagada. Enciéndela y escucha a tu público mientras juegas.', 'voz', c => c.fx && !c.fx.tts?.enabled],
  ['La voz puede dar las gracias por cada regalo. Se activa en Voz del chat.', 'voz', c => c.fx?.tts && !c.fx.tts.thanks?.on],
  ['Aún no tienes archivos propios. Sube sonidos e imágenes para tus alertas.', 'media', c => c.archivos === 0],
  ['Conecta OBS para cambiar de escena con un regalo y recargar los overlays de golpe.', 'settings', c => c.obs === false],
  ['Los avisos del subathon siguen de fábrica. Ajusta cuánto suma cada cosa.', 'tools', c => c.hace('timer') && c.fx?.timer?.perFollow === 10],
  ['Pon tus redes en el overlay «Redes sociales»: ahora salen las de ejemplo.', 'overlays', c => c.fx?.social?.some(x => /tu_instagram|tucanal|tuserver/.test(x.text || ''))],
  ['Todos tus overlays siguen con el diseño de fábrica. Pulsa «Editar» y dales tu estilo.', 'overlays', c => c.disenos === 0],
  ['Ya estás en vivo. Mira el chat y las donaciones en «En directo».', 'directo', c => c.vivo],
  ['Aparece en LIVES mientras transmites y deja que otros te encuentren.', 'lives', c => c.vivo && !c.lives],
  ['¿También transmites en Kick o Twitch? Conéctalos y todo funciona igual.', 'home', c => !c.kick && !c.twitch],
  ['Prueba tus reglas antes del live con el Simulador de Inicio.', 'home', c => !c.vivo && c.reglas.length],

  // ---------- empezar ----------
  ['No hace falta estar en directo para probar: usa el Simulador.', 'home'],
  ['Para conectar tu live solo hace falta tu usuario, sin contraseña.', 'faq'],
  ['Espera medio minuto después de empezar tu live antes de conectar.', 'home'],
  ['Un perfil es un conjunto de reglas. Ten uno por juego.', 'rules'],
  ['Repite el tutorial cuando quieras en Ayuda.', 'ayuda'],
  ['Busca cualquier duda en Preguntas: hay más de cien respuestas.', 'faq'],
  ['Cambia los colores de la app en Apariencia. Hay 12 temas.', 'temas'],
  ['Si cierras la ventana, busca LiveTok junto al reloj de Windows.', 'home'],

  // ---------- reglas y regalos ----------
  ['Una regla puede hacer varias cosas seguidas: alerta, sonido y efecto.', 'rules'],
  ['Pon la acción «Esperar» entre dos acciones para darles ritmo.', 'rules'],
  ['Escribe {nick} en tus textos y saldrá el nombre de quien envió el regalo.', 'rules'],
  ['Usa {count} para decir cuántos regalos llegaron de golpe.', 'rules'],
  ['Una regla «comodín» responde a los regalos que no tienen regla propia.', 'rules'],
  ['Con «Cantidad mínima» puedes pedir una racha de 5 rosas para activar algo.', 'rules'],
  ['Pon una espera a los efectos fuertes para que no se junten.', 'rules'],
  ['«Espera por usuario» evita que una sola persona repita lo mismo sin parar.', 'rules'],
  ['Haz reglas solo para suscriptores o moderadores con «Quién puede activarla».', 'rules'],
  ['Cobra puntos por una regla: solo se activa si la persona tiene suficientes.', 'rules'],
  ['Una regla puede funcionar solo en TikTok, solo en Kick o solo en Twitch.', 'rules'],
  ['Con «Monedas mínimas» la regla solo cuenta los regalos desde cierto valor.', 'rules'],
  ['Pulsa «Probar» en una regla para verla funcionar al momento.', 'rules'],
  ['Duplica tu perfil antes de hacer cambios grandes.', 'rules'],
  ['¿Falta un regalo nuevo? Pulsa «Actualizar desde TikTok» en Regalos.', 'gifts'],
  ['Puedes cambiar el nombre y la imagen de cualquier regalo.', 'gifts'],
  ['Filtra los regalos por precio para encontrar rápido los baratos.', 'gifts'],
  ['Deja algo divertido en los regalos de 1 moneda: son los que más llegan.', 'gifts'],
  ['Si se acumulan acciones, vacía la cola desde «En directo».', 'directo'],
  ['Puedes cerrar LiveTok en pleno directo: los tops y contadores siguen al volver.', 'directo'],
  ['¿Un top de todo el mes? Elige «Se guardan siempre» en «En directo».', 'directo'],
  ['Una acción «Regla» puede lanzar otra regla que ya tengas hecha.', 'rules'],
  ['Haz un combo: Rosa + GG + Perfume en un minuto lanzan algo especial.', 'tools'],
  ['Mira los presets de otros streamers en Juegos → De la comunidad.', 'galeria'],
  ['Comparte tus reglas con un código. Tus contraseñas nunca se incluyen.', 'rules'],
  ['«Pausar todo» detiene acciones, sonidos y voz con un clic o una tecla.', 'directo'],
  ['Maneja tu live desde el móvil: escanea el código en «Usar el móvil».', 'directo'],
  ['«Abrir control» deja a mano el temporizador, los juegos y tus acciones.', 'directo'],
  ['Al terminar tu live, crea la imagen con el resumen y súbela a TikTok.', 'historial'],
  ['En «Mis lives» comparas cada directo con los anteriores.', 'historial'],
  ['Una regla puede sumar o quitar puntos a quien la activa.', 'rules'],

  // ---------- overlays ----------
  ['Si usas TikTok LIVE Studio, abre LiveTok antes que LIVE Studio.', 'overlays'],
  ['La URL de un overlay se copia una sola vez: tus cambios se ven solos.', 'overlays'],
  ['«Alertas» es el overlay imprescindible. Los demás son opcionales.', 'overlays'],
  ['Copia en OBS el ancho y alto de cada tarjeta para que no salga cortado.', 'overlays'],
  ['¿Un overlay vacío? Muchos no muestran nada hasta que pasa algo. Pulsa «Probar».', 'overlays'],
  ['«Recargar overlays» los refresca todos a la vez.', 'overlays'],
  ['En el editor puedes tocar una parte del overlay y arrastrarla.', 'overlays'],
  ['Pon todos los overlays en versión simple con un solo botón.', 'overlays'],
  ['¿Transmites en vertical? Elige el formato 9:16 en el editor.', 'overlays'],
  ['Copia el diseño de un overlay y pégalo en otro desde «Más».', 'overlays'],
  ['«URL con el diseño fijo» te deja tener el mismo overlay con dos estilos.', 'overlays'],
  ['El menú de regalos enseña a tu público qué hace cada uno.', 'overlays'],
  ['El tablero de regalos cuenta cuántas veces se activó cada uno.', 'overlays'],
  ['El tarro de regalos se llena durante el live. También tiene modo 2048.', 'overlays'],
  ['«Compañeros» pone a tus mejores donadores a pasear por la pantalla.', 'overlays'],
  ['«Donante destacado» enseña cuánto falta para superar al primero.', 'overlays'],
  ['La barra inteligente junta tiempo, seguidores, monedas y likes.', 'overlays'],
  ['Pon un marco a tu cámara: neón, aurora, píxel, cristal, retro o mínimo.', 'overlays'],
  ['El dashboard es ideal para un segundo monitor.', 'overlays'],
  ['El dock de eventos te enseña todo sin salir de OBS.', 'overlays'],
  ['«Días del extensible» cambia de día solo. Tú escribes el texto.', 'overlays'],
  ['Los emojis del chat pueden volar por la pantalla.', 'overlays'],
  ['En un PC justo, pon solo los overlays que uses.', 'overlays'],
  ['¿Alertas sin sonido en OBS? Activa «Controlar audio a través de OBS» en la fuente.', 'overlays'],
  ['¿Sonidos dobles? Tienes el overlay de alertas puesto dos veces.', 'overlays'],
  ['Las 8 pantallas sirven para que cada alerta salga en un sitio distinto.', 'settings'],
  ['El marcador PK sigue solo tus batallas de TikTok.', 'overlays'],
  ['El jefe final pierde vida con cada regalo. Avisa a tu público cuando le quede poca.', 'overlays'],
  ['La mascota crece con los regalos y se guarda de un live a otro.', 'overlays'],
  ['Pon «Empezamos pronto» en una escena de OBS y entra cuando haya gente.', 'overlays'],
  ['Despide el live con los créditos: salen los nombres de quienes apoyaron.', 'overlays'],
  ['Usa diseños de overlays hechos por otras personas y deshaz el cambio si no te gusta.', 'galeria'],

  ['Inicia sesión en TikTok una vez y su chat aparece solo al empezar tu live.', 'directo'],
  ['El chat flotante se queda encima de cualquier juego y no se ve en tu live.', 'directo'],
  ['En el chat flotante, toca un mensaje para silenciar, bloquear o borrar.', 'directo'],
  ['Con Ctrl+Alt+X los clics atraviesan el chat flotante y llegan al juego.', 'directo'],

  // ---------- sonido, voz y chat ----------
  ['Busca sonidos en internet sin salir de la app y añádelos con un clic.', 'audio'],
  ['Cada sonido puede tener un atajo de teclado, incluso con LiveTok minimizado.', 'audio'],
  ['Dale una voz distinta a cada persona en «Personas concretas».', 'voz'],
  ['Haz que solo se lean los mensajes que empiecen por !tts.', 'voz'],
  ['Elige a quién lee la voz en cada plataforma: todos, seguidores o suscriptores.', 'voz'],
  ['¿Mucho spam en la voz? Baja el máximo de letras o pon un coste en puntos.', 'voz'],
  ['Las voces de Windows funcionan sin internet.', 'voz'],
  ['Tu público puede pedir canciones y que suenen en YouTube, sin pagar Premium.', 'songs'],
  ['Al pedir una canción no hace falta escribirla perfecta ni poner el artista.', 'songs'],
  ['Muestra la canción que suena en tu PC, aunque no uses Spotify.', 'songs'],
  ['Cambia el texto de cada comando y lo que responde.', 'chat'],
  ['Apaga los comandos que no uses.', 'chat'],
  ['El overlay del chat enseña el nivel de donador y el del club de fans de cada persona.', 'overlays'],
  ['El overlay del chat tiene tres diseños: como en TikTok, burbujas y panel.', 'overlays'],

  // ---------- comunidad ----------
  ['Descarga la lista de tus espectadores y ábrela en Excel.', 'users'],
  ['Ponle nombre propio a los puntos de tu live.', 'users'],
  ['Tu público ve sus puntos escribiendo !puntos.', 'users'],
  ['Los puntos se guardan entre un live y otro.', 'users'],
  ['Toca el nombre de alguien para ver su ficha: regalos, logros y desde cuándo viene.', 'users'],
  ['¿La voz dice mal un nombre? Corrígelo en la ficha de esa persona.', 'users'],
  ['En Fidelidad ves quién pasa más tiempo en tus lives y a cuántos viene.', 'fidelidad'],
  ['Pon en tu live el top 30 de donadores y de tiempo.', 'fidelidad'],
  ['Tu público ve cuánto tiempo lleva contigo escribiendo !horas.', 'fidelidad'],
  ['Premia a quien viene cada día con la racha de asistencia.', 'tools'],
  ['Tu público puede formar clanes escribiendo !clan y un nombre.', 'tools'],
  ['Bloquea a quien moleste: no activa reglas ni sale en los overlays.', 'settings'],
  ['Regala puntos a quien quieras desde la lista de usuarios.', 'users'],

  // ---------- dinámicas y metas ----------
  ['Haz un subathon: cada regalo alarga el directo.', 'tools'],
  ['Pon una barra de energía: tu público la llena y empieza una fiesta.', 'tools'],
  ['Un regalo puede hacer algo distinto cada vez con «Una regla al azar».', 'rules'],
  ['Celebra los 10 000 likes con una regla «Al llegar a…».', 'rules'],
  ['Premia a quien junta muchas monedas con regalos pequeños: «Suma de regalos».', 'rules'],
  ['Una regla puede saltar al empezar o al terminar tu live.', 'rules'],
  ['Abajo en el overlay del chat ves quién acaba de entrar y qué nivel tiene.', 'overlays'],
  ['Mira cómo sube el combo de cada regalo, arriba en el overlay del chat.', 'overlays'],
  ['¿Un overlay se quedó parado? Pulsa «Recargar» en su tarjeta: los demás siguen igual.', 'overlays'],
  ['¿Transmites también en Kick o Twitch? Guarda tus canales y verás los tres chats juntos.', 'home'],
  ['Dale emoción a un regalo: pon una regla con un 10 % de probabilidad.', 'rules'],
  ['Al acabar el temporizador puede activarse una regla tuya.', 'tools'],
  ['Haz una encuesta: tu público vota escribiendo 1, 2 o 3.', 'tools'],
  ['Prueba un sprint de likes cuando el live esté tranquilo.', 'tools'],
  ['Lanza una trivia, un ahorcado o adivina el número y reparte puntos.', 'tools'],
  ['Promete un reto: «a las 5000 monedas canto». El overlay enseña cuánto falta.', 'tools'],
  ['En el likeatón gana quien más likes da.', 'tools'],
  ['La lluvia de puntos premia a los primeros que escriben el comando.', 'tools'],
  ['Programa la lluvia de puntos para que salga sola cada cierto tiempo.', 'tools'],
  ['Abre una subasta: gana quien más monedas envíe antes del final.', 'tools'],
  ['En la batalla de regalos cada equipo tiene el suyo. Rosa contra GG viene lista.', 'tools'],
  ['El captcha de castigo te para el juego hasta que lo resuelvas.', 'tools'],
  ['Repite un mensaje cada pocos minutos con los Temporizadores.', 'tools'],
  ['La ruleta de rareza abre un cofre con premios comunes, raros y legendarios.', 'tools'],
  ['Pon una meta pequeña al empezar: alcanzarla pronto anima el live.', 'community'],
  ['Al llegar a una meta puede subir sola y activar una regla.', 'community'],
  ['Enseña varias metas a la vez con «Metas apiladas».', 'community'],
  ['Pon varias ruletas, cada una con su regalo.', 'wheel'],
  ['Cuenta tus victorias con Alt + = y tus derrotas con Alt + −.', 'home'],

  // ---------- Chicas contra chicos ----------
  ['En «Chicas contra chicos» tu chat se empuja la pantalla. Se abre con un botón.', 'duelo'],
  ['«Chicas contra chicos» también tiene formato vertical, para lives desde TikTok.', 'duelo'],
  // ---------- Roblox ----------
  ['«LiveTok Mundo» en Roblox tiene nueve juegos, todos gratis.', 'roblox'],
  ['Cada juego de Roblox tiene su propio código. Solo lo pones una vez.', 'roblox'],
  ['En Roblox, tus espectadores juegan contigo desde el chat del live.', 'roblox'],
  ['Prueba la Torre en Roblox: tu público decide si llegas arriba.', 'roblox'],
  ['¿Roblox va lento? Baja la calidad gráfica en el menú del juego.', 'roblox'],

  // ---------- Minecraft ----------
  ['Minecraft tiene 35 modos con sus regalos ya preparados.', 'minecraft'],
  ['Los modos con arena no tocan tu mundo y devuelven tus objetos al salir.', 'minecraft'],
  ['En «Caos» cae un desastre al azar cada pocos segundos.', 'minecraft'],
  ['En «Supervivencia» todo lo que aparece lo manda tu público.', 'minecraft'],
  ['Cambia títulos, colores y paisaje de cada modo de Minecraft.', 'minecraft'],
  ['No hace falta instalar Java: LiveTok lo descarga si lo necesita.', 'minecraft'],
  ['Reinicia solo la arena sin perder tu mundo.', 'minecraft'],
  ['Guarda una copia del mundo antes de reiniciarlo.', 'minecraft'],
  ['¿Va lento Minecraft? Pon menos TNT o criaturas por regalo.', 'minecraft'],
  ['En Minecraft puedes ver el chat de tu live dentro del juego.', 'minecraft'],
  ['Deja que tu chat vote el siguiente modo de Minecraft.', 'minecraft'],
  ['También funciona con Bedrock: PC, consola y móvil.', 'minecraft'],
  ['Escribe tu nombre de Minecraft con sus mayúsculas exactas.', 'minecraft'],
  ['LiveTok también funciona en tu servidor alquilado y en tu mundo de un jugador.', 'minecraft'],
  ['Enseña en tu live la IP de tu servidor, para Java y Bedrock, con el overlay «IP del servidor».', 'overlays'],
  ['Con amigos en el servidor, elige a quién le caen los regalos.', 'minecraft'],

  // ---------- otros juegos ----------
  ['Un regalo puede pulsar una tecla en casi cualquier juego.', 'presets'],
  ['Hay presets de teclado para Terraria, Valheim, GTA V, carreras, plataformas y terror.', 'presets'],
  ['¿Tienes luces WLED, Hue, Govee o LIFX? Tus regalos pueden cambiarles el color.', 'settings'],
  ['Las teclas solo llegan a la ventana que tengas delante.', 'presets'],
  ['Mantén una tecla pulsada: 2000 en «Mantener» son dos segundos.', 'rules'],
  ['No uses teclas simuladas en juegos en línea con antitrampas.', 'faq'],
  ['¿Juegas en otro PC? Activa la red local y descarga allí el agente.', 'settings'],

  // ---------- cuidar tu LiveTok y tu live ----------
  ['Pulsa Ctrl + K para encontrar cualquier cosa de LiveTok.', 'home'],
  ['Pulsa Conectar antes de empezar: LiveTok espera y entra solo a tu live.', 'home'],
  ['LiveTok guarda copias de tus ajustes. Puedes volver a una anterior.', 'settings'],
  ['Pon tus horarios en pantalla con el overlay «Horario de lives».', 'overlays'],
  ['Enseña en grande el mensaje de alguien con «Mensaje destacado».', 'directo'],
  ['Lanza una regla con una tecla sin salir del juego.', 'rules'],
  ['Al terminar, el resumen de tu live puede llegar solo a tu Discord.', 'settings'],  ['Exporta una copia de tus reglas antes de cambiar de PC.', 'settings'],
  ['Si hay algo que mejorar, escríbenos desde Mi cuenta. Todo se lee.', 'account'],
  ['No enseñes en pantalla las URL de tus overlays si usas la red local.', 'overlays'],
  ['Saluda por su nombre a quien entra: se queda más tiempo.', 'directo'],
  ['Explica al empezar qué hace cada regalo. Repítelo de vez en cuando.', 'directo'],
  ['Mira la gráfica de «En directo» para saber qué momentos gustaron más.', 'directo'],
  ['Transmite a la misma hora: tu público sabrá cuándo encontrarte.', 'directo'],
  ['Avisa solo en tu Discord cada vez que empieces live. Se activa en Ajustes.', 'settings'],
  ['Haz una prueba de sonido con el Simulador antes de empezar.', 'home'],
];

(() => {
  const linea = $('#linea'), txt = $('#lineaTxt'), tipo = $('#lineaTipo');
  const lee = (k, d) => { try { return JSON.parse(localStorage.getItem(k)) ?? d; } catch { return d; } }, guarda = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch {} };
  const SEG = 10, mezcla = a => { a = [...a]; for (let i = a.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [a[i], a[j]] = [a[j], a[i]]; } return a; };
  let avisos = [], vivo = false, cuenta = null, cola = [], turno = 0, nAviso = 0, actual = null, quieta = false, reloj = 0, anterior = '';

  // Lo que se sabe de cómo tienes LiveTok. No sale del PC.
  function contexto() {
    const s = S.settings || {}, reglas = S.rules || [];
    return {
      usuario: s.username, reglas, perfiles: (S.profiles || []).length, archivos: (S.media || []).length, obs: !!s.obs?.enabled, disenos: Object.keys(S.overlays?.d || {}).length + (S.overlays?.all ? 1 : 0),
      kick: s.kick?.channel, twitch: s.twitch?.channel, lives: s.privacidad?.lives === true, fx: typeof FX === 'object' ? FX : null, vivo, cuenta,
      dispara: t => reglas.some(r => r.trigger?.type === t), hace: t => reglas.some(r => (r.actions || []).some(a => a.type === t)),
    };
  }
  const cumple = (k, c) => { try { return !k[2] || !!k[2](c); } catch { return false; } };
  /** Una recomendación para ti y un consejo, por turnos. No se repite ninguno hasta que salen todos. */
  function consejo() {
    const c = contexto();
    for (let vuelta = 0; vuelta < 2; vuelta++) {
      const tuya = turno % 2 === 0, i = cola.findIndex(k => !!k[2] === tuya && cumple(k, c)), j = i >= 0 ? i : cola.findIndex(k => cumple(k, c));
      if (j >= 0) return cola.splice(j, 1)[0];
      cola = mezcla(CONSEJOS);
    }
    return null;
  }
  const visibles = () => { const no = lee('lt_avisos_no', []); return avisos.filter(a => !no.includes(a.id)); };
  function siguiente() {
    const av = visibles(), quiere = lee('lt_consejos', true);
    // Un aviso del creador cada tres turnos; si has ocultado los consejos, solo avisos.
    let n = null;
    if (av.length && (!quiere || turno % 3 === 0)) n = { aviso: av[nAviso++ % av.length] };
    else if (quiere) { const k = consejo(); if (k) n = { texto: k[0], ir: k[1], tuya: !!k[2] }; }
    turno++; pinta(n);
  }
  function pinta(n) {
    actual = n; document.body.classList.toggle('con-linea', !!n); linea.classList.toggle('hidden', !n); if (!n) return;
    const texto = n.aviso ? n.aviso.texto : n.texto, clave = texto + (n.aviso?.id || '');
    linea.classList.toggle('es-aviso', !!n.aviso); tipo.textContent = n.aviso ? 'Aviso' : n.tuya ? 'Para ti' : 'Consejo';
    $('#lineaX').title = n.aviso ? 'Quitar este aviso' : 'Ocultar los consejos'; $('#lineaX').setAttribute('aria-label', $('#lineaX').title);
    if (clave === anterior) return; anterior = clave;
    const s = el('span', {}, texto); txt.replaceChildren(s); txt.disabled = !!n.aviso && !n.aviso.enlace;
    txt.title = n.aviso ? (n.aviso.enlace ? 'Abrir ' + n.aviso.enlace : '') : 'Ir a esa pantalla';
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    s.animate([{ transform: 'translateX(40px)', opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: 420, easing: 'cubic-bezier(.2,.8,.2,1)' });
    const sobra = s.scrollWidth - txt.clientWidth; // Si no cabe, se desliza hasta el final.
    if (sobra > 4) s.animate([{ transform: 'none', offset: 0 }, { transform: 'none', offset: .2 }, { transform: `translateX(${-sobra - 8}px)`, offset: .8 }, { transform: `translateX(${-sobra - 8}px)`, offset: 1 }], { duration: SEG * 1000, delay: 420 });
  }
  const arranca = () => { clearInterval(reloj); reloj = setInterval(() => { if (!quieta && !document.hidden) siguiente(); }, SEG * 1000); };
  linea.onmouseenter = () => { quieta = true; }; linea.onmouseleave = () => { quieta = false; };
  txt.onclick = () => { if (!actual) return; if (!actual.aviso) go(actual.ir); else if (/^https:\/\//.test(actual.aviso.enlace || '')) window.open(actual.aviso.enlace, '_blank'); };
  $('#lineaX').onclick = () => {
    if (actual?.aviso) guarda('lt_avisos_no', [...lee('lt_avisos_no', []), actual.aviso.id].slice(-50));
    else { guarda('lt_consejos', false); $('#verConsejos').checked = false; toast('Consejos ocultos. Puedes volver a verlos en Ajustes → Apariencia.'); }
    quieta = false; siguiente(); arranca();
  };
  $('#verConsejos').checked = lee('lt_consejos', true);
  $('#verConsejos').onchange = e => { guarda('lt_consejos', e.target.checked); siguiente(); arranca(); };

  async function trae() { try { const r = await api('GET', '/api/anuncios'); avisos = Array.isArray(r) ? r : []; } catch {} }
  const miraCuenta = () => api('GET', '/api/account').then(a => { cuenta = a.configured === false ? null : !!a.loggedIn; }).catch(() => {});
  LTX.onMsg.push(m => { if (m.kind === 'status') vivo = m.status === 'conectado'; if (m.kind === 'account') miraCuenta(); });
  let lista = false;
  LTX.onState.push(() => { vivo = S.status === 'conectado'; if (lista) return; lista = true; Promise.all([trae(), miraCuenta()]).finally(() => { siguiente(); arranca(); }); });
  setInterval(async () => { const antes = avisos.map(a => a.id).join(); await trae(); if (avisos.map(a => a.id).join() !== antes) { turno = 0; siguiente(); arranca(); } }, 600000);

  // ---------- panel del creador: escribir avisos ----------
  function pintaPanel() {
    const host = $('#panelAvisos'); if (host.firstChild) return listaPanel();
    const t = el('textarea', { rows: '2', maxlength: '160', placeholder: 'Escribe lo que quieras contar a todos', 'aria-label': 'Texto del aviso', oninput: () => { n.textContent = `${t.value.length}/160`; } }), n = el('span', { class: 'muted small' }, '0/160');
    const enlace = el('input', { placeholder: 'https://… (opcional)', maxlength: '300' }), dias = el('select', {}, [[1, '1 día'], [3, '3 días'], [7, '7 días'], [30, '30 días']].map(([v, x]) => el('option', { value: v, selected: v === 3 }, x)));
    host.append(el('div', { class: 'card-head' }, el('h2', {}, 'Avisos para todos'), n), t,
      el('div', { class: 'row', style: 'margin-top:10px' }, el('label', { class: 'field grow' }, 'Enlace', enlace), el('label', { class: 'field' }, 'Se ve durante', dias),
        el('button', { class: 'btn primary', onclick: safe(async () => {
          const texto = t.value.trim(); if (texto.length < 3) throw new Error('Escribe el aviso'); const e = enlace.value.trim(); if (e && !/^https:\/\/\S+$/.test(e)) throw new Error('El enlace tiene que empezar por https://');
          if (!await confirmBox('¿Enviar este aviso a todos?', `«${texto}» saldrá en la línea de arriba de todas las personas que usan LiveTok.`, 'Enviar')) return;
          avisos = await api('POST', '/api/anuncios', { texto, enlace: e, dias: Number(dias.value) }); t.value = enlace.value = ''; n.textContent = '0/160'; listaPanel(); turno = 0; siguiente(); arranca(); toast('Aviso enviado. Les llega en menos de 15 minutos.', 'ok');
        }) }, 'Enviar')), el('div', { id: 'avisosLista' }));
    listaPanel();
  }
  async function listaPanel() {
    const host = $('#avisosLista'); let falla = '';
    try { const r = await api('GET', '/api/anuncios'); avisos = Array.isArray(r) ? r : []; } catch (e) { falla = e.message; }
    host.replaceChildren(...(falla ? [el('p', { class: 'muted' }, falla)] : !avisos.length ? [el('p', { class: 'muted' }, 'No hay avisos activos.')] : avisos.map(a => el('div', { class: 'aviso-fila' }, el('div', {}, el('b', {}, a.texto), el('small', { class: 'muted' }, 'Hasta el ' + new Date(a.hasta).toLocaleString('es', { day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' }) + (a.enlace ? ' · ' + a.enlace : ''))),
      el('button', { class: 'btn tiny ghost', onclick: safe(async () => { avisos = await api('DELETE', '/api/anuncios/' + a.id); listaPanel(); siguiente(); toast('Aviso quitado', 'ok'); }) }, 'Quitar')))));
  }
  const antes = LTX.onView.panel; LTX.onView.panel = () => { antes?.(); pintaPanel(); };
})();
