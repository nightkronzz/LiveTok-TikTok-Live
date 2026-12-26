<div align="center">

<img src="assets/banner.svg" alt="LiveTok — Tu TikTok LIVE, interactivo" width="100%">

<br>

[![Versión](https://img.shields.io/github/v/release/nightkronzz/LiveTok-TikTok-Live?label=versi%C3%B3n&color=a855f7&style=for-the-badge)](https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest)
[![Descargas](https://img.shields.io/github/downloads/nightkronzz/LiveTok-TikTok-Live/total?label=descargas&color=ec4899&style=for-the-badge)](https://github.com/nightkronzz/LiveTok-TikTok-Live/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-22d3ee?style=for-the-badge&logo=windows11&logoColor=white)](#requisitos)
[![Licencia](https://img.shields.io/badge/c%C3%B3digo%20abierto-AGPL--3.0-10b981?style=for-the-badge)](LICENSE)

**Los regalos, likes, seguidores y comandos del chat de tu directo de TikTok, Kick y Twitch se convierten en acciones:**
alertas animadas, overlays para OBS, modos de juego de Minecraft y Roblox, teclas en cualquier juego, voz, ruletas, puntos para tu comunidad y mucho más.

<br>

<a href="https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest/download/LiveTok-2.13.1-Instalador.exe"><img src="https://img.shields.io/badge/Descargar%20instalador-24%20MB-a855f7?style=for-the-badge&labelColor=2a1650" height="44" alt="Descargar instalador"></a>
&nbsp;
<a href="https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest/download/LiveTok-2.13.1-Portable.exe"><img src="https://img.shields.io/badge/Descargar%20portable-sin%20instalar-ec4899?style=for-the-badge&labelColor=3a1030" height="44" alt="Descargar portable"></a>

<sub>Gratis · Código abierto · Sin anuncios · Sin suscripciones · Cuenta opcional · Todo funciona en tu PC</sub>

</div>

---

- [Qué puede hacer](#qué-puede-hacer)
- [Instalación](#instalación) · [Primeros pasos](#primeros-pasos) · [Requisitos](#requisitos)
- [Minecraft](#minecraft) · [Roblox](#roblox) · [Otros presets](#otros-presets) · [Overlays](#overlays)
- [TikTok, Kick y Twitch a la vez](#tiktok-kick-y-twitch-a-la-vez) · [Presets de la comunidad](#presets-de-la-comunidad) · [Usarlo desde el móvil](#usarlo-desde-el-móvil) · [Usarlo desde otro PC](#usarlo-desde-otro-pc)
- [Privacidad y seguridad](#privacidad-y-seguridad) · [Preguntas frecuentes](#preguntas-frecuentes)
- [Compilar desde el código](#compilar-desde-el-código) · [Licencia](#licencia)

## Qué puede hacer

| | |
|---|---|
| **Reglas** | Cada regalo, like, seguidor, compartido, suscripción o comando del chat dispara las acciones que quieras, con esperas, probabilidad, límites por persona y coste en puntos. También al llegar a una cifra, al empezar o terminar el live y con una tecla. |
| **Regalos** | Catálogo completo de TikTok (más de 850, con imagen y precio) que se actualiza solo. |
| **Overlays** | Más de 60 para OBS y TikTok LIVE Studio, todos editables: textos, colores, letra, imágenes, animaciones y formato 16:9 o 9:16. |
| **Chat flotante** | Tu chat y tus regalos encima de cualquier juego, sin que se vea en el live, con el nivel de donador y el club de fans de cada persona. Silencia, bloquea y borra mensajes con un clic. |
| **Voz y chat** | Lee el chat en voz alta y eliges a quién se lee en cada plataforma. Comandos como `!puntos`, con su respuesta en pantalla, en voz alta o en el chat, y sonidos. |
| **Canciones** | Tu público pide música con `!cancion`, aunque la escriba mal. Suena en YouTube, gratis, o en Spotify Premium. |
| **Minecraft** | 35 modos de juego y más de 500 efectos con un solo mod. El servidor se crea desde la app. |
| **Chicas contra chicos** | Dos equipos se empujan la pantalla con comentarios, likes y regalos. Se abre con un botón y se captura en TikTok LIVE Studio u OBS. |
| **Roblox** | LiveTok Mundo: nueve juegos propios y 38 eventos que lanza tu directo. |
| **Cualquier juego** | Cada regalo pulsa la tecla o combinación que elijas. |
| **Comunidad** | Fidelidad (tiempo en tus lives, a cuántos viene cada persona y top 30), puntos, niveles, tienda, logros, rachas, clanes, ruleta, subasta, batalla por equipos, metas y retos. |
| **Juegos del chat** | Trivia, ahorcado y adivina el número: tu público responde escribiendo y gana puntos. |
| **Presets de la comunidad** | Copia reglas y diseños de otros streamers, dales like y comparte los tuyos con un código. |
| **Mis lives** | Cada directo queda guardado, comparado con los anteriores y con una imagen lista para TikTok. |
| **Luces de tu cuarto** | WLED, Philips Hue, Govee y LIFX cambian de color con los regalos y luego vuelven a como estaban. |
| **Control del live** | Una ventana pequeña en tu PC, o en tu móvil con un código: temporizador, juegos, acciones y quién entra, sin salir del juego. |
| **Conexiones** | OBS, Discord, Streamer.bot, Spotify, webhooks y una API de eventos por WebSocket. |

Está hecho en **Rust**: el programa usa unos 30 MB de memoria, sin contar la ventana, para que tu PC dedique la potencia al directo y al juego.

<div align="center">

<img src="assets/panel-inicio.png" alt="Panel principal de LiveTok" width="92%">

<img src="assets/panel-directo.png" alt="En directo" width="45%">&nbsp;&nbsp;<img src="assets/panel-reglas.png" alt="Reglas" width="45%">

<img src="assets/panel-overlays.png" alt="Overlays" width="45%">&nbsp;&nbsp;<img src="assets/panel-voz.png" alt="Voz del chat por plataforma" width="45%">

<img src="assets/overlay-alerta.png" alt="Alerta animada" width="55%">&nbsp;&nbsp;<img src="assets/overlay-ranking.png" alt="Ranking con podio" width="24%">

</div>

## Instalación

| Descarga | Para quién | Tamaño |
|---|---|---|
| **[LiveTok-2.13.1-Instalador.exe](https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest/download/LiveTok-2.13.1-Instalador.exe)** | La mayoría. Crea accesos directos y se actualiza solo. | ~24 MB |
| **[LiveTok-2.13.1-Portable.exe](https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest/download/LiveTok-2.13.1-Portable.exe)** | Un único archivo que se abre con doble clic, sin instalar nada. | ~44 MB |
| **[livetok-mc-2.2.1.jar](https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest/download/livetok-mc-2.2.1.jar)** | El mod de Minecraft suelto. LiveTok ya lo lleva dentro: solo hace falta si usas tu propio servidor de Fabric. | ~5 MB |

1. Descarga el instalador y ábrelo. No pide permisos de administrador.
2. Si Windows muestra **«Windows protegió su PC»**, pulsa **Más información → Ejecutar de todas formas**. Sale en los programas independientes que no pagan un certificado de firma.
3. A partir de ahí LiveTok te avisa cuando hay una versión nueva y la instala con un clic. Cada actualización va firmada y, si la firma no es válida, la rechaza.

## Primeros pasos

1. **Conecta tu directo.** En *Inicio* escribe tu usuario (sin contraseña) y pulsa **Conectar**. Tienes que estar en directo.
2. **Elige un preset.** En *Juegos → Listos para usar* pulsa **Usar** en el que te guste, por ejemplo *Alertas básicas*.
3. **Añade los overlays.** En *Overlays* copia la dirección y en OBS añade una **Fuente → Navegador** con ella. Solo se copia una vez.
4. **Pruébalo sin estar en directo.** El **Simulador** de *Inicio* envía regalos, seguidores y mensajes falsos.
5. **Crea tus reglas.** En *Acciones → Reglas*: cuándo (qué pasa en el directo) → hacer (qué hace LiveTok).

En *Ayuda* hay un tutorial, videos cortos y cientos de preguntas con buscador. Si cierras la ventana, LiveTok sigue en la bandeja del sistema, junto al reloj.

## Minecraft

<div align="center"><img src="assets/minecraft-modos.jpg" alt="Arenas de los modos de juego de Minecraft" width="92%"></div>

**Un solo mod** (Fabric, Minecraft Java 26.3) lleva los modos, los personajes 3D, las animaciones, los textos y los mundos. Va en el servidor y en tu juego.

1. En *Juegos → Minecraft → Mi servidor* pulsa **Crear servidor**. LiveTok descarga lo necesario, Java incluido, y comprueba cada archivo.
2. Acepta el EULA de Minecraft y pulsa **Iniciar**.
3. En *El mod en tu Minecraft* pulsa **Instalar** junto a la instalación con la que juegas. ¿Juegas en otro PC? Ahí mismo tienes la dirección para descargarlo desde él.

**¿Ya tienes un servidor, juegas con amigos o prefieres tu mundo de un jugador?** En *Mi servidor* elige **En otro servidor o en mi mundo**. Vale cualquier servidor de Fabric 26.3 que te deje subir un archivo a su carpeta `mods`. Los regalos pasan por tu propio Minecraft, así que no hay que abrir puertos, y eliges si le caen a ti, a todos o a uno al azar.
4. Entra en Multijugador con la dirección `localhost`, elige un modo y pulsa **Jugar**.

### Los 35 modos

| | |
|---|---|
| **Construir** | BedrockBox, Un Bloque, Granja, Construye la Casa, Arena de Vasijas |
| **Romper** | Arenero, Bloque Infinito, Muro de Arena, Rompe Cuadros, Buscador de Diamantes, Excava la Estatua, Arena Helada |
| **Sobrevivir y luchar** | Supervivencia, Caos, TntBox, Defensa de la Torre, Carrera en Rieles, Borde Misterioso, Campo de Batalla, Arena de Combate |
| **Saltar y correr** | Carrera del Escudo, Camino del Cielo, Torre de Parkour, Rey de la Colina, Carrera Acuática, Caída Libre, Plataformas al Cielo, Parkour Extremo, Escalera Infinita, Carrera del Diamante |
| **Puntería y reflejos** | Barbería, Ovejas Fuera, Guerra de Pintura, Suelo de Colores, Galería de Tiro |

- **Supervivencia** es tu mundo de siempre: no pasa nada solo, todo lo manda el chat. **Caos** es tu mundo con un desastre al azar cada pocos segundos. **TntBox** es un mundo entero de TNT: si explota una sola, explota todo y vuelves a empezar.
- Los modos con arena se juegan en un mundo aparte. Al salir recuperas tus objetos y tu sitio.
- En cada modo cambias los textos, la letra, los colores, el paisaje y las reglas, y pruebas cada efecto con un clic antes de ponerlo en un regalo.
- **Ataques estelares:** Lanza estelar, Fénix, Anillos de gravedad, Espada celestial, Prisma y Supernova. El cielo se vuelve espacio y la cámara rodea el ataque; mientras dura, el jugador está protegido.
- En **Mundo** puedes reiniciarlo (mapa nuevo, el mismo mapa limpio o con tu semilla), guardar copias y volver a ellas.

<div align="center"><img src="assets/minecraft-efectos.jpg" alt="Efectos del chat dentro de Minecraft" width="80%"></div>

<div align="center"><img src="assets/minecraft-estelares.jpg" alt="Los seis ataques estelares" width="80%"></div>

<details>
<summary><b>Comandos del mod</b></summary>

| Comando | Qué hace |
|---|---|
| `/lt lista` | Muestra los modos |
| `/lt bedrockbox 11 9` | Empieza BedrockBox con una caja de 11 de ancho y 9 de alto |
| `/lt tntbox iniciar` | Empieza TntBox. Vale igual con cualquier otro modo |
| `/lt reiniciar` · `/lt parar` | Otra ronda · terminar y volver a tu sitio |
| `/lt e meteorito 3` | Lanza un efecto (aquí, 3 meteoritos) |
| `/lt control` | Te da el control estelar: clic derecho lanza el ataque donde miras; agachado, cambia de ataque |
| `/lt cine on` · `off` · `siempre` | Cinemáticas de los ataques estelares: con descanso entre una y otra, ninguna o en todos |
| `/lt limpiar` | Quita restos de arenas antiguas cerca de ti |

En las reglas se usan igual, con el nombre de quien envía el regalo: `lt e tornado 8 by={user} p={player}`.
</details>

**Bedrock (PC, consola o móvil):** instala el complemento `LiveTok.mcpack` desde la misma pantalla, activa los trucos y escribe en el juego el comando `/connect` que te muestra la app. Trae minijuegos más sencillos.

## Roblox

<div align="center"><img src="assets/roblox-mundo.jpg" alt="Plaza de LiveTok Mundo en Roblox" width="80%"></div>

1. Inicia sesión en LiveTok (*Ajustes → Mi cuenta*) y abre **Roblox**.
2. Elige un juego: Torre, Rey de la Montaña, Isla de Desastres, Autopista, Rieles, Carrera al Cielo, Parkour, Bola Loca o Dominó.
3. Entra en **[LiveTok Mundo](https://www.roblox.com/games/131144050603817)**, acércate al portal, pega el código y pulsa **Conectar**.
4. Añade el preset de ese juego o crea tus reglas con la acción «Roblox».

El código solo sirve para recibir eventos: si alguien lo ve en tu directo, no puede enviarte nada.

## Otros presets

| Preset | Para | Qué hace |
|---|---|---|
| Alertas básicas | Cualquier directo | Alertas, efectos, agradecimientos por voz y `!tts` |
| Comunidad y puntos | Cualquier directo | Bono de bienvenida, puntos y comandos para el chat |
| Subathon / extensible | Cualquier directo | Cada seguidor, sub o regalo alarga el directo |
| Ruleta, jumpscares y escenas de OBS | Overlays y OBS | Ruleta en pantalla, sustos y cambios de escena |
| Teclado en cualquier juego | Juegos de PC | Cada regalo pulsa una tecla |
| GTA V con trainer / Chaos Mod | GTA V | Policía, explosiones, coches… |
| GTA V sin mods, Terraria y Valheim | Cada juego | Teclas ya puestas para cada regalo |
| Carreras, plataformas y terror | Juegos de PC | Teclas para cada tipo de juego |
| Luces del live | Luces inteligentes | Cambian de color con regalos y seguidores |
| Momentos del live | Cualquier directo | Celebra cifras, el inicio y el final |
| Teclado en Minecraft | Minecraft sin servidor | Saltar, soltar objeto, abrir el inventario… |

## Overlays

- **Alertas y acciones:** alertas, regalo a pantalla completa, avisos de seguidor, compartido y suscripción, menú y tablero de regalos, ruleta, interacciones.
- **Chat y eventos:** mensaje destacado, chat como el de TikTok (nivel de donador, club de fans, insignias, stickers, combo de cada regalo arriba, mensaje fijado y quién acaba de entrar abajo), feed, encuestas, emojis, likes, fuegos artificiales, nieve, compañeros, tarro de regalos.
- **Rankings:** top 30 de donadores y de tiempo en tus lives, de Top 1 a Top 20 en podio, lista, barras o rejilla, mejor regalo, mejor combo y últimos eventos.
- **Metas y barras:** barra de energía, metas, días del extensible, victorias y derrotas, temporizador de subathon, subasta, canciones, redes sociales, reloj, código QR, horario de lives, IP del servidor.
- **Juegos y cámara:** marcador PK, batalla de regalos, marcos de cámara y dock de eventos para OBS.
- **Para jugar con tu público:** jefe final que pierde vida con los regalos, mascota que crece, carrera de avatares, mapa por descubrir, guerra de clanes, retos, tienda y juegos del chat.
- **Pantallas completas:** «Empezamos pronto» con cuenta atrás, «Vuelvo enseguida», «Gracias por venir» y créditos finales con los nombres de quienes apoyaron.

Con **Editar** dejas cualquiera como quieras: solo texto, sin fondo, con borde, otra letra, otras imágenes… Los overlays se ajustan solos para verse enteros. En **Diseños de la comunidad** puedes usar el estilo que hizo otra persona.

Los cambios se ven **al momento** en OBS y LIVE Studio: la dirección es siempre la misma, aunque edites el diseño, desconectes el live o reinicies LiveTok. Si usas TikTok LIVE Studio, abre LiveTok antes que LIVE Studio: en *Overlays* puedes hacer que se abra solo al encender el PC.

## Presets de la comunidad

En *Juegos → De la comunidad* están las reglas y los diseños que comparten otras personas. Los más votados salen primero.

- **Míralo antes de copiarlo:** se enseña cada regla y lo que hace. **Usar** lo pone en un perfil nuevo; **Añadir a mi perfil** lo suma al que tienes.
- **Comparte lo tuyo** desde *Reglas → Compartir*: LiveTok te da un código para mandarlo a quien quieras o lo publica para todos.
- **Es seguro:** tus contraseñas, webhooks y enlaces nunca se incluyen, y de lo que copias se quita todo lo que pueda salir del juego o del directo.

Ver y copiar no necesita cuenta. Publicar y dar like, sí.

## Dinámicas para tu live

Todo está en *Comunidad → Dinámicas*, en cinco grupos.

| | |
|---|---|
| **Juegos del chat** | Trivia, ahorcado y adivina el número, con tus propias preguntas si quieres. |
| **Tienda de puntos** | Premios con precio que el chat canjea con `!comprar`. |
| **Retos** | «A las 5.000 monedas canto»: el overlay enseña cuánto falta. |
| **Reglas en cadena** | Rosa + GG + Perfume en un minuto lanzan algo especial. |
| **Logros, rachas y clanes** | Medallas, premio por venir varios lives seguidos y equipos con `!clan`. |
| **Barra de energía** | Se llena entre todos y al completarse lanza una fiesta. |
| **Bienvenida** | Saluda a tus mejores donadores cuando entran. |
| **Guardar el momento** | Con un regalo grande, OBS guarda el video de los últimos segundos. |
| **Cuando se va la gente** | Te avisa si bajan los espectadores y te propone qué hacer. |

**Pausar todo** (en *En directo*, en el móvil o con una tecla) detiene de golpe acciones, sonidos y voz. Toca el nombre de cualquier persona para ver su ficha: regalos, logros, clan y desde cuándo viene.

## TikTok, Kick y Twitch a la vez

| | Sin iniciar sesión | Con tu cuenta vinculada |
|---|---|---|
| **TikTok** | Regalos, likes, seguidores, compartidos, subs, chat, PK | Silenciar y bloquear desde su chat oficial |
| **Kick** | Chat, Kicks, subs, subs regaladas, host y recompensas del canal | Silenciar y bloquear desde su chat oficial, y contestar a los comandos en el chat |
| **Twitch** | Chat, bits, subs, subs regaladas y raids | Puntos del canal, seguidores, contestar a los comandos en el chat y silenciar, bloquear o borrar desde el chat flotante |

Las tres usan las mismas reglas, puntos y overlays. Los bits y los Kicks cuentan como monedas, y en cada regla eliges si vale para todas o solo para una.

## Chat flotante para moderar

En *En directo* pulsa **Abrir chat flotante**. Es una ventana que se queda encima del juego, no le quita el teclado y no sale en tu live.

- **Abajo, quién acaba de entrar**: una persona cada dos segundos, con su nivel de donador, su club y lo que LiveTok sabe de ella. **Arriba, los últimos regalos** con su combo.
- **Toca un mensaje** para silenciar (5 minutos, 1 hora o siempre), bloquear, borrarlo o que la voz no lo lea. Vale para el chat, la voz, los overlays y las reglas de LiveTok. Silenciar y bloquear se pueden deshacer.
- **Para que valga también en TikTok**, pulsa *Iniciar sesión en TikTok*. Se hace una sola vez, en la página de TikTok. Desde entonces su chat oficial aparece solo cuando empiezas live. Kick funciona igual.
- **En Twitch** basta con vincular tu cuenta en *Inicio*.
- `Ctrl+Alt+C` lo esconde y `Ctrl+Alt+X` deja pasar los clics al juego. Se pueden cambiar.

Funciona con juegos en ventana o en «ventana sin bordes». En pantalla completa exclusiva, Windows no deja poner nada delante.

## Canciones con YouTube, sin Premium

En *Sonido y chat → Canciones* elige **YouTube, gratis**. Se instala una vez una pequeña extensión en Chrome, Brave, Edge u Opera:

1. Pulsa **Guardar la extensión** y copia la ruta que aparece.
2. En el navegador abre `chrome://extensions` y enciende **Modo de desarrollador**.
3. Pulsa **Cargar descomprimida**, pega la ruta en la barra de arriba y acepta.

Las canciones suenan en una pestaña de YouTube normal, una detrás de otra. Sin YouTube Premium salen sus anuncios. El navegador tiene que estar en el mismo PC que LiveTok.

## Usarlo desde el móvil

Es el mismo panel que en el PC abre *En directo → Abrir control*. Pulsa **Usar el móvil**, actívalo y escanea el código con la cámara. Desde ahí pausas, inicias el temporizador y los juegos, lanzas acciones, sumas victorias o tiempo, enseñas un mensaje en pantalla y ves las donaciones. No se instala nada. El móvil y el PC tienen que estar en el mismo WiFi.

No enseñes el código en tu live: da acceso a tu LiveTok a quien esté en tu red. Si se vio, pulsa **Cambiar código**.

## Usarlo desde otro PC

Abre LiveTok en un segundo PC de tu red y activa **Ajustes → Usar LiveTok desde otro PC**. En el PC del juego descarga el **agente**, un archivo pequeño que pulsa las teclas y lee la voz allí. Todo va protegido con una clave de acceso.

## Privacidad y seguridad

- El panel y los overlays funcionan **en tu PC** (`localhost:8787`). Por defecto nadie más puede entrar.
- **Sin publicidad.** La línea de arriba solo enseña consejos y avisos del creador; los consejos se pueden ocultar. Compartir cómo usas LiveTok y aparecer en LIVES son opcionales: se preguntan al empezar y al decir que no se borra lo guardado.
- La **cuenta es opcional**. Si inicias sesión con Google, se guarda una copia de tus ajustes **sin contraseñas ni claves**. Se borra desde la app cuando quieras.
- **LiveTok nunca ve tus contraseñas.** Para conectar el live basta tu usuario. Si quieres moderar en TikTok, inicias sesión en la página de TikTok y esa sesión se queda en tu PC.
- Solo se conecta a internet para lo que usas: TikTok (con el servicio de firmas Euler Stream), Kick, Twitch, GitHub (actualizaciones), Supabase y Google (cuenta, Roblox, LIVES, presets de la comunidad y avisos), Web3Forms (comentarios), MyInstants (sonidos), Mojang, Fabric, Adoptium y Modrinth (Minecraft), Spotify, Deezer y Apple (para reconocer las canciones que piden) Discord si lo activas y tus webhooks. La música de YouTube la abre tu navegador.
- Descárgalo **solo desde este repositorio**. Las sumas de cada archivo están en [`SHA256SUMS.txt`](https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest/download/SHA256SUMS.txt); para comprobar tu descarga:

```powershell
Get-FileHash .\LiveTok-2.13.1-Instalador.exe -Algorithm SHA256
```

El detalle está en [SECURITY.md](SECURITY.md).

## Requisitos

- Windows 10 u 11 de 64 bits.
- Una cuenta que pueda hacer directos en TikTok, Kick o Twitch.
- Para Minecraft Java: la versión 26.3 con Fabric. Del servidor y de Java se encarga LiveTok.
- Para los overlays: OBS Studio, TikTok LIVE Studio o cualquier programa con fuentes de navegador.

## Preguntas frecuentes

<details><summary><b>¿Es gratis de verdad?</b></summary>

Sí. No hay versión de pago, anuncios ni límites, y puedes usarlo en directos monetizados.
</details>

<details><summary><b>No conecta con mi directo</b></summary>

Tienes que estar en directo en ese momento y escribir tu usuario sin @. Si TikTok limita las conexiones, espera unos minutos. Una clave gratuita de [Euler Stream](https://www.eulerstream.com) en *Ajustes* mejora la estabilidad.
</details>

<details><summary><b>Tenía un servidor de Minecraft con el plugin antiguo</b></summary>

En *Mi servidor* pulsa **Pasar mi servidor al mod**. LiveTok guarda una copia de tu mundo, cambia el servidor y conserva tu mundo y tus permisos.
</details>

<details><summary><b>¿Dónde están mis datos?</b></summary>

En `%APPDATA%\LiveTok\data`. En *Ajustes* puedes exportarlos e importarlos. Los tops y contadores del live también se guardan ahí: puedes cerrar LiveTok y seguir donde estabas.
</details>

<details><summary><b>Las teclas no funcionan en mi juego</b></summary>

El juego tiene que estar en primer plano. Si se ejecuta como administrador, LiveTok también tiene que hacerlo.
</details>

<details><summary><b>¿Puedo modificar LiveTok o publicar mi propia versión?</b></summary>

Sí, con la misma licencia y con el crédito **Creado por Nightkronz · TikTok [@nightkronzz](https://www.tiktok.com/@nightkronzz)** a la vista. Tiene que llevar otro nombre y otro logo. Las condiciones están en [CREDITOS.md](CREDITOS.md).
</details>

## Compilar desde el código

Hace falta Windows, [Rust](https://rustup.rs) (con las herramientas de C++ de Visual Studio), [Node.js](https://nodejs.org) 20 o posterior y un JDK 25 en `JAVA_HOME` (por ejemplo, [Eclipse Temurin](https://adoptium.net)).

```powershell
git clone https://github.com/nightkronzz/LiveTok-TikTok-Live.git
```

```powershell
cd LiveTok-TikTok-Live
```

```powershell
node minecraft-mod/construir.mjs
```

```powershell
cargo run --release --manifest-path rust/Cargo.toml
```

El primer paso crea el mod, que va dentro del programa. Si no quieres compilarlo, descarga `livetok-mc-2.2.1.jar` de [Releases](https://github.com/nightkronzz/LiveTok-TikTok-Live/releases/latest) y ponlo en `minecraft-mod/dist/`.

Cómo está organizado el proyecto, cómo pasar las pruebas y cómo proponer cambios: [CONTRIBUTING.md](CONTRIBUTING.md).

## Apoya LiveTok

Si te ayuda en tus directos, sígueme y menciona a [@nightkronzz](https://www.tiktok.com/@nightkronzz) en TikTok. También puedes apoyar su desarrollo en [Ko-fi](https://ko-fi.com/nightkronz) o en [GitHub Sponsors](https://github.com/sponsors/nightkronzz). Las ideas y los errores van en [Issues](https://github.com/nightkronzz/LiveTok-TikTok-Live/issues) o desde la app, en *Ajustes → Mi cuenta → Comentarios*.

## Licencia

© 2026 Nightkronz. LiveTok es software libre con licencia **[GNU AGPL 3.0](LICENSE)**: puedes usarlo, estudiarlo, modificarlo y compartirlo. Si publicas una versión tuya, tiene que llevar la misma licencia, ofrecer su código y cumplir los [créditos obligatorios](CREDITOS.md). El mod de Minecraft lleva además un [permiso para combinarlo con Minecraft y otros mods](minecraft-mod/PERMISO-ADICIONAL.md).

> [!IMPORTANT]
> Toda copia o versión modificada que se comparta tiene que mostrar en su pantalla principal **Creado por Nightkronz · TikTok [@nightkronzz](https://www.tiktok.com/@nightkronzz)**. No se puede quitar, tapar ni cambiar por otra cuenta, ni usar el nombre o el logo de LiveTok para otra versión. Quien no lo cumpla pierde el permiso para compartirla.

La conexión con TikTok LIVE está adaptada de [TikTok-Live-Connector](https://github.com/zerodytrash/TikTok-Live-Connector), de zerodytrash y colaboradores, también con licencia AGPL-3.0. El resto de componentes de terceros y sus licencias: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

LiveTok no está afiliado, patrocinado ni respaldado por TikTok, ByteDance, Kick, Twitch, Mojang, Microsoft ni Roblox Corporation. Sus marcas y logos son de sus respectivos dueños: los de TikTok, Kick y Twitch solo señalan cada conexión, no forman parte de la licencia AGPL-3.0 y no se pueden modificar.

<details>
<summary><b>English summary</b></summary>

**LiveTok** turns your TikTok, Kick and Twitch streams into an interactive show: gifts, likes, follows and chat commands trigger animated alerts, 60+ OBS overlays, 35 Minecraft game modes (one Fabric mod for Minecraft Java 26.3, server included), nine Roblox games, key presses in any game, text-to-speech, chat games, wheels, community points and presets, a phone remote and more. It runs locally on Windows 10/11 and is written in Rust.

Free and open source under the **GNU AGPL 3.0** with [required attribution](CREDITOS.md): any copy or modified version you share must visibly credit Nightkronz (TikTok @nightkronzz). The TikTok LIVE connection is adapted from TikTok-Live-Connector by zerodytrash and contributors. Build steps are in [CONTRIBUTING.md](CONTRIBUTING.md) (Spanish).
</details>

<div align="center">
<br>
<img src="assets/logo.png" width="64" alt="LiveTok">

<sub>Creado por <b>Nightkronz</b> · TikTok <a href="https://www.tiktok.com/@nightkronzz">@nightkronzz</a></sub>
</div>
