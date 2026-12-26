// Catálogo de los modos de Minecraft de LiveTok (una sola fuente para el mod, el panel y los presets).
// Uso: node tools/modos.mjs   → public/modos.json · minecraft-mod/resources/modos.json · presets/modo-*.json
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');

// ---------- efectos comunes (sirven en todos los modos) ----------
// id: [nombre, cantidad por defecto, unidad, tipo] · tipo: x = estorba, a = ayuda, f = fiesta
const COM = {
  tnt: ['TNT', 1, 'n', 'x'], supertnt: ['Súper TNT', 6, 'potencia', 'x'], tntdebil: ['TNT floja', 3, 'n', 'x'], tntfalsa: ['TNT falsa', 3, 'n', 'x'],
  tntcohete: ['TNT cohete', 1, 'n', 'x'], tntpasos: ['TNT que te sigue', 6, 'n', 'x'], tntanillo: ['Anillo de TNT', 1, 'n', 'x'], megatnt: ['TNT gigante', 1, 'n', 'x'],
  bombardero: ['Bombardero', 1, 'pasadas', 'x'], meteorito: ['Meteorito', 1, 'n', 'x'], megameteorito: ['Meteorito gigante', 1, 'n', 'x'], cometas: ['Lluvia de cometas', 8, 's', 'x'],
  rayo: ['Rayo', 1, 'n', 'x'], zeus: ['Rayos de Zeus', 1, 'n', 'x'], nuke: ['Bomba nuclear', 1, 'n', 'x'], megacreeper: ['Creeper gigante', 1, 'n', 'x'],
  agujero: ['Agujero negro', 6, 's', 'x'], tornado: ['Tornado', 10, 's', 'x'], tsunami: ['Tsunami', 1, 'n', 'x'], terremoto: ['Terremoto', 8, 's', 'x'],
  tormenta: ['Tormenta', 12, 's', 'x'], volcan: ['Volcán', 8, 's', 'x'], ovni: ['Ovni', 10, 's', 'x'], laser: ['Láser orbital', 1, 'n', 'x'],
  lanzaestelar: ['Lanza estelar', 1, 'n', 'x'], fenix: ['Fénix', 1, 'n', 'x'], anillos: ['Anillos de gravedad', 1, 'n', 'x'], espadaestelar: ['Espada celestial', 1, 'n', 'x'],
  prisma: ['Prisma', 1, 'n', 'x'], supernova: ['Supernova', 1, 'n', 'x'], controlestelar: ['Ataque estelar al azar', 1, 'n', 'x'],
  gusano: ['Gusano gigante', 1, 'n', 'x'], tiburon: ['Tiburón', 1, 'n', 'x'], kraken: ['Kraken', 4, 'tentáculos', 'x'], dragon: ['Dragón', 1, 'n', 'x'],
  gato: ['Gato gigante', 8, 's', 'x'], pisoton: ['Pisotón', 3, 'n', 'x'], pala: ['Pala excavadora', 4, 'paladas', 'x'], prensa: ['Prensa', 1, 'golpes', 'x'],
  garra: ['Garra', 3, 'agarres', 'x'], bola: ['Bola de demolición', 4, 'golpes', 'x'], yunques: ['Lluvia de yunques', 6, 'n', 'x'], guante: ['Guante de boxeo', 1, 'n', 'x'],
  pelota: ['Pelota gigante', 1, 'n', 'x'], murcielago: ['Murciélago gigante', 1, 'n', 'x'], flechas: ['Lluvia de flechas', 8, 'n', 'x'], enderman: ['Enderman ladrón', 1, 'n', 'x'],
  prision: ['Prisión', 8, 's', 'x'], ciego: ['Ceguera', 6, 's', 'x'], oscuridad: ['Noche total', 10, 's', 'x'], mareo: ['Mareo', 8, 's', 'x'], lento: ['Lentitud', 8, 's', 'x'],
  congelar: ['Congelar', 4, 's', 'x'], calabaza: ['Calabaza en la cabeza', 8, 's', 'x'], telarana: ['Telarañas', 5, 'n', 'x'], empujon: ['Empujón', 1, 'n', 'x'], lanzar: ['Por los aires', 1, 'n', 'x'], cohete: ['Cohete', 1, 'n', 'x'],
  rapido: ['Velocidad', 10, 's', 'a'], salto: ['Súper salto', 10, 's', 'a'], luna: ['Gravedad lunar', 12, 's', 'a'], burbuja: ['Burbuja protectora', 15, 's', 'a'], curar: ['Curar', 1, 'n', 'a'],
  tiempo: ['Sumar segundos al final', 5, 's', 'x'], menostiempo: ['Quitar segundos al final', 5, 's', 'a'], victoria: ['Regalar una victoria', 1, 'n', 'a'], menosvictoria: ['Quitar una victoria', 1, 'n', 'x'],
  vida: ['Vida extra', 1, 'n', 'a'], menosvida: ['Quitar una vida', 1, 'n', 'x'], misterio: ['Caja misteriosa', 1, 'n', 'f'], misteriobueno: ['Sorpresa buena', 1, 'n', 'a'], misteriomalo: ['Sorpresa mala', 1, 'n', 'x'],
  fuegos: ['Fuegos artificiales', 3, 'n', 'f'], fiesta: ['Fiesta', 6, 's', 'f']
};
const AMB = { auto: 'El del modo', pradera: 'Pradera', bosque: 'Bosque', desierto: 'Desierto con pirámides', oceano: 'Océano', setas: 'Setas gigantes', mercado: 'Mercado', nieve: 'Montañas nevadas', nether: 'Nether', end: 'End', cyber: 'Ciudad de neón', estadio: 'Estadio', cerezos: 'Cerezos', cielo: 'Islas del cielo', nubes: 'Nubes lejanas', ninguno: 'Solo cielo' };
const MOBS = { zombie: 'Zombi', skeleton: 'Esqueleto', creeper: 'Creeper', spider: 'Araña', witch: 'Bruja', blaze: 'Blaze', ghast: 'Ghast', warden: 'Warden', wither: 'Wither', ravager: 'Devastador', piglin_brute: 'Piglin bruto', evoker: 'Invocador', bee: 'Abeja', phantom: 'Fantasma', iron_golem: 'Gólem' };

const modos = [];
/** ef: 'id:cantidad:Nombre:tipo' propios del modo · com: comunes recomendados · re: orden de regalos (de menos a más) */
function M(id, n, d, o) {
  const op = { meta: [10, 0, 999, 'Victorias para la meta'], tiempo: [10, 0, 600, 'Segundos que debes aguantar para ganar'], ...(o.op || {}) };
  modos.push({
    id, n, d, ic: o.ic, c: o.c, amb: o.amb || 'pradera', bioma: o.bio || 'PLAINS', hora: o.hora ?? 6000, op,
    t: { titulo: n, objetivo: o.obj, gana: o.gana || '¡GANASTE!', pierde: o.pierde || '¡OTRA VEZ!', cuenta: o.cuenta || '¡aguanta!', regalo: '{quien} ➜ {que}' },
    ef: (o.ef || []).map(e => { const [i, k, t, x] = e.split(':'); return [i, t, +k, x || 'x']; }), re: o.re
  });
}

M('caja', 'BedrockBox', 'Una caja de bedrock y tú en creativo: pon el bloque que quieras y cada fila se convierte en su mineral (hierro, oro, diamante y más arriba esmeralda y netherite). Ganas al completar la última capa, aunque quede algún hueco debajo, mientras el chat la revienta.', {
  ic: 'box', c: ['#5ef2ff', '#3b82ff'], amb: 'bosque', bio: 'JUNGLE', obj: 'Completa la última capa de la caja', gana: '¡CAJA LLENA!', cuenta: 'que no la rompan…',
  op: { ancho: [11, 3, 41, 'Ancho de la caja'], alto: [9, 1, 60, 'Alto de la caja'], pincel: [1, 1, 9, 'Bloques que pones de una vez (ancho)'] },
  ef: ['bloques:10:Bloques de regalo:a', 'llenar:1:Llenar filas:a', 'pincel:10:Pincel gigante:a', 'vaciar:1:Vaciar filas:x', 'reventar:1:Vaciar la caja entera:x', 'crecer:1:Caja más alta:x', 'encoger:1:Caja más baja:a'],
  re: ['tnt:1', 'bloques:20', 'tnt:3', 'tntfalsa:3', 'tntpasos:6', 'llenar:1', 'tnt:10', 'vaciar:1', 'megatnt:1', 'bola:4', 'garra:3', 'zeus:1', 'agujero:6', 'megacreeper:1', 'llenar:5', 'nuke:1', 'reventar:1'] });

