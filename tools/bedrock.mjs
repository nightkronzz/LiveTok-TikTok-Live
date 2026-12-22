// Genera el add-on de Bedrock (paquete de comportamiento con funciones) en recursos/LiveTok.mcpack
// Uso: node tools/bedrock.mjs
// Las funciones se ejecutan desde LiveTok por /connect como "function livetok/<nombre>" (el ejecutor es tu jugador).
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const salida = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'recursos', 'LiveTok.mcpack');
const archivos = [];

// UUID fijos para que al actualizar Minecraft reconozca el mismo paquete.
const manifest = {
  format_version: 2,
  header: { name: 'LiveTok', description: 'Minijuegos de TikTok LIVE para LiveTok: caja TNT, sandbox, supervivencia y caos', uuid: '6f1c2a7e-3b4d-4c8a-9e1f-2a5b7c9d0e13', version: [1, 0, 0], min_engine_version: [1, 20, 0] },
  modules: [{ type: 'data', uuid: 'b8e4d1f2-6a3c-4f7b-8d2e-1c9a0b3e5f74', version: [1, 0, 0] }]
};
archivos.push(['manifest.json', JSON.stringify(manifest, null, 2)]);

const sb = ['scoreboard objectives add livetok dummy "§d⚡ LiveTok"', 'scoreboard objectives setdisplay sidebar livetok'];
const F = {
  // ---- arenas y juegos ----
  setup: [...sb, 'gamerule commandblockoutput false', 'gamerule sendcommandfeedback false', 'tellraw @s {"rawtext":[{"text":"§d[LiveTok] §fAdd-on listo"}]}'],
  arena_tntbox: [...sb,
    'fill ~-5 ~-1 ~-5 ~5 ~-1 ~5 obsidian', 'fill ~-5 ~ ~-5 ~5 ~16 ~5 glass', 'fill ~-4 ~ ~-4 ~4 ~16 ~4 air',
    'fill ~-5 ~16 ~-5 ~5 ~16 ~5 gold_block', 'fill ~-4 ~16 ~-4 ~4 ~16 ~4 air', 'fill ~-5 ~17 ~-5 ~5 ~20 ~5 air',
    'gamemode survival @s', 'clear @s', 'give @s stone 32',
    'scoreboard players set Victorias livetok 0', 'scoreboard players set TNT livetok 0',
    'title @s title §dCAJA TNT', 'title @s subtitle §fSube hasta la línea dorada'],
  arena_sandbox: [...sb,
    'fill ~-7 ~-1 ~-7 ~7 ~-1 ~7 smooth_stone', 'fill ~-7 ~ ~-7 ~7 ~8 ~7 glass', 'fill ~-6 ~ ~-6 ~6 ~8 ~6 air', 'fill ~-7 ~9 ~-7 ~7 ~12 ~7 air',
    'gamemode survival @s', 'clear @s', 'give @s diamond_shovel 1',
    'enchant @s efficiency 5', 'scoreboard players set Bloques livetok 0',
    'title @s title §dSANDBOX', 'title @s subtitle §fNo dejes que se llene la arena'],
  arena_survival: [...sb,
    'fill ~-16 ~-1 ~-16 ~16 ~-1 ~16 grass_block', 'fill ~-16 ~ ~-16 ~16 ~4 ~16 stonebrick', 'fill ~-15 ~ ~-15 ~15 ~4 ~15 air', 'fill ~-16 ~5 ~-16 ~16 ~10 ~16 air',
    'setblock ~16 ~4 ~16 glowstone', 'setblock ~-16 ~4 ~16 glowstone', 'setblock ~16 ~4 ~-16 glowstone', 'setblock ~-16 ~4 ~-16 glowstone',
    'gamemode survival @s', 'give @s stone_sword 1', 'time set night',
    'scoreboard players set Mobs livetok 0', 'title @s title §dSUPERVIVENCIA', 'title @s subtitle §fSobrevive a las oleadas del chat'],
  start_chaos: [...sb, 'scoreboard players set TNT livetok 0', 'scoreboard players set Mobs livetok 0', 'title @s title §dCAOS', 'title @s subtitle §fSobrevive a lo que mande el chat'],
  clear_tntbox: ['fill ~-4 ~-1 ~-4 ~4 ~15 ~4 air replace stone', 'title @s title §c¡CAJA VACIADA!'],
  clear_sandbox: ['fill ~-6 ~-1 ~-6 ~6 ~8 ~6 air replace sand', 'fill ~-6 ~-1 ~-6 ~6 ~8 ~6 air replace gravel', 'title @s title §a¡ARENA LIMPIA!'],
  win: ['scoreboard players add Victorias livetok 1', 'title @s title §6¡GANASTE!', 'playsound random.levelup @s'],
  // ---- acciones del chat ----
  tnt_1: ['summon tnt ~ ~4 ~', 'scoreboard players add TNT livetok 1'],
  tnt_3: ['summon tnt ~1 ~4 ~', 'summon tnt ~-1 ~4 ~', 'summon tnt ~ ~4 ~1', 'scoreboard players add TNT livetok 3'],
  tnt_10: ['summon tnt ~2 ~8 ~', 'summon tnt ~-2 ~8 ~', 'summon tnt ~ ~8 ~2', 'summon tnt ~ ~8 ~-2', 'summon tnt ~1 ~10 ~1', 'summon tnt ~-1 ~10 ~-1', 'summon tnt ~1 ~10 ~-1', 'summon tnt ~-1 ~10 ~1', 'summon tnt ~ ~12 ~', 'summon tnt ~ ~14 ~', 'scoreboard players add TNT livetok 10'],
  zombie_wave: ['summon zombie ~4 ~ ~', 'summon zombie ~-4 ~ ~', 'summon zombie ~ ~ ~4', 'summon zombie ~ ~ ~-4', 'summon zombie ~3 ~ ~3', 'summon zombie ~-3 ~ ~-3', 'summon zombie ~3 ~ ~-3', 'summon zombie ~-3 ~ ~3', 'scoreboard players add Mobs livetok 8'],
  jockey: ['summon spider ~4 ~ ~4', 'summon skeleton ~4 ~ ~4', 'ride @e[type=skeleton,c=1,r=8] start_riding @e[type=spider,c=1,r=8]', 'scoreboard players add Mobs livetok 2'],
  sand_rain: ['setblock ~ ~10 ~ sand', 'setblock ~2 ~11 ~ sand', 'setblock ~-2 ~12 ~ sand', 'setblock ~ ~13 ~2 sand', 'setblock ~ ~14 ~-2 sand', 'scoreboard players add Bloques livetok 5'],
  gravel_layer: ['fill ~-3 ~8 ~-3 ~3 ~8 ~3 gravel replace air', 'scoreboard players add Bloques livetok 49'],
  sand_half: ['fill ~-6 ~7 ~-6 ~6 ~7 ~0 sand replace air', 'scoreboard players add Bloques livetok 91'],
  heal: ['effect @s instant_health 1 2', 'effect @s saturation 1 5'],
  blind: ['effect @s blindness 10 0', 'effect @s slowness 15 2'],
  storm: ['time set midnight', 'weather thunder 300', 'title @s actionbar §5⛈ Tormenta'],
  day: ['time set day', 'weather clear'],
  lightning: ['summon lightning_bolt ~3 ~ ~', 'summon lightning_bolt ~-3 ~ ~3'],
  launch: ['effect @s levitation 2 8', 'effect @s slow_falling 8 0'],
  chaos: ['execute if score TNT livetok matches 0.. run summon creeper ~4 ~ ~', 'effect @s speed 10 3', 'summon tnt ~ ~5 ~']
};
for (const [name, lines] of Object.entries(F)) archivos.push([`functions/livetok/${name}.mcfunction`, '# LiveTok\n' + lines.join('\n') + '\n']);

