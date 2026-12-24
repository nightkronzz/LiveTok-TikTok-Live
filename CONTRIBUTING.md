# Cómo participar

Las ideas y los errores van en [Issues](https://github.com/nightkronzz/LiveTok-TikTok-Live/issues). Para un error, di qué hiciste, qué esperabas y qué pasó, con tu versión de LiveTok. Los fallos de seguridad van en privado: mira [SECURITY.md](SECURITY.md).

## El proyecto

| Carpeta | Qué hay |
|---|---|
| `rust/` | El programa: conexión con las plataformas, reglas, servidor local y ventana (Rust y Tauri). |
| `public/` | El panel y los overlays (HTML, CSS y JavaScript, sin compilar). |
| `presets/` | Los presets incluidos. Los `modo-*.json` los crea `tools/modos.mjs`. |
| `recursos/` | Catálogo de regalos, agente para el otro PC y complemento de Bedrock. |
| `minecraft-mod/` | El mod de Minecraft (Java 25, Fabric). |
| `roblox/` | LiveTok Mundo (Luau) y sus modelos. |
| `supabase/` | Las tablas y funciones de la nube: ajustes, Roblox, LIVES, avisos y presets de la comunidad. |
| `tools/` | Generadores y script de publicación. |

## Preparar el PC

- Windows 10 u 11, [Rust](https://rustup.rs) estable con las herramientas de C++ de Visual Studio y [Node.js](https://nodejs.org) 20 o posterior.
- Para el mod: un JDK 25 en `JAVA_HOME`. La primera vez descarga Minecraft, sus bibliotecas y Fabric de sus páginas oficiales a `minecraft-mod/.cache` y comprueba cada archivo.

## Compilar y probar

El mod va dentro del programa, así que se hace primero:

```powershell
node minecraft-mod/construir.mjs
```

Abrir el programa mientras trabajas. Con `prueba` usa el puerto 8797 y puede convivir con tu LiveTok:

```powershell
cargo run --manifest-path rust/Cargo.toml --features prueba
```

Así el panel y los overlays se leen de `public/`: guarda, recarga la página y ya ves el cambio. Para no tocar tus ajustes, pon otra carpeta de datos en la variable `LIVETOK_DATA`.

Pasar las pruebas:

```powershell
cargo test --manifest-path rust/Cargo.toml --features prueba
```

Crear el instalador:

```powershell
cd rust; npm ci; npm run build
```

## Archivos que se generan

No los edites a mano: cambia su origen y vuelve a crearlos.

| Orden | Crea |
|---|---|
| `node tools/modos.mjs` | `public/modos.json`, `minecraft-mod/resources/modos.json` y `presets/modo-*.json` |
| `node tools/letras.mjs` | Las letras 3D de los títulos, para el mod y el panel |
| `node minecraft-mod/herramientas/modelos.mjs` | Los modelos 3D del mod |
| `node minecraft-mod/herramientas/datos.mjs` | Los mundos y biomas del mod |
| `node tools/bedrock.mjs` | `recursos/LiveTok.mcpack` |
| `node tools/regalos.mjs` | `recursos/gifts-catalog.json` |
| `node tools/avisos.mjs` | `THIRD-PARTY-NOTICES.md` |
| `node roblox/construir.mjs` | `roblox/dist/LiveTok-Mundo.rbxlx`, para abrirlo en Roblox Studio |

## Tu propia versión

La licencia te deja publicarla si cumples los [créditos obligatorios](CREDITOS.md): **Creado por Nightkronz · TikTok @nightkronzz** tiene que seguir a la vista en la pantalla principal, y tu versión tiene que decir que está modificada. Cambia antes estas cosas, que son de la versión oficial:

- El nombre, el icono y `identifier` en `rust/tauri.conf.json`, y ahí mismo la dirección y la clave pública de las actualizaciones.
- El proyecto de Supabase y la clave de Web3Forms en `rust/src/cloud.rs`, y los de `roblox/src/ServerScriptService/Puente.luau`. Las tablas están en `supabase/`.

## Enviar un cambio

1. Haz un *fork*, crea una rama y manda un *pull request* que explique qué cambia y cómo lo probaste.
2. Un cambio por petición. Los textos de la app van en español, cortos y claros.
3. Nada de música, logotipos, personajes ni archivos de otros sin permiso para usarlos aquí.
4. Ninguna clave, contraseña ni dato personal.

Tu aportación se publica con la misma licencia del proyecto, [AGPL-3.0](LICENSE), con sus [créditos obligatorios](CREDITOS.md).