M('arenero', 'Arenero', 'El chat te echa arena de colores encima. Vacía la plataforma con la pala y aguanta el reloj con todo limpio.', {
  ic: 'beach', c: ['#ffd84d', '#ff8a3d'], amb: 'desierto', bio: 'BEACH', obj: 'Quita toda la arena de la plataforma', gana: '¡TODO LIMPIO!', cuenta: 'que no caiga más arena…',
  op: { radio: [5, 2, 15, 'Tamaño de la plataforma'], filas: [4, 1, 30, 'Filas de arena al empezar'], pala: [1, 1, 5, 'Ancho de tu palada'] },
  ef: ['arena:10:Echar arena:x', 'fila:1:Fila entera de arena:x', 'quitarfila:1:Quitar filas:a', 'palagrande:10:Pala gigante:a', 'castillo:1:Castillo de arena:x', 'piramide:1:Pirámide de arena:x', 'reloj:10:Reloj de arena:x'],
  re: ['arena:10', 'arena:15', 'tnt:1', 'arena:30', 'fila:1', 'palagrande:10', 'pisoton:3', 'castillo:1', 'fila:3', 'quitarfila:3', 'gato:8', 'piramide:1', 'tiburon:1', 'fila:8', 'tsunami:1', 'gusano:1', 'fila:30'] });

M('supervivencia', 'Supervivencia', 'Tu mundo normal de Minecraft, sin cajas ni oleadas: juegas como siempre y lo que manda el chat aparece encima de ti o a uno o dos bloques. No pasa nada hasta que llega un regalo.', {
  ic: 'sword', c: ['#8dff6a', '#1fae5b'], amb: 'ninguno', bio: 'PLAINS', hora: -1, obj: 'Juega normal: el chat decide qué te cae', gana: '¡SOBREVIVISTE!', pierde: '¡HAS CAÍDO!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al cumplir el reto)'], reto: [3, 0, 3, 'Reto: 0 tiempo · 1 matar criaturas · 2 ovejas rojas · 3 libre, sin final'], minutos: [10, 1, 600, 'Minutos que debes aguantar'], bajas: [50, 1, 9999, 'Criaturas que debes matar'], ovejas: [10, 1, 500, 'Ovejas rojas que debes encontrar'], morir: [1, 0, 1, 'Puedes morir (1 sí · 0 no)'], guardar: [1, 0, 1, 'Conservas tus cosas al morir (1 sí · 0 no)'], romper: [1, 0, 1, 'Las explosiones rompen el mundo (1 sí · 0 no)'] },
  ef: ['encima:1:Criatura encima de ti:x', 'ejercito:5:Ejército de zombis:x', 'jefe:1:Jefe al azar:x', 'asalto:1:Asalto de saqueadores:x', 'tntpies:3:TNT en tus pies:x', 'cofre:1:Cofre de botín:a', 'supercofre:1:Súper cofre:a', 'caida:1:Caja del cielo:a', 'espada:1:Espada al azar:a', 'arco:1:Arco infinito:a', 'armadura:1:Pieza de armadura:a', 'herramientas:1:Herramientas de netherite:a', 'comida:10:Comida:a', 'perlas:16:Perlas de ender:a', 'totem:1:Tótem:a', 'manzana:1:Manzana encantada:a', 'perro:1:Perro guardián:a', 'abejas:6:Enjambre de abejas:x', 'foso:5:Foso:x', 'fosolava:1:Foso de lava:x', 'trampa:1:Trampa de telarañas:x', 'cubo:1:Salto con cubo de agua:x', 'portal:8:Portal del Nether:x', 'soltar:1:Perder el inventario:x'],
  re: ['zombie:1', 'comida:5', 'creeper:1', 'skeleton:2', 'cofre:1', 'ejercito:5', 'tntpies:3', 'telarana:5', 'supercofre:1', 'witch:2', 'abejas:8', 'meteorito:3', 'ravager:1', 'jefe:1', 'portal:8', 'warden:1', 'nuke:1'] });

M('caos', 'Caos', 'Tu mundo normal, pero cada pocos segundos una ruleta saca un desastre al azar, aunque nadie regale nada. Cada minuto que aguantas sube el nivel y los regalos aceleran la ruleta.', {
  ic: 'dice', c: ['#ff5edb', '#ff9d2e'], amb: 'ninguno', bio: 'PLAINS', hora: -1, obj: 'Aguanta un desastre tras otro', gana: '¡SOBREVIVISTE AL CAOS!', pierde: '¡EL CAOS GANA!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al cumplir el tiempo)'], cada: [25, 6, 300, 'Segundos entre desastres'], minutos: [10, 0, 600, 'Minutos que debes aguantar (0 = sin final)'], nivel: [1, 1, 10, 'Nivel al empezar'], morir: [1, 0, 1, 'Puedes morir (1 sí · 0 no)'], guardar: [1, 0, 1, 'Conservas tus cosas al morir (1 sí · 0 no)'], romper: [1, 0, 1, 'Las explosiones rompen el mundo (1 sí · 0 no)'] },
  ef: ['desastre:1:Desastre ahora mismo:x', 'prisa:20:Ruleta más rápida:x', 'calma:20:Parar la ruleta:a', 'doble:3:Desastres dobles:x', 'subirnivel:1:Subir de nivel:x', 'bajarnivel:1:Bajar de nivel:a', 'criaturas:5:Criaturas al azar:x'],
  re: ['criaturas:2', 'desastre:1', 'prisa:15', 'calma:15', 'criaturas:6', 'desastre:2', 'doble:2', 'subirnivel:1', 'prisa:40', 'desastre:3', 'bajarnivel:1', 'criaturas:15', 'calma:40', 'doble:5', 'desastre:5', 'subirnivel:3', 'desastre:10'] });

M('tntbox', 'TntBox', 'Un mundo entero de TNT hasta donde alcanza la vista. Si explota una sola, explota el mundo entero y la ronda vuelve a empezar sola. Esquiva y acaba con lo que manda el chat antes de que reviente.', {
  ic: 'bomb', c: ['#ff5a2e', '#ffd23f'], amb: 'ninguno', bio: 'BADLANDS', hora: 12300, obj: 'Que no explote ni una TNT', gana: '¡SIGUES EN PIE!', pierde: '¡BOOM!', cuenta: '¡aguanta!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al cumplir el tiempo)'], minutos: [5, 0, 120, 'Minutos que debes aguantar (0 = sin final)'], vidas: [3, 0, 50, 'Vidas: pierdes una al caer al vacío (0 = infinitas)'], capas: [12, 2, 40, 'Capas de TNT del suelo'], auto: [0, 0, 120, 'Peligro al azar cada… segundos (0 = solo los regalos)'] },
  ef: ['zombis:3:Zombis que empujan:x', 'bebes:3:Zombis bebé:x', 'vindicadores:2:Vindicadores:x', 'bestia:1:Bestia que embiste:x', 'arqueros:2:Arqueros de fuego:x', 'creepers:2:Creepers:x', 'cargado:1:Creeper cargado:x', 'ghasts:1:Ghast:x', 'megaghast:1:Ghast gigante:x', 'blazes:2:Blazes:x', 'breezes:1:Breeze que te lanza:x', 'fantasmas:3:Fantasmas:x', 'murcielagos:3:Murciélagos bomba:x', 'bombas:5:Bombas con aviso:x', 'meteoritos:3:Meteoritos:x', 'rayos:4:Rayos con aviso:x', 'mecha:1:Mecha encendida:x', 'reaccion:1:Reacción en cadena:x', 'anillo:1:Anillo de explosiones:x', 'hundir:1:El suelo se hunde:x', 'reparar:4:Reparar tu zona:a', 'isla:12:Isla de obsidiana:a', 'volar:8:Volar:a', 'limpiar:1:Eliminar criaturas:a'],
  re: ['zombis:1', 'bombas:3', 'bebes:3', 'creepers:1', 'rayos:4', 'reparar:4', 'ghasts:1', 'mecha:1', 'murcielagos:4', 'isla:15', 'cargado:1', 'bestia:1', 'anillo:1', 'reaccion:1', 'megaghast:1', 'megameteorito:1', 'nuke:1'] });

M('infinito', 'Bloque Infinito', 'Un solo bloque con miles de puntos de vida. Pícalo hasta dejarlo en cero y mantenlo ahí mientras el chat le devuelve vida.', {
  ic: 'infinity', c: ['#ffd34d', '#ff7a1a'], amb: 'pradera', bio: 'PLAINS', obj: 'Deja el bloque en 0 de vida', gana: '¡BLOQUE ROTO!', cuenta: 'que no recupere vida…',
  op: { vida: [200, 1, 100000, 'Vida del bloque'], radio: [7, 3, 15, 'Tamaño de la plataforma'], bloque: [0, 0, 5, 'Bloque: 0 oro · 1 diamante · 2 redstone · 3 obsidiana · 4 netherite · 5 esmeralda'] },
  ef: ['mas:25:Sumar vida:x', 'menos:25:Quitar vida:a', 'poner:500:Poner la vida en…:x', 'doble:1:Duplicar la vida:x', 'suelolava:8:Suelo de lava:x', 'zombi:1:Zombi:x', 'calabacin:1:Zombi con calabaza:x', 'critico:15:Golpes x5:a', 'escudo:8:Bloque blindado:x'],
  re: ['mas:10', 'menos:10', 'mas:50', 'zombi:1', 'mas:100', 'menos:100', 'suelolava:8', 'lento:15', 'mas:300', 'critico:15', 'escudo:10', 'mas:500', 'megacreeper:1', 'mas:1000', 'menos:1000', 'doble:1', 'mas:10000'] });

