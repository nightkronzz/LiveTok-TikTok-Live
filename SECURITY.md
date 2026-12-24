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
- Nunca pide la contraseña de TikTok ni la de Google.

## Avisar de un problema de seguridad
Si encuentras una vulnerabilidad, **no abras un issue público**: escribe desde la app, en *Ajustes → Mi cuenta → Comentarios*, y deja un correo si quieres respuesta. Gracias por ayudar a mantener LiveTok seguro.
