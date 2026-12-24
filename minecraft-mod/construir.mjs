// Construye el mod:  node minecraft-mod/construir.mjs   →   minecraft-mod/dist/livetok-mc-<versión>.jar
//
// Necesita un JDK 25 (el de JAVA_HOME o el «java» del PATH). La primera vez descarga Minecraft, sus bibliotecas y
// Fabric desde sus páginas oficiales a minecraft-mod/.cache y comprueba la suma de cada archivo.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const CACHE = path.join(AQUI, '.cache');
const LIBS = path.join(CACHE, 'bibliotecas');
const OBRA = path.join(CACHE, 'obra');
const json = (p) => JSON.parse(fs.readFileSync(path.join(AQUI, p), 'utf8'));
const VERSION = json('resources/fabric.mod.json').version;
const SERVIDOR = json('servidor.json');
const FABRIC_API = json('fabric-api.json');

// ---------- Java ----------
const JAVA = process.env.JAVA_HOME ? path.join(process.env.JAVA_HOME, 'bin', 'java') : 'java';
function java(...args) {
  try {
    return execFileSync(JAVA, args, { encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'pipe'] });
  } catch (e) {
    console.error(((e.stdout || '') + (e.stderr || '')).trim() || e.message);
    process.exit(1);
  }
}
if (!java('--list-modules').includes('jdk.compiler@' + SERVIDOR.java)) {
  console.error(`Hace falta un JDK ${SERVIDOR.java} completo. Instálalo (por ejemplo, Eclipse Temurin) y pon su carpeta en JAVA_HOME.`);
  process.exit(1);
}

// ---------- descargas ----------
const suma = (tipo, datos) => createHash(tipo).update(datos).digest('hex');
/** Deja el archivo en la caché. `sumas` lleva sha1 o sha256: si no coincide, no se usa. */
async function trae(url, destino, sumas) {
  const [tipo, esperada] = sumas.sha256 ? ['sha256', sumas.sha256] : ['sha1', sumas.sha1];
  if (fs.existsSync(destino) && suma(tipo, fs.readFileSync(destino)) === esperada) return destino;
  const r = await fetch(url);
  if (!r.ok) throw new Error(`HTTP ${r.status} en ${url}`);
  const datos = Buffer.from(await r.arrayBuffer());
  if (suma(tipo, datos) !== esperada) throw new Error(`La suma de ${url} no coincide`);
  fs.mkdirSync(path.dirname(destino), { recursive: true });
  fs.writeFileSync(destino, datos);
  console.log('descargado', path.basename(destino));
  return destino;
}
/** Ficha oficial de esta versión de Minecraft: dónde está el juego y qué bibliotecas usa. */
async function fichaMinecraft() {
  const guardada = path.join(CACHE, `minecraft-${SERVIDOR.minecraft}.json`);
  if (fs.existsSync(guardada)) return JSON.parse(fs.readFileSync(guardada, 'utf8'));
  const lista = await (await fetch('https://piston-meta.mojang.com/mc/game/version_manifest_v2.json')).json();
  const v = lista.versions.find((x) => x.id === SERVIDOR.minecraft);
  if (!v) throw new Error('Mojang no tiene la versión ' + SERVIDOR.minecraft);
  await trae(v.url, guardada, { sha1: v.sha1 });
  return JSON.parse(fs.readFileSync(guardada, 'utf8'));
}
const ficha = await fichaMinecraft();
const juego = await trae(ficha.downloads.client.url, path.join(CACHE, `minecraft-${SERVIDOR.minecraft}.jar`), ficha.downloads.client);
const fabricApi = await trae(FABRIC_API.url, path.join(CACHE, 'fabric-api.jar'), FABRIC_API);
const pedidos = [
  ...ficha.libraries.filter((l) => l.downloads?.artifact && !l.rules && !/natives-/.test(l.name)).map((l) => [l.downloads.artifact.url, path.join(LIBS, path.basename(l.downloads.artifact.path)), l.downloads.artifact]),
  ...SERVIDOR.piezas.filter((p) => !p.archivo.startsWith('servidor-')).map((p) => [p.url, path.join(LIBS, p.archivo), p]),
];
const libs = [];
for (let i = 0; i < pedidos.length; i += 8) libs.push(...await Promise.all(pedidos.slice(i, i + 8).map((p) => trae(...p))));