M('barberia', 'Barbería', 'Tienes una barbería de ovejas: cada cliente llega con un pedido (tinte, corte, leche, comida…). Atiéndelos a todos antes de que se acumulen.', {
  ic: 'scissors', c: ['#ff9ad5', '#8f7bff'], amb: 'mercado', bio: 'PLAINS', obj: 'Atiende a todos los clientes', gana: '¡CERRAMOS CAJA!', cuenta: 'que no entre nadie más…',
  op: { clientes: [4, 0, 60, 'Clientes al empezar'], maximo: [40, 5, 120, 'Clientes a la vez como máximo'] },
  ef: ['oveja:1:Oveja con pedido:x', 'corte:1:Oveja para esquilar:x', 'vaca:1:Vaca para ordeñar:x', 'enfermo:1:Zombi enfermo:x', 'creeperhambre:1:Creeper con hambre:x', 'wardenhambre:1:Warden con hambre:x', 'manada:8:Manada entera:x', 'revolver:1:Revolver el inventario:x', 'ayudante:5:Ayudante (atiende por ti):a', 'gatopequeno:1:Gato pequeño otra vez:x'],
  re: ['oveja:1', 'corte:1', 'vaca:1', 'oveja:3', 'enfermo:1', 'ayudante:3', 'creeperhambre:2', 'manada:8', 'revolver:1', 'ciego:6', 'tnt:5', 'manada:15', 'wardenhambre:1', 'ayudante:15', 'manada:30', 'tornado:10', 'manada:60'] });

M('escudo', 'Carrera del Escudo', 'Corre con tu escudo por un pasillo que cambia de paisaje. Bloquea, esquiva y llega a la meta… o bate tu récord de distancia en modo infinito.', {
  ic: 'runner', c: ['#7dd3ff', '#2f6bff'], amb: 'cielo', bio: 'FOREST', obj: 'Corre hasta la meta', gana: '¡META!', pierde: '¡TE ATRAPARON!',
  op: { tiempo: [0, 0, 60, 'Segundos que debes aguantar en la meta'], distancia: [150, 30, 2000, 'Bloques hasta la meta'], infinito: [0, 0, 1, 'Sin meta, solo récord (1 sí · 0 no)'], gigante: [0, 0, 1, 'Te persigue un zombi gigante (1 sí · 0 no)'], densidad: [3, 0, 10, 'Criaturas por tramo'] },
  ef: ['zombis:3:Zombis corriendo:x', 'piglins:2:Piglins:x', 'creepers:1:Creeper:x', 'toro:1:Devastador:x', 'slime:1:Slime gigante:x', 'magma:1:Magma gigante:x', 'muro:1:Muro de telarañas:x', 'minas:1:Campo de minas:x', 'laseres:3:Láseres de lava:x', 'wardens:1:Pasillo de wardens:x', 'flechazos:5:Flechas de frente:x', 'atras:10:Hacia atrás:x', 'cerdo:20:Cerdo veloz hacia delante:a', 'caballoatras:15:Caballo hacia atrás:x', 'botin:1:Cofre de botín:a', 'alargar:20:Meta más lejos:x', 'acortar:20:Meta más cerca:a'],
  re: ['zombis:1', 'flechazos:5', 'zombis:4', 'cerdo:15', 'muro:1', 'piglins:3', 'minas:1', 'caballoatras:15', 'toro:1', 'acortar:30', 'slime:2', 'laseres:4', 'wardens:1', 'magma:3', 'cerdo:60', 'dragon:1', 'atras:300'] });

M('cielo', 'Camino del Cielo', 'Un camino de un bloque de ancho sobre el vacío, del bloque dorado al rojo. Cada regalo lo alarga, lo tuerce o lo llena de trampas.', {
  ic: 'cloud', c: ['#9be8ff', '#ff7ac6'], amb: 'cielo', bio: 'CHERRY_GROVE', obj: 'Llega del bloque dorado al rojo', gana: '¡LLEGASTE!', cuenta: 'no te muevas de la meta…',
  op: { largo: [25, 5, 300, 'Largo del camino al empezar'], tramo: [1, 1, 10, 'Bloques por cada unidad de regalo'] },
  ef: ['recto:5:Más camino recto:x', 'derecha:5:Giro a la derecha:x', 'izquierda:5:Giro a la izquierda:x', 'puntos:4:Bloques sueltos:x', 'hueco:2:Huecos:x', 'hielo:8:Camino de hielo:x', 'almas:8:Arena de almas:x', 'tunel:10:Túnel:x', 'invisible:5:Bloques invisibles:x', 'barrotes:4:Barrotes:x', 'plataforma:1:Plataforma ancha:a', 'acortar:5:Acortar camino:a', 'control:1:Punto de control:a', 'dragonfuego:25:Dragón que quema el camino:x', 'rival:1:Rival de carreras:x', 'semaforo:15:Luz roja, luz verde:x', 'medusas:3:Medusas:x', 'arcoiris:15:Camino arcoíris:a', 'ghasts:1:Ghast:x', 'alinicio:1:Volver al inicio:x', 'alameta:1:Ir a la meta:a'],
  re: ['recto:3', 'derecha:5', 'puntos:3', 'izquierda:8', 'hielo:8', 'control:1', 'tnt:5', 'hueco:4', 'rival:1', 'arcoiris:20', 'invisible:6', 'semaforo:15', 'dragonfuego:25', 'medusas:5', 'alameta:1', 'ovni:10', 'alinicio:1'] });

M('torre', 'Defensa de la Torre', 'Las criaturas del chat siguen el camino hasta tu portal. Dispárales desde la torre: cada una que pasa añade dianas, y sin dianas ganas.', {
  ic: 'tower', c: ['#c07bff', '#5a3bff'], amb: 'bosque', bio: 'FOREST', obj: 'Defiende el portal y rompe todas las dianas', gana: '¡PORTAL A SALVO!', cuenta: 'que no pase ninguno…',
  op: { dianas: [10, 0, 500, 'Dianas al empezar'], mapa: [1, 1, 3, 'Mapa'], velocidad: [10, 3, 30, 'Velocidad de las criaturas'], limite: [0, 0, 10000, 'Pierdes al llegar a estas dianas (0 = nunca)'] },
  ef: ['zombi:1:Zombi:x', 'zombicuero:1:Zombi de cuero:x', 'zombihierro:1:Zombi de hierro:x', 'zombidiamante:1:Zombi de diamante:x', 'zombinetherite:1:Zombi de netherite:x', 'gigante:1:Zombi enorme:x', 'esqueletos:1:Esqueleto:x', 'piglin:1:Piglin:x', 'warden:1:Warden:x', 'devastador:1:Devastador:x', 'bruja:1:Bruja que te ciega:x', 'dianas:5:Más dianas:x', 'blindar:1:Mejorar armaduras:x', 'desblindar:1:Romper armaduras:a', 'congelarlos:6:Frenar criaturas:a', 'acelerarlos:6:Acelerar criaturas:x', 'superarco:10:Arco explosivo:a', 'nieve:1:Muñeco de nieve aliado:a', 'creeperaliado:1:Creeper aliado:a', 'matar:1:Eliminar a todos:a'],
  re: ['zombi:1', 'zombicuero:2', 'esqueletos:2', 'nieve:1', 'zombihierro:3', 'creeperaliado:1', 'dianas:10', 'superarco:12', 'zombidiamante:3', 'congelarlos:10', 'bruja:2', 'devastador:1', 'gigante:2', 'matar:1', 'warden:1', 'zombinetherite:10', 'dianas:200'] });

M('muro', 'Muro de Arena', 'Un túnel lleno de arena de colores. Cava de punta a punta mientras el chat añade filas, hormigón y olas.', {
  ic: 'bricks', c: ['#ff9f43', '#ff5e8a'], amb: 'desierto', bio: 'DESERT', obj: 'Cava todo el túnel', gana: '¡TÚNEL LIBRE!', cuenta: 'que no pongan más filas…',
  op: { ancho: [9, 3, 21, 'Ancho'], alto: [6, 3, 12, 'Alto'], filas: [10, 1, 60, 'Filas al empezar'], pala: [1, 1, 5, 'Ancho de tu palada'] },
  ef: ['fila:1:Fila de arena:x', 'arena:10:Arena suelta:x', 'hormigon:1:Fila de hormigón:x', 'quitarfila:2:Quitar filas:a', 'palagrande:8:Pala gigante:a', 'ola:1:Ola que endurece la arena:x', 'dragonfilas:6:Dragón que rompe filas:a', 'withers:5:Wither que añade bloques:x', 'alinicio:1:Volver al inicio:x'],
  re: ['arena:10', 'fila:1', 'palagrande:5', 'fila:2', 'tnt:3', 'quitarfila:3', 'ola:1', 'fila:6', 'withers:5', 'palagrande:20', 'hormigon:2', 'fila:10', 'dragonfilas:10', 'fila:15', 'quitarfila:20', 'withers:20', 'fila:40'] });

