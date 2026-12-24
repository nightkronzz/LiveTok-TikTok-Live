# Seguridad

## Descargas oficiales
LiveTok solo se distribuye en **https://github.com/nightkronzz/LiveTok-TikTok-Live/releases**.
Cada versión publica sus sumas **SHA-256** (`SHA256SUMS.txt`). Como el código es abierto, puede haber versiones de otras personas: no están revisadas aquí y no reciben las actualizaciones oficiales.

## Actualizaciones firmadas
Desde la 1.2.0, LiveTok se actualiza solo. Cada actualización va **firmada digitalmente** por Nightkronz y el programa **comprueba la firma antes de instalar**: si el archivo no tiene una firma válida (por ejemplo, porque alguien lo modificó), lo rechaza y no instala nada. La clave privada de firma nunca se publica.

## Qué hace el programa
- Sirve el panel y los overlays solo en tu PC (`localhost:8787`). El acceso desde otros equipos está desactivado por defecto y, si lo activas, pide una clave.
- Sin publicidad: solo consejos y avisos del creador. Compartir cómo usas LiveTok y aparecer en LIVES son opcionales, se preguntan al empezar y al retirarlos se borra lo guardado. Tus datos están en `%APPDATA%\LiveTok\data`.
- **Cuenta opcional:** si inicias sesión con Google, se guarda en tu cuenta una copia de tus ajustes, **sin contraseñas ni claves** (la sesión del bot de TikTok, Euler Stream, OBS, RCON, Streamer.bot, Spotify y la clave de red local nunca salen de tu PC). El inicio de sesión se hace en tu navegador (LiveTok nunca ve tu contraseña), la sesión se guarda cifrada con Windows y, en la nube, cada usuario solo puede acceder a sus propios datos. Puedes borrar tus datos de la nube desde la app.
- La cuenta, la sincronización y las actualizaciones solo se pueden usar desde el propio PC, nunca desde otro equipo de la red.
- **Extensión de YouTube (opcional):** solo funciona en `youtube.com` y solo habla con el LiveTok de tu propio PC. Abre la canción, la pone, la pausa y avisa cuando acaba. No lee tu cuenta ni tu historial, no se salta anuncios y no envía nada a internet. LiveTok solo acepta esa extensión y solo desde el mismo PC.
- Para reconocer una canción se envía su nombre a los buscadores públicos de Deezer y Apple, sin decir quién la pidió.
- **Chat oficial de TikTok, Kick y Twitch (opcional):** se abre la página de la plataforma en una ventana aparte, sin ningún permiso sobre LiveTok ni sobre tu PC. Inicias sesión ahí, y la sesión se queda en tu PC: no se copia en la nube ni se envía a nadie. LiveTok solo mira si hay una sesión de TikTok iniciada, para saber qué botón enseñar, y no lee lo que haces en esa ventana. Se cierra desde *En directo → Cerrar sesión*.
- **Moderar en Twitch (opcional):** al vincular tu cuenta se piden permisos para silenciar, bloquear y borrar mensajes. Solo se usan cuando tú lo pulsas.
- El chat flotante solo se abre y se mueve desde el propio PC.
- **Panel del móvil (opcional):** usa el mismo acceso desde la red local. Está apagado hasta que lo activas, solo funciona dentro de tu WiFi y pide la clave que lleva el código QR. Esa clave da el mismo acceso que usar LiveTok desde otro PC, así que no enseñes el código en tu live. «Cambiar código» invalida el anterior.
- **Presets y diseños de otras personas:** un código solo contiene datos, nunca programas. Al crearlo y también al abrirlo, LiveTok deja únicamente los campos conocidos y quita webhooks, Streamer.bot, OBS, enlaces, imágenes de internet, atajos con Ctrl o Alt y los comandos de Minecraft que administran el servidor. Antes de copiarlo se enseña todo lo que hace.
- **Aviso en Discord (opcional):** el webhook se queda en tu PC y solo se aceptan direcciones de Discord.
- LiveTok nunca ve tu contraseña de TikTok ni la de Google.

## Avisar de un problema de seguridad
Si encuentras una vulnerabilidad, **no abras un issue público**: escribe desde la app, en *Ajustes → Mi cuenta → Comentarios*, y deja un correo si quieres respuesta. Gracias por ayudar a mantener LiveTok seguro.