// ---------- Fabric API trae sus módulos dentro ----------
function* contenido(zip) {
  const b = fs.readFileSync(zip);
  let fin = b.length - 22;
  while (b.readUInt32LE(fin) !== 0x06054b50) fin--;
  let p = b.readUInt32LE(fin + 16);
  for (let n = b.readUInt16LE(fin + 10); n > 0; n--) {
    const metodo = b.readUInt16LE(p + 10), largo = b.readUInt32LE(p + 20), nombre = b.readUInt16LE(p + 28), local = b.readUInt32LE(p + 42);
    const datos = local + 30 + b.readUInt16LE(local + 26) + b.readUInt16LE(local + 28), z = b.subarray(datos, datos + largo);
    yield [b.toString('utf8', p + 46, p + 46 + nombre), metodo ? zlib.inflateRawSync(z) : z];
    p += 46 + nombre + b.readUInt16LE(p + 30) + b.readUInt16LE(p + 32);
  }
}
const API = path.join(CACHE, 'fabric-api');
fs.rmSync(API, { recursive: true, force: true });
fs.mkdirSync(API, { recursive: true });
for (const [nombre, datos] of contenido(fabricApi)) if (nombre.endsWith('.jar')) fs.writeFileSync(path.join(API, path.basename(nombre)), datos);
const modulos = fs.readdirSync(API).map((f) => path.join(API, f));

// ---------- 1. El juego con los accesos que necesita el mod ----------
fs.mkdirSync(OBRA, { recursive: true });
const asm = libs.filter((x) => /[\\/]asm-[\d.]*\.jar$/.test(x)).join(path.delimiter);
const herramienta = (n) => path.join(AQUI, 'herramientas', n);
const accesos = path.join(AQUI, 'resources/livetok.accesswidener');
java('-cp', asm, herramienta('Accesos.java'), herramienta('accesos.txt'), juego, accesos);
const clave = suma('sha1', Buffer.concat([fs.readFileSync(accesos), fs.readFileSync(herramienta('Ensancha.java'))])).slice(0, 12);
const abierto = path.join(OBRA, `juego-${clave}.jar`);
if (!fs.existsSync(abierto)) {
  for (const f of fs.readdirSync(OBRA)) if (f.startsWith('juego-')) fs.rmSync(path.join(OBRA, f));
  java('-cp', asm, herramienta('Ensancha.java'), accesos, juego, abierto);
}

// ---------- 2. Compilar ----------
const lista = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? lista(path.join(d, e.name)) : [path.join(d, e.name)]));
const paquete = path.join(OBRA, 'paquete');
fs.rmSync(paquete, { recursive: true, force: true });
const fuentes = lista(path.join(AQUI, 'src')).filter((x) => x.endsWith('.java')).sort();
const opciones = ['-encoding', 'UTF-8', '-proc:none', '-nowarn', '-g', '-Xlint:none', '--release', String(SERVIDOR.java), '-d', paquete, '-cp', [abierto, ...libs, ...modulos].join(path.delimiter), ...fuentes];
const args = path.join(OBRA, 'args.txt');
fs.writeFileSync(args, opciones.map((x) => `"${x.replace(/\\/g, '/')}"`).join('\n'));
java('-Xmx1g', '-m', 'jdk.compiler/com.sun.tools.javac.Main', '@' + args);

// ---------- 3. Empaquetar, con Fabric API dentro ----------
fs.cpSync(path.join(AQUI, 'resources'), paquete, { recursive: true });
fs.mkdirSync(path.join(paquete, 'META-INF/jars'), { recursive: true });
fs.copyFileSync(fabricApi, path.join(paquete, 'META-INF/jars/fabric-api.jar'));
const licencia = path.join(AQUI, '..', 'LICENSE');
if (fs.existsSync(licencia)) fs.copyFileSync(licencia, path.join(paquete, 'LICENSE_livetok'));
fs.copyFileSync(path.join(AQUI, '..', 'CREDITOS.md'), path.join(paquete, 'CREDITOS_livetok.md'));
const dist = path.join(AQUI, 'dist');
fs.mkdirSync(dist, { recursive: true });
const jar = path.join(dist, `livetok-mc-${VERSION}.jar`);
fs.rmSync(jar, { force: true });
java('-m', 'jdk.jartool/sun.tools.jar.Main', '--create', '--file', jar, '--no-manifest', '--date', '2026-01-01T00:00:00Z', '-C', paquete, '.');
console.log(`${path.basename(jar)} · ${fuentes.length} archivos · ${(fs.statSync(jar).size / 1e6).toFixed(1)} MB`);