M('oneblock', 'Un Bloque', 'Empiezas con un solo bloque en el vacío. Rómpelo, consigue lana y madera, fabrica una cama y duerme para ganar.', {
  ic: 'block-grass', c: ['#8cff66', '#3cc7ff'], amb: 'nubes', bio: 'PLAINS', obj: 'Fabrica una cama y duerme en ella', gana: '¡A DORMIR!', pierde: '¡AL VACÍO!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al acostarse)'], suelto: [1, 0, 1, 'Los objetos van directos al inventario (1 sí · 0 no)'] },
  ef: ['cofre:1:Cofre de botín:a', 'bloques:10:Bloques de regalo:a', 'plataforma:9:Ampliar la plataforma:a', 'isla:1:Isla cercana:a', 'islaarana:1:Isla de la araña:x', 'estructura:1:Isla del reto:a', 'rodeartnt:1:Rodearte de TNT:x', 'alcentro:1:Volver al bloque:a', 'reinicio:1:Empezar de cero:x', 'zombi:1:Zombi:x', 'esqueleto:1:Esqueleto:x', 'aldeano:1:Aldeano:a', 'golem:1:Gólem:a'],
  re: ['zombi:1', 'bloques:8', 'esqueleto:1', 'plataforma:6', 'cofre:1', 'tnt:1', 'creeper:1', 'isla:1', 'witch:1', 'plataforma:30', 'rodeartnt:1', 'islaarana:1', 'cofre:3', 'warden:1', 'estructura:1', 'dragon:1', 'reinicio:1'] });

M('granja', 'Granja', 'Cultiva todo el campo mientras los animales del chat se lo comen. Tira bolas de nieve para hacer crecer las plantas y espantar a los animales.', {
  ic: 'cow', c: ['#ffe066', '#6ddf4b'], amb: 'pradera', bio: 'PLAINS', obj: 'Haz crecer todo el campo', gana: '¡COSECHA PERFECTA!', cuenta: 'que no se lo coman…',
  op: { radio: [8, 3, 18, 'Tamaño del campo'], cultivo: [0, 0, 3, 'Cultivo: 0 trigo · 1 zanahorias · 2 patatas · 3 remolacha'], alcance: [2, 1, 6, 'Alcance de cada bola de nieve'] },
  ef: ['oveja:1:Oveja:x', 'cerdo:1:Cerdo:x', 'vaca:1:Vaca (deja tierra):x', 'gallina:1:Gallina:x', 'zorro:1:Zorro:x', 'caballos:1:Manada de caballos:x', 'devastador:1:Devastador:x', 'slime:1:Slime:x', 'magma:1:Magma:x', 'aldeano:1:Aldeano que siembra:a', 'aldeanolisto:1:Aldeano veloz:a', 'lobo:1:Lobo guardián:a', 'llenar:1:Campo listo:a', 'vaciar:1:Arrasar el campo:x', 'dragonfuego:1:Dragón:x', 'withervuelo:1:Wither:x', 'telaranas:1:Fila de telarañas:x'],
  re: ['gallina:1', 'oveja:1', 'aldeano:1', 'cerdo:2', 'vaca:2', 'lobo:1', 'tnt:5', 'slime:1', 'aldeanolisto:3', 'caballos:1', 'rayo:5', 'magma:1', 'devastador:2', 'withervuelo:1', 'llenar:1', 'dragonfuego:1', 'vaciar:1'] });

M('casa', 'Construye la Casa', 'Levanta la casa pieza a pieza mientras el chat manda creepers, fuego y slimes que se la comen. Con la casa entera, aguanta el reloj.', {
  ic: 'house', c: ['#ffb36b', '#c9713d'], amb: 'pradera', bio: 'SAVANNA', obj: 'Termina la casa', gana: '¡CASA TERMINADA!', cuenta: 'que no la derriben…',
  op: { diseno: [1, 1, 4, 'Diseño: 1 cabaña · 2 castillo · 3 torre · 4 casa moderna'], manos: [1, 1, 10, 'Bloques que pones por clic'] },
  ef: ['construir:5:Construir bloques:a', 'creepers:1:Creepers:x', 'comeslime:1:Slime que come bloques:x', 'fuego:2:Fuego:x', 'manos:10:Manos rápidas:a', 'terminar:1:Terminar la casa:a', 'derribar:1:Derribar la casa:x'],
  re: ['construir:3', 'creepers:1', 'tnt:1', 'construir:10', 'comeslime:1', 'fuego:3', 'creepers:3', 'manos:15', 'rayo:3', 'comeslime:3', 'bola:4', 'construir:60', 'megacreeper:1', 'tornado:10', 'terminar:1', 'pisoton:4', 'derribar:1'] });

M('ovejas', 'Ovejas Fuera', 'Ovejas de colores con niveles avanzan hacia ti. Cada flechazo les quita un nivel: vacía el corral y aguanta.', {
  ic: 'sheep', c: ['#ff8fb8', '#8fe3ff'], amb: 'pradera', bio: 'MEADOW', obj: 'Que no quede ni una oveja', gana: '¡CORRAL VACÍO!', cuenta: 'que no entren más…',
  op: { tiempo: [15, 0, 600, 'Segundos sin ovejas para ganar'], filas: [11, 3, 25, 'Carriles'], largo: [22, 8, 60, 'Largo del corral'], inicio: [6, 0, 60, 'Ovejas al empezar'] },
  ef: ['oveja:1:Oveja (nivel al azar):x', 'blanca:3:Ovejas blancas (nivel 1):x', 'roja:1:Oveja roja (nivel 10):x', 'negra:1:Oveja negra (nivel 16):x', 'hilera:1:Hilera completa:x', 'subir:10:Subir de nivel:x', 'invocador:1:Invocador:x', 'disparos:5:Flechas de ayuda:a', 'fuera:1:Quitar todas:a', 'superarco:10:Flechas triples:a'],
  re: ['blanca:1', 'oveja:1', 'disparos:3', 'blanca:5', 'oveja:5', 'superarco:10', 'roja:1', 'hilera:1', 'disparos:20', 'subir:20', 'tnt:5', 'negra:2', 'invocador:1', 'hilera:4', 'fuera:1', 'negra:10', 'hilera:12'] });

M('parkour', 'Torre de Parkour', 'Una torre altísima con saltos en espiral. El chat te empuja, te sube o te baja. Llega arriba y aguanta.', {
  ic: 'tower', c: ['#b98cff', '#ff5ea8'], amb: 'pradera', bio: 'PLAINS', obj: 'Sube hasta lo más alto', gana: '¡EN LA CIMA!', cuenta: 'no te caigas…',
  op: { altura: [60, 9, 250, 'Altura de la torre'], bloque: [0, 0, 3, 'Estilo: 0 púrpura · 1 madera · 2 cuarzo · 3 neón'], dificil: [1, 0, 3, 'Dificultad de los saltos'] },
  ef: ['subir:10:Subir bloques:a', 'bajar:10:Bajar bloques:x', 'control:1:Punto de control:a', 'cima:1:A la cima:a', 'alsuelo:1:Al suelo:x', 'mastorre:10:Torre más alta:x', 'menostorre:10:Torre más baja:a'],
  re: ['empujon:1', 'subir:3', 'bajar:3', 'flechas:8', 'subir:10', 'bajar:10', 'tnt:2', 'guante:1', 'control:1', 'mastorre:15', 'bajar:25', 'subir:30', 'murcielago:1', 'tornado:10', 'cima:1', 'ovni:10', 'alsuelo:1'] });

M('pintura', 'Guerra de Pintura', 'La arena es roja y tú pintas de azul a bolazos de nieve. Cúbrela entera mientras el chat la repinta.', {
  ic: 'palette', c: ['#4f7bff', '#ff4f5e'], amb: 'oceano', bio: 'WARM_OCEAN', obj: 'Pinta toda la arena de azul', gana: '¡TODO AZUL!', cuenta: 'que no la repinten…',
  op: { radio: [12, 5, 30, 'Tamaño de la arena'], brocha: [1, 1, 5, 'Tamaño de cada bolazo'], colores: [0, 0, 4, 'Colores: 0 azul y rojo · 1 verde y morado · 2 blanco y negro · 3 rosa y cian · 4 oro y obsidiana'] },
  ef: ['flechasrojas:10:Flechas enemigas:x', 'flechasazules:10:Flechas aliadas:a', 'ghasts:3:4 ghasts:x', 'dragonpintor:1:Dragón pintor:x', 'magma:1:Magma con TNT:x', 'laserlava:10:Columnas de lava:x', 'laseragua:10:Columnas de agua:a', 'superbrocha:10:Brocha gigante:a', 'todoazul:1:Pintar todo:a', 'todorojo:1:Borrar todo:x'],
  re: ['tnt:1', 'flechasazules:10', 'flechasrojas:10', 'rayo:3', 'superbrocha:8', 'laserlava:4', 'laseragua:4', 'tnt:10', 'ghasts:3', 'laseragua:12', 'magma:2', 'laserlava:15', 'pisoton:4', 'dragonpintor:1', 'todoazul:1', 'nuke:1', 'todorojo:1'] });