// .mcpack = zip con manifest.json en la raíz (escritor zip mínimo con deflate; sin dependencias).
function zip(files) {
  const parts = [], central = []; let off = 0;
  for (const [name, texto] of files) {
    const n = Buffer.from(name, 'utf8'), data = Buffer.from(texto, 'utf8'), comp = zlib.deflateRawSync(data), crc = zlib.crc32(data);
    const h = Buffer.alloc(30); h.writeUInt32LE(0x04034b50, 0); h.writeUInt16LE(20, 4); h.writeUInt16LE(0x0800, 6); h.writeUInt16LE(8, 8);
    h.writeUInt32LE(crc, 14); h.writeUInt32LE(comp.length, 18); h.writeUInt32LE(data.length, 22); h.writeUInt16LE(n.length, 26);
    const c = Buffer.alloc(46); c.writeUInt32LE(0x02014b50, 0); c.writeUInt16LE(20, 4); c.writeUInt16LE(20, 6); c.writeUInt16LE(0x0800, 8); c.writeUInt16LE(8, 10);
    c.writeUInt32LE(crc, 16); c.writeUInt32LE(comp.length, 20); c.writeUInt32LE(data.length, 24); c.writeUInt16LE(n.length, 28); c.writeUInt32LE(off, 42);
    parts.push(h, n, comp); central.push(c, n); off += 30 + n.length + comp.length;
  }
  const cd = Buffer.concat(central), e = Buffer.alloc(22);
  e.writeUInt32LE(0x06054b50, 0); e.writeUInt16LE(files.length, 8); e.writeUInt16LE(files.length, 10); e.writeUInt32LE(cd.length, 12); e.writeUInt32LE(off, 16);
  return Buffer.concat([...parts, cd, e]);
}
fs.writeFileSync(salida, zip(archivos));
console.log(`LiveTok.mcpack · ${Object.keys(F).length} funciones`);