M('rey', 'Rey de la Colina', 'Una escalinata enorme llena de zombis que te empujan. Ábrete paso hasta la cima y defiéndela.', {
  ic: 'crown', c: ['#ffcf3f', '#ff6a3d'], amb: 'desierto', bio: 'BADLANDS', obj: 'Conquista la cima', gana: '¡REY DE LA COLINA!', cuenta: 'defiende la cima…',
  op: { largo: [40, 12, 120, 'Largo de la colina'], ancho: [9, 5, 21, 'Ancho'], inicio: [8, 0, 60, 'Zombis al empezar'], estilo: [1, 1, 4, 'Estilo: 1 bambú · 2 carmesí · 3 piedra · 4 cuarzo'] },
  ef: ['zombi:1:Zombi:x', 'zombihierro:1:Zombi de hierro:x', 'zombioro:1:Zombi de oro:x', 'zombidiamante:1:Zombi de diamante:x', 'zombinetherite:1:Zombi de netherite con espada:x', 'espadachin:1:Zombi con espada:x', 'piglin:1:Piglin:x', 'barriles:3:Barriles rodando:x', 'limpiar:1:Barrer la colina:a', 'subir:10:Subir escalones:a', 'bajar:10:Bajar escalones:x', 'superespada:10:Súper empuje:a'],
  re: ['zombi:1', 'zombi:3', 'espadachin:1', 'superespada:8', 'zombihierro:3', 'tnt:2', 'barriles:3', 'subir:10', 'zombioro:4', 'limpiar:1', 'bajar:15', 'zombidiamante:4', 'pelota:3', 'zombinetherite:4', 'subir:60', 'tsunami:1', 'bajar:200'] });

M('acuatica', 'Carrera Acuática', 'Obstáculos giratorios, martillos y pasarelas sobre una piscina gigante. Si te mojas, repites el nivel.', {
  ic: 'wave', c: ['#3fd0ff', '#ff4d6d'], amb: 'estadio', bio: 'WARM_OCEAN', obj: 'Cruza la piscina sin caerte', gana: '¡RECORRIDO COMPLETO!', pierde: '¡AL AGUA!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al cruzar)'], niveles: [10, 1, 200, 'Niveles por partida'], largo: [48, 24, 120, 'Largo de cada nivel'], ancho: [9, 5, 17, 'Ancho'] },
  ef: ['saltarnivel:1:Saltar nivel:a', 'perdernivel:1:Volver un nivel:x', 'repetir:1:Repetir el nivel:x', 'control:1:Punto de control:a', 'acelerar:10:Obstáculos más rápidos:x', 'frenar:10:Obstáculos más lentos:a', 'lava:12:La piscina es lava:x'],
  re: ['empujon:1', 'control:1', 'guante:1', 'frenar:10', 'pelota:1', 'tnt:5', 'acelerar:10', 'saltarnivel:1', 'tiburon:1', 'repetir:1', 'murcielago:1', 'kraken:4', 'lava:12', 'tsunami:1', 'saltarnivel:5', 'agujero:6', 'perdernivel:5'] });

M('cuadros', 'Rompe Cuadros', 'Una galería con las paredes llenas de cuadros. Rómpelos todos mientras el chat vuelve a colgarlos.', {
  ic: 'frame', c: ['#ffc27a', '#e0567a'], amb: 'ninguno', bio: 'PLAINS', obj: 'Rompe todos los cuadros', gana: '¡GALERÍA VACÍA!', cuenta: 'que no cuelguen más…',
  op: { ancho: [22, 9, 60, 'Tamaño de la sala'], cuadros: [100, 5, 800, 'Cuadros al empezar'] },
  ef: ['colgar:10:Colgar cuadros:x', 'quitar:10:Quitar cuadros:a', 'gallina:5:Gallina que picotea cuadros:a', 'endermanrompe:10:Enderman que rompe cuadros:a', 'aldeano:5:Aldeano que cuelga cuadros:x', 'duro:101:Cuadro blindado (clics):x', 'caballo:5:Caballo que te empuja:x', 'lugar:1:Teletransporte al azar:x', 'mazo:10:Mazo gigante:a'],
  re: ['colgar:5', 'quitar:5', 'colgar:15', 'gallina:8', 'lanzar:2', 'aldeano:10', 'telarana:6', 'endermanrompe:20', 'caballo:5', 'mazo:12', 'colgar:60', 'duro:51', 'prision:10', 'duro:151', 'quitar:150', 'colgar:200', 'colgar:600'] });

M('caida', 'Caída Libre', 'Niveles de caída con obstáculos: esquívalos todos y aterriza en el agua para pasar al siguiente.', {
  ic: 'arrow-down', c: ['#ffdf5e', '#ff9d2e'], amb: 'ninguno', bio: 'DESERT', obj: 'Cae al agua sin tocar nada', gana: '¡FONDO SUPERADO!', pierde: '¡PLAF!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al llegar)'], niveles: [10, 1, 200, 'Niveles por partida'], radio: [7, 4, 15, 'Ancho del pozo'], fondo: [90, 40, 250, 'Profundidad'] },
  ef: ['saltarnivel:1:Saltar nivel:a', 'perdernivel:1:Volver un nivel:x', 'repetir:1:Volver arriba:x', 'caerapido:8:Caer más rápido:x', 'caerlento:8:Caer más lento:a', 'pista:10:Mostrar el camino:a', 'obstaculos:3:Más obstáculos:x'],
  re: ['empujon:1', 'caerlento:6', 'caerapido:6', 'obstaculos:3', 'pista:10', 'repetir:1', 'empujon:5', 'saltarnivel:1', 'perdernivel:1', 'mareo:10', 'obstaculos:10', 'saltarnivel:2', 'ciego:8', 'perdernivel:3', 'saltarnivel:5', 'tornado:10', 'perdernivel:20'] });

M('colores', 'Suelo de Colores', 'Sale un color: ponte encima antes de que el resto del suelo desaparezca. Cada ronda va más rápido.', {
  ic: 'dance', c: ['#ff4fd8', '#5effe0'], amb: 'cyber', bio: 'PLAINS', hora: 18000, obj: 'Písalo antes de que desaparezca', gana: '¡REY DE LA PISTA!', pierde: '¡SIN VIDAS!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana en la última ronda)'], rondas: [15, 1, 200, 'Rondas'], vidas: [3, 1, 50, 'Vidas'], ancho: [27, 9, 63, 'Tamaño de la pista'], casilla: [3, 1, 6, 'Tamaño de cada casilla'] },
  ef: ['isla:3:Isla dorada:a', 'pista:2:Pista de la próxima ronda:a', 'paracaidas:1:Paracaídas:a', 'saltarronda:1:Saltar ronda:a', 'masrondas:2:Más rondas:x', 'colorfalso:1:Color falso:x', 'barajarsuelo:1:Barajar el suelo:x', 'apagon:2:Apagón:x', 'cabras:1:Cabra que embiste:x', 'bailarin:5:Bailarín con tu nombre:f'],
  re: ['bailarin:3', 'cabras:1', 'colorfalso:1', 'pista:2', 'barajarsuelo:1', 'vida:1', 'tnt:3', 'isla:3', 'apagon:2', 'menosvida:1', 'cabras:4', 'saltarronda:3', 'masrondas:5', 'meteorito:4', 'vida:5', 'tornado:8', 'menosvida:3'] });

M('plataformas', 'Plataformas al Cielo', 'Una escalera de plataformas de colores hasta el sol. Cada regalo te lanza hacia delante o hacia atrás. Si caes al principio, tu gólem paga los golpes.', {
  ic: 'arrow-up', c: ['#ff5edb', '#ffd23f'], amb: 'cielo', bio: 'CHERRY_GROVE', obj: 'Llega a la última plataforma', gana: '¡TOCASTE EL SOL!', pierde: '¡CAYÓ TU GÓLEM!', cuenta: 'defiende la cima…',
  op: { total: [100, 10, 400, 'Plataformas'], golem: [100, 0, 5000, 'Vida del gólem (0 = sin gólem)'] },
  ef: ['fuegosadelante:5:Fuegos artificiales:a', 'delfines:10:Delfines:a', 'caballo:10:Caballo al galope:a', 'gallina:10:Gallina gigante:a', 'happyghast:6:Ghast feliz:a', 'elitros:10:Élitros:a', 'allays:4:Allays:a', 'murcielagoadelante:10:Murciélago:a', 'puente:5:Puente de escaleras:a', 'escudos:8:Escudo:a', 'flechazo:5:Flechazo:x', 'tridente:8:Tridente:x', 'martillo:10:Martillo:x', 'vientoatras:5:Viento:x', 'fantasma:8:Fantasma:x', 'yunque:10:Yunque:x', 'cadenas:12:Cadenas:x', 'roca:10:Roca gigante:x', 'caballoatras:15:Caballo hacia atrás:x', 'gallinaatras:15:Gallina hacia atrás:x', 'wardenboom:6:Grito del warden:x', 'withercalaveras:5:Calaveras de wither:x', 'horda:3:Horda de zombis:x', 'creepercarga:7:Creeper cargado:x', 'tntreto:10:TNT contra reloj:x', 'dragonataque:20:Ataque del dragón:x', 'abismo:30:Golpe del vacío:x', 'cima:1:A la cima:a', 'alinicio:1:Al principio:x'],
  re: ['fuegosadelante:1', 'flechazo:1', 'allays:3', 'horda:3', 'delfines:10', 'martillo:10', 'caballo:20', 'yunque:20', 'escudos:12', 'gallinaatras:25', 'elitros:35', 'tntreto:20', 'dragonataque:40', 'happyghast:50', 'cima:1', 'abismo:90', 'alinicio:1'] });

M('diamantes', 'Buscador de Diamantes', 'Pica en la mina hasta juntar los diamantes de la meta antes de que se acabe el tiempo.', {
  ic: 'gem', c: ['#6ff7ff', '#7a5cff'], amb: 'ninguno', bio: 'DRIPSTONE_CAVES', hora: 18000, obj: 'Junta los diamantes a tiempo', gana: '¡BOTÍN COMPLETO!', pierde: '¡SE ACABÓ EL TIEMPO!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al llegar a la meta)'], diamantes: [64, 1, 9999, 'Diamantes que necesitas'], reloj: [600, 0, 7200, 'Segundos para conseguirlo (0 = sin límite)'], mineral: [0, 0, 3, 'Mineral: 0 diamante · 1 esmeralda · 2 netherite · 3 oro'], radio: [12, 6, 24, 'Tamaño de la mina'] },
  ef: ['sumar:5:Regalar diamantes:a', 'restar:5:Robar diamantes:x', 'maspedido:10:Pedir más diamantes:x', 'menospedido:10:Pedir menos:a', 'veta:1:Veta de mineral:a', 'vetarapida:10:Veta que desaparece:a', 'picobueno:15:Pico turbo:a', 'derrumbe:1:Derrumbe:x', 'ladron:1:Ladrón de diamantes:x', 'masreloj:30:Más tiempo:a', 'menosreloj:30:Menos tiempo:x', 'acero:1:Perderlo todo:x'],
  re: ['maspedido:1', 'veta:1', 'restar:2', 'picobueno:15', 'maspedido:10', 'sumar:10', 'ladron:1', 'derrumbe:1', 'vetarapida:12', 'menosreloj:30', 'zombie:4', 'veta:5', 'maspedido:100', 'masreloj:120', 'sumar:100', 'warden:1', 'acero:1'] });

M('extremo', 'Parkour Extremo', 'Un parkour vertical que crece con los regalos: plataformas con esqueletos, lava, cactus, cadenas, trampillas y estalactitas.', {
  ic: 'runner', c: ['#ffd54a', '#4be3a0'], amb: 'cielo', bio: 'SAVANNA', obj: 'Llega a la meta de arriba', gana: '¡CONQUISTADO!', cuenta: 'mantente en la meta…',
  op: { saltos: [40, 5, 300, 'Saltos al empezar'], control: [10, 0, 100, 'Punto de control cada… (0 = nunca)'] },
  ef: ['esqueletos:1:Plataforma con esqueletos:x', 'lava:1:Plataforma con lava:x', 'escaleras:1:Escaleras de mano:x', 'valla:1:Vallas:x', 'cadena:1:Cadenas:x', 'trampilla:1:Trampillas:x', 'estalactita:1:Estalactitas:x', 'cactus:1:Cactus:x', 'normales:5:Saltos normales:x', 'trepar:5:Subir saltos:a', 'bajar:5:Bajar saltos:x', 'guardar:1:Guardar aquí:a', 'quitarsaltos:5:Quitar saltos:a', 'cima:1:A la meta:a'],
  re: ['normales:3', 'trepar:3', 'valla:2', 'bajar:3', 'lava:2', 'guardar:1', 'cadena:4', 'esqueletos:2', 'trepar:10', 'cactus:4', 'ciego:8', 'estalactita:6', 'bajar:20', 'normales:40', 'cima:1', 'agujero:6', 'normales:150'] });

M('rieles', 'Carrera en Rieles', 'Vas en una vagoneta a toda velocidad. Dispara a las criaturas que se cruzan en la vía antes de que te frenen.', {
  ic: 'train', c: ['#ff8a4d', '#ffd84d'], amb: 'desierto', bio: 'BADLANDS', obj: 'Llega al final de la vía', gana: '¡ÚLTIMA ESTACIÓN!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al llegar)'], largo: [300, 60, 2000, 'Largo de la vía'], velocidad: [8, 2, 30, 'Velocidad de la vagoneta'] },
  ef: ['zombis:1:Zombis en la vía:x', 'zombisarmados:1:Zombis con armadura:x', 'enderman:1:Enderman:x', 'piglins:1:Piglin bruto:x', 'devastador:1:Devastador:x', 'vindicadores:1:Vindicadores:x', 'withersqueletos:1:Esqueletos del wither:x', 'frenar:8:Frenar la vagoneta:x', 'turbo:8:Turbo:a', 'atras:20:Marcha atrás:x', 'adelante:20:Avanzar:a', 'masvia:50:Vía más larga:x', 'menosvia:50:Vía más corta:a', 'superarco:12:Ballesta explosiva:a'],
  re: ['zombis:1', 'zombis:3', 'turbo:6', 'frenar:6', 'zombisarmados:3', 'superarco:10', 'enderman:3', 'adelante:30', 'vindicadores:5', 'atras:40', 'piglins:4', 'withersqueletos:6', 'devastador:3', 'masvia:100', 'adelante:200', 'terremoto:8', 'atras:500'] });

M('estatua', 'Excava la Estatua', 'Vuela alrededor de una estatua gigante y destrúyela bloque a bloque. El chat le devuelve piezas por arriba.', {
  ic: 'pickaxe', c: ['#e8c77a', '#8a6cff'], amb: 'desierto', bio: 'DESERT', obj: 'No dejes ni un bloque', gana: '¡NI UN BLOQUE!', cuenta: 'que no pongan más…',
  op: { figura: [1, 1, 5, 'Figura: 1 faraón · 2 creeper · 3 corazón · 4 cráneo · 5 trofeo'], tamano: [1, 1, 3, 'Tamaño'], pico: [1, 1, 5, 'Ancho de tu golpe'] },
  ef: ['bloque:5:Echar bloques:x', 'obsidianas:3:Echar obsidiana:x', 'quitar:10:Quitar bloques de arriba:a', 'picogrande:10:Pico gigante:a', 'rellenar:1:Reconstruir la estatua:x', 'sinvolar:8:Sin volar:x'],
  re: ['bloque:3', 'tnt:1', 'bloque:15', 'quitar:20', 'lento:8', 'tnt:5', 'bloque:40', 'picogrande:10', 'obsidianas:8', 'supertnt:6', 'sinvolar:12', 'bola:4', 'bloque:150', 'garra:6', 'megameteorito:1', 'bloque:400', 'rellenar:1'] });

M('hielo', 'Arena Helada', 'Decenas de criaturas congeladas como estatuas. Cada golpe despierta a una: acaba con todas sin que te rodeen.', {
  ic: 'ice', c: ['#b7f3ff', '#4a8dff'], amb: 'nieve', bio: 'SNOWY_SLOPES', obj: 'Acaba con todas las estatuas', gana: '¡DESHIELO TOTAL!', pierde: '¡CONGELADO!', cuenta: 'que no lleguen más…',
  op: { ancho: [25, 11, 50, 'Tamaño de la arena'], inicio: [25, 0, 200, 'Zombis al empezar'], conservar: [1, 0, 1, 'Conservas tus objetos al morir (1 sí · 0 no)'] },
  ef: ['zombi:1:Zombi congelado:x', 'zombihierro:1:Zombi de hierro:x', 'zombidiamante:1:Zombi de diamante:x', 'zombinetherite:1:Zombi de netherite:x', 'witheresqueleto:1:Esqueleto del wither:x', 'creepers:1:Creeper:x', 'brujas:1:Bruja:x', 'jefezombi:1:Jefe zombi:x', 'despertar:5:Despertar estatuas:x', 'despertartodos:1:Despertar a todos:x', 'suelofuego:8:Suelo de fuego:x', 'cofre:1:Cofre:a', 'mejorar:1:Mejorar tu armadura:a', 'golem:1:Gólem aliado:a', 'espadanetherite:1:Equipo de netherite:a', 'matar:1:Romper todas:a'],
  re: ['zombi:1', 'zombi:5', 'cofre:1', 'despertar:5', 'mejorar:1', 'creepers:3', 'flechas:15', 'zombihierro:8', 'golem:1', 'brujas:3', 'suelofuego:10', 'espadanetherite:1', 'zombidiamante:10', 'jefezombi:1', 'matar:1', 'despertartodos:1', 'zombi:100'] });

M('borde', 'Borde Misterioso', 'Estás encerrado en un borde pequeño. Sigue las pistas de frío y caliente hasta la esmeralda escondida: cada una agranda tu mundo.', {
  ic: 'map', c: ['#5effa1', '#ffe45e'], amb: 'ninguno', bio: 'PLAINS', hora: -1, obj: 'Encuentra las esmeraldas escondidas', gana: '¡EXPLORADOR!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana con la última)'], tamano: [10, 4, 60, 'Tamaño del borde al empezar'], esmeraldas: [20, 1, 500, 'Esmeraldas que debes encontrar'], hondo: [3, 0, 12, 'Profundidad máxima de la esmeralda'] },
  ef: ['agrandar:1:Agrandar el borde:a', 'encoger:1:Encoger el borde:x', 'cambiar:1:Cambiar de sitio la esmeralda:x', 'rastro:8:Ver el rastro:a', 'mas:1:Esmeralda gratis:a', 'maspedido:5:Más esmeraldas:x', 'cofre:1:Cofre:a'],
  re: ['zombie:1', 'agrandar:1', 'creeper:1', 'rastro:8', 'encoger:1', 'cofre:1', 'tnt:3', 'cambiar:1', 'agrandar:5', 'encoger:5', 'witch:2', 'mas:1', 'maspedido:10', 'warden:1', 'mas:5', 'meteorito:6', 'maspedido:100'] });

M('escalera', 'Escalera Infinita', 'Trepa una escalera que sale de un foso y no se acaba nunca. El chat te tira flechas o te pone alas.', {
  ic: 'ladder', c: ['#ffca6b', '#a25bff'], amb: 'pradera', bio: 'PLAINS', obj: 'Trepa hasta arriba', gana: '¡LO MÁS ALTO!', cuenta: 'no te sueltes…',
  op: { altura: [150, 20, 300, 'Altura'] },
  ef: ['subir:10:Subir:a', 'bajar:10:Bajar:x', 'alas:20:Alas:a', 'flechaespectral:3:Flecha que te sube:a', 'flechazos:5:Flechas que te tiran:x', 'fantasma:1:Fantasma:x', 'zombi:1:Zombi trepador:x', 'romper:3:Romper peldaños:x', 'engrasar:6:Escalera engrasada:x', 'mastorre:20:Más alta:x', 'cima:1:A la cima:a', 'alsuelo:1:Al foso:x'],
  re: ['bajar:3', 'subir:3', 'flechazos:3', 'subir:10', 'bajar:15', 'zombi:1', 'alas:25', 'engrasar:6', 'romper:4', 'subir:50', 'fantasma:2', 'bajar:60', 'alas:80', 'mastorre:50', 'cima:1', 'dragon:1', 'alsuelo:1'] });

M('tiro', 'Galería de Tiro', 'Dianas en movimiento sobre cuatro estantes. La que se te escapa acaba en el almacén como calabaza o sandía: vacíalo todo.', {
  ic: 'target', c: ['#ff6b5e', '#ffd36b'], amb: 'desierto', bio: 'DESERT', obj: 'Dale a todas y vacía el almacén', gana: '¡PUNTERÍA PERFECTA!', cuenta: 'que no salgan más…',
  op: { inicio: [12, 0, 200, 'Dianas al empezar'], velocidad: [10, 3, 40, 'Velocidad de las dianas'], ancho: [17, 9, 31, 'Ancho'] },
  ef: ['dianas:3:Dianas:x', 'pequenas:3:Dianas pequeñas:x', 'calabazas:3:Calabazas al almacén:x', 'sandias:2:Sandías al almacén:x', 'zombicabeza:1:Diana zombi:x', 'esqueletocabeza:1:Diana esqueleto:x', 'muralla:1:Muralla en medio:x', 'acelerar:10:Dianas más rápidas:x', 'encogerlas:10:Encoger dianas:x', 'metralleta:15:Nieve infinita rápida:a', 'explosivas:10:Bolas explosivas:a', 'lepisma:5:Lepismas que limpian:a', 'guardian:3:Láser de guardián:a', 'limpiar:1:Vaciar todo:a'],
  re: ['dianas:2', 'calabazas:2', 'pequenas:3', 'metralleta:10', 'sandias:2', 'lepisma:4', 'dianas:12', 'acelerar:12', 'explosivas:12', 'zombicabeza:4', 'calabaza:8', 'guardian:8', 'muralla:2', 'sandias:15', 'limpiar:1', 'dianas:60', 'calabazas:80'] });

M('batalla', 'Campo de Batalla', 'Dos equipos, Desierto y Bosque, pelean en un estadio. El chat manda tropas a su bando: tú animas, ayudas y repartes.', {
  ic: 'swords', c: ['#ffc83d', '#3ddc6b'], amb: 'estadio', bio: 'FOREST', obj: 'El chat decide qué bando gana', gana: '¡VICTORIA!',
  op: { meta: [5, 0, 100, 'Rondas para ganar la guerra'], tiempo: [10, 0, 120, 'Segundos sin rivales para ganar la ronda'], tropas: [4, 0, 20, 'Tropas de cada bando al empezar'], maximo: [30, 5, 80, 'Tropas por bando como máximo'] },
  ef: ['desierto:1:Tropa del Desierto:f', 'bosque:1:Tropa del Bosque:f', 'jefedesierto:1:Jefe del Desierto:f', 'jefebosque:1:Jefe del Bosque:f', 'dragondesierto:1:Dragón contra el Bosque:x', 'dragonbosque:1:Dragón contra el Desierto:x', 'frenardesierto:10:Frenar al Desierto:x', 'frenarbosque:10:Frenar al Bosque:x', 'curardesierto:1:Curar al Desierto:a', 'curarbosque:1:Curar al Bosque:a', 'puntodesierto:1:Punto para el Desierto:f', 'puntobosque:1:Punto para el Bosque:f', 'abejas:5:Abejas:x', 'trampas:6:Suelo de magma y hielo:x', 'limpiar:1:Vaciar el campo:x'],
  re: ['desierto:1', 'bosque:1', 'desierto:3', 'bosque:3', 'curardesierto:1', 'curarbosque:1', 'desierto:8', 'bosque:8', 'jefedesierto:1', 'jefebosque:1', 'trampas:8', 'meteorito:5', 'dragondesierto:1', 'dragonbosque:1', 'puntodesierto:1', 'puntobosque:1', 'nuke:1'] });

M('vasijas', 'Arena de Vasijas', 'Cubre las paredes de vasijas mientras las criaturas del chat las rompen. Cuando no quede hueco, aguanta.', {
  ic: 'jar', c: ['#e2703a', '#ffd07a'], amb: 'desierto', bio: 'DESERT', obj: 'Llena las paredes de vasijas', gana: '¡COLECCIÓN COMPLETA!', cuenta: 'que no rompan ninguna…',
  op: { ancho: [17, 9, 25, 'Tamaño de la arena'], alto: [3, 1, 6, 'Filas de vasijas'], estilo: [1, 1, 4, 'Estilo: 1 ruinas · 2 arena · 3 océano · 4 nether'] },
  ef: ['poner:5:Poner vasijas:a', 'romper:5:Romper vasijas:x', 'zombis:1:Zombi rompevasijas:x', 'esqueletos:1:Esqueleto:x', 'creepers:1:Creeper:x', 'cabra:1:Cabra que derriba una columna:x', 'dragonfuego:6:Dragón de fuego:x', 'lobo:1:Lobo aliado:a', 'golem:1:Gólem aliado:a', 'sorpresa:1:Vasija sorpresa:f', 'llenar:1:Llenar todo:a', 'vaciar:1:Romper todo:x', 'inundar:8:Inundar:x'],
  re: ['romper:1', 'poner:3', 'zombis:1', 'poner:10', 'creepers:2', 'lobo:1', 'tnt:3', 'cabra:2', 'golem:1', 'esqueletos:4', 'inundar:8', 'poner:60', 'prision:12', 'dragonfuego:8', 'llenar:1', 'nuke:1', 'vaciar:1'] });

M('pvp', 'Arena de Combate', 'Cada regalo mete en la arena a un luchador con el nombre de quien lo envía. Gana los combates y llega a la meta de bajas.', {
  ic: 'sword', c: ['#ff4d4d', '#ffb03d'], amb: 'estadio', bio: 'BADLANDS', obj: 'Vence a los luchadores del chat', gana: '¡CAMPEÓN!', pierde: '¡K.O.!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al llegar a la meta)'], bajas: [20, 1, 5000, 'Luchadores que debes vencer'], vidas: [3, 0, 50, 'Vidas (0 = infinitas)'], ancho: [23, 13, 45, 'Tamaño de la arena'], inicio: [2, 0, 30, 'Luchadores al empezar'] },
  ef: ['luchador:1:Luchador:x', 'cuero:1:Luchador de cuero:x', 'hierro:1:Luchador de hierro:x', 'diamante:1:Luchador de diamante:x', 'netherite:1:Luchador de netherite:x', 'arquero:1:Arquero:x', 'campeon:1:Campeón gigante:x', 'mejorarme:1:Mejorar tu equipo:a', 'pociones:3:Pociones de vida:a', 'fuerza:10:Fuerza:a', 'maspedido:5:Más bajas en la meta:x', 'menospedido:5:Menos bajas en la meta:a', 'aliado:1:Aliado:a'],
  re: ['luchador:1', 'pociones:2', 'cuero:2', 'arquero:2', 'mejorarme:1', 'hierro:3', 'fuerza:12', 'diamante:2', 'aliado:2', 'maspedido:10', 'menosvida:1', 'diamante:6', 'campeon:1', 'netherite:4', 'vida:5', 'netherite:12', 'campeon:5'] });

M('carrera', 'Carrera del Diamante', 'Un túnel de capas cada vez más duras y un diamante gigante al final. Un rival cava por el túnel de al lado: el chat ayuda o sabotea.', {
  ic: 'diamond-block', c: ['#7dfcff', '#4dff9d'], amb: 'nieve', bio: 'FROZEN_PEAKS', obj: 'Llega al diamante antes que tu rival', gana: '¡DIAMANTE TUYO!', pierde: '¡GANÓ EL RIVAL!',
  op: { tiempo: [0, 0, 60, 'Segundos finales (0 = gana al tocar el diamante)'], largo: [40, 15, 200, 'Largo del túnel'], rival: [10, 0, 40, 'Velocidad del rival (0 = sin rival)'] },
  ef: ['capa:1:Añadir capas:x', 'capaobsidiana:1:Capa de obsidiana:x', 'quitarcapa:2:Quitar capas:a', 'turborival:10:Turbo para el rival:x', 'frenarrival:10:Frenar al rival:a', 'picobueno:15:Pico turbo:a', 'picomalo:10:Pico de madera:x', 'lava:1:Lava en el túnel:x', 'zombis:2:Zombis en el túnel:x', 'atras:5:Hacia atrás:x', 'rivalatras:5:Rival hacia atrás:a'],
  re: ['capa:1', 'quitarcapa:1', 'turborival:5', 'picobueno:10', 'capa:4', 'frenarrival:10', 'zombis:3', 'tnt:3', 'picomalo:12', 'quitarcapa:8', 'capaobsidiana:2', 'rivalatras:10', 'lava:3', 'atras:15', 'quitarcapa:60', 'turborival:40', 'capaobsidiana:15'] });

// ---------- salida ----------
const GIFTS = ['Rose', 'GG', 'TikTok', 'Heart', 'Finger Heart', 'Perfume', 'Doughnut', 'Paper Crane', 'Cap', 'Confetti', 'Sunglasses', 'Corgi', 'Money Gun', 'Swan', 'Galaxy', 'Fireworks', 'Lion'];
// Cómo se llaman en los títulos de las reglas (igual que en los demás presets).
const EN_ES = { Rose: 'Rosa', Heart: 'Corazón', 'Finger Heart': 'Corazón con los dedos', Doughnut: 'Dónut', 'Paper Crane': 'Grulla de papel', Cap: 'Gorra', Confetti: 'Confeti', Sunglasses: 'Gafas de sol', 'Money Gun': 'Pistola de dinero', Swan: 'Cisne', Galaxy: 'Galaxia', Fireworks: 'Fuegos artificiales', Lion: 'León' };
const nombre = (m, id) => (m.ef.find(e => e[0] === id) || [])[1] || (COM[id] || [])[0] || MOBS[id];
const UNI = { s: ' s' };
const que = (m, e) => { const [i, k] = e.split(':'); const c = COM[i], n = nombre(m, i); if (!n) throw new Error(`${m.id}: efecto sin nombre ${i}`); return c && c[2] === 's' ? `${n} (${k} s)` : +k > 1 ? `${n} ×${k}` : n; };
const S = f => ({ type: 'sound', file: f, volume: 0.8 });
const p = 'by={user} p={player}';
const regla = (name, trigger, text, snd, cmd, style, image, dur, extra) => ({ name, enabled: true, cooldown: 0, ...extra, trigger, actions: [S(snd), { type: 'alert', title: '{nick}', text, image, duration: dur, style }, { type: 'minecraft', command: cmd }] });
const tipo = (m, id) => (m.ef.find(e => e[0] === id) || [])[3] || (COM[id] || [])[3] || 'x';
const dir = path.join(root, 'presets');
for (const f of fs.readdirSync(dir)) if (/^modo-.*\.json$/.test(f)) fs.unlinkSync(path.join(dir, f));
const usados = {};
for (const m of modos) {
  if (m.re.length !== GIFTS.length) throw new Error(`${m.id}: ${m.re.length} regalos`);
  const buenos = m.re.filter(e => tipo(m, e.split(':')[0]) === 'a'), ayuda = buenos[0] || m.re[0], malo = m.re.find(e => tipo(m, e.split(':')[0]) !== 'a');
  const rules = m.re.map((e, i) => { const [id, k] = e.split(':'), a = tipo(m, id) === 'a', big = i >= 12;
    return regla(`${EN_ES[GIFTS[i]] || GIFTS[i]} → ${que(m, e)}`, { type: 'gift', gift: GIFTS[i] }, `envió {count}× {gift} → ${que(m, e)}`, a ? (big ? 'lt-epico.mp3' : 'lt-magia.mp3') : big ? 'lt-sirena.mp3' : 'lt-regalo.mp3', `lt e ${id} ${k} ${p}`, a ? 'follow' : big ? 'danger' : 'gift', 'gift', big ? 6 : 4, { perUnit: i < 5 }); });
  rules.push(regla(`Cada 100 likes → ${que(m, malo)}`, { type: 'like', likes: 100 }, `¡100 likes! → ${que(m, malo)}`, 'lt-likes.mp3', `lt e ${malo.replace(':', ' ')} ${p}`, 'info', '', 3));
  rules.push(regla(`Nuevo seguidor → ${que(m, ayuda)}`, { type: 'follow' }, `¡te sigue! → ${que(m, ayuda)}`, 'lt-follow.mp3', `lt e ${ayuda.replace(':', ' ')} ${p}`, 'follow', '', 4));
  const files = [...new Set(rules.flatMap(r => r.actions.filter(a => a.file).map(a => a.file)))];
  fs.writeFileSync(path.join(dir, `modo-${m.id}.json`), JSON.stringify({ name: m.n, game: 'Minecraft · Modos', icon: '⛏', description: m.d, requirements: 'Minecraft Java 26.3 con el servidor de LiveTok.', tags: ['minijuego', 'modo'], modo: m.id, setup: [`lt modo ${m.id} iniciar p={player}`], sounds: Object.fromEntries(files.map(f => [f, { 'lt-epico.mp3': 'epic', 'lt-magia.mp3': 'magic', 'lt-sirena.mp3': 'air raid siren', 'lt-regalo.mp3': 'cash register', 'lt-likes.mp3': 'applause', 'lt-follow.mp3': 'notification' }[f]])), rules }, null, 1));
}
const FU = { caja: 'piedra', caos: 'neon', tntbox: 'fuego', arenero: 'dulce', supervivencia: 'selva', infinito: 'end', barberia: 'dulce', escudo: 'selva', cielo: 'hielo', torre: 'fuego', muro: 'oro', oneblock: 'selva', granja: 'selva', casa: 'madera', ovejas: 'dulce', parkour: 'end', pintura: 'oceano', rey: 'oro', acuatica: 'oceano', cuadros: 'madera', caida: 'oro', colores: 'neon', plataformas: 'neon', diamantes: 'hielo', extremo: 'fuego', rieles: 'madera', estatua: 'oro', hielo: 'hielo', borde: 'selva', escalera: 'madera', tiro: 'fuego', batalla: 'piedra', vasijas: 'fuego', pvp: 'fuego', carrera: 'hielo' };
const GRUPOS = { construir: 'caja casa vasijas granja oneblock', romper: 'arenero infinito muro estatua diamantes cuadros hielo', correr: 'escudo cielo parkour rey acuatica caida plataformas extremo escalera carrera', luchar: 'supervivencia caos tntbox batalla pvp torre borde rieles', reflejos: 'barberia ovejas pintura colores tiro' };
for (const m of modos) { m.g = Object.keys(GRUPOS).find(g => GRUPOS[g].split(' ').includes(m.id)); if (!m.g) throw new Error('Sin grupo: ' + m.id); m.fu = FU[m.id]; if (!m.fu) throw new Error('Sin letra: ' + m.id); }
const out = JSON.stringify({ v: 1, comunes: COM, ambientes: AMB, mobs: MOBS, modos: modos.map(({ re, ...m }) => m) });
fs.writeFileSync(path.join(root, 'public', 'modos.json'), out);
fs.writeFileSync(path.join(root, 'minecraft-mod', 'resources', 'modos.json'), out);
console.log(`${modos.length} modos · ${Object.keys(COM).length} efectos comunes · ${modos.reduce((a, m) => a + m.ef.length, 0)} propios`);
