// Genera el datapack del mod (mundos, y un bioma con cielo, niebla y partículas propias para cada modo) a partir de modos.json
// Uso: node herramientas/datos.mjs
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const R = path.join(path.dirname(fileURLToPath(import.meta.url)), '../resources'), D = path.join(R, 'data/livetok');
const cat = JSON.parse(fs.readFileSync(path.join(R, 'modos.json'), 'utf8'));
// id: [cielo, niebla, partícula|null, frecuencia, hierba, hojas, agua, música]
const T = {
  caja: ['#5fb4ff', '#bfe6ff', 'end_rod', .0006, '#59c93c', '#30bb0b', '#3f9bff', 'overworld.jungle'], arenero: ['#4fc3ff', '#ffe9b8', null, 0, '#bfb755', '#aea42a', '#2fd3e6', 'overworld.desert'],
  supervivencia: ['#78a7ff', '#c0d8ff', null, 0, '#91bd59', '#77ab2f', '#3f76e4', 'game'], infinito: ['#8a5bff', '#d9b8ff', 'end_rod', .002, '#7fbf6a', '#6aa84a', '#7a5cff', 'overworld.meadow'],
  barberia: ['#ff9fd0', '#ffd9ec', 'cherry_leaves', .004, '#b6db61', '#b6db61', '#ff9ad5', 'overworld.cherry_grove'], escudo: ['#6fc0ff', '#d6efff', 'cloud', .0006, '#6fcf57', '#59ae30', '#3f9bff', 'overworld.old_growth_taiga'],
  cielo: ['#ff9ec9', '#ffe1ee', 'cherry_leaves', .006, '#b6db61', '#b6db61', '#5db7ef', 'overworld.cherry_grove'], torre: ['#7a55d6', '#c9b0ff', 'firefly', .002, '#4a9a4a', '#3f8a3a', '#5a3bff', 'overworld.forest'],
  muro: ['#ff9a5b', '#ffd9a8', 'white_ash', .004, '#bfb755', '#aea42a', '#2fd3e6', 'overworld.desert'], oneblock: ['#62c8ff', '#e2f6ff', null, 0, '#79c05a', '#59ae30', '#3f76e4', 'overworld.meadow'],
  granja: ['#7cc7ff', '#fff2c9', 'firefly', .0008, '#9ed04a', '#86b83a', '#3f9bff', 'overworld.meadow'], casa: ['#ffb27a', '#ffe3c2', null, 0, '#bfb755', '#aea42a', '#3f76e4', 'overworld.meadow'],
  ovejas: ['#8fdcff', '#ffe6f2', 'cherry_leaves', .001, '#83bb6d', '#63a948', '#0e4ecf', 'overworld.meadow'], parkour: ['#a875ff', '#ffc4e6', 'end_rod', .002, '#8ab689', '#71a74d', '#b98cff', 'overworld.lush_caves'],
  pintura: ['#4aa8ff', '#bfe9ff', 'splash', .002, '#8eb971', '#71a74d', '#43d5ee', 'under_water'], rey: ['#ff8a4a', '#ffcf9a', 'ash', .01, '#90814d', '#9e814d', '#3f76e4', 'overworld.badlands'],
  acuatica: ['#3cc0ff', '#c5f3ff', null, 0, '#8eb971', '#71a74d', '#43d5ee', 'under_water'], cuadros: ['#6b4a7a', '#e8c9a8', null, 0, '#79c05a', '#59ae30', '#3f76e4', 'overworld.deep_dark'],
  caida: ['#ffd06a', '#fff0c2', null, 0, '#bfb755', '#aea42a', '#2fd3e6', 'overworld.desert'], colores: ['#ff4fd8', '#5b2a86', 'glow', .004, '#79c05a', '#59ae30', '#5effe0', 'overworld.lush_caves'],
  plataformas: ['#c06bff', '#ffd3f6', 'end_rod', .003, '#b6db61', '#b6db61', '#ff5edb', 'overworld.cherry_grove'], diamantes: ['#1a2a5a', '#0d1836', 'glow', .004, '#79c05a', '#59ae30', '#6ff7ff', 'overworld.dripstone_caves'],
  extremo: ['#ff7b4a', '#ffd08a', 'ash', .01, '#bfb755', '#aea42a', '#ff8a3d', 'overworld.stony_peaks'], rieles: ['#ff9c5e', '#ffdcae', 'white_ash', .006, '#90814d', '#9e814d', '#3f76e4', 'overworld.badlands'],
  estatua: ['#ffc46b', '#ffe9bf', 'white_ash', .004, '#bfb755', '#aea42a', '#2fd3e6', 'overworld.desert'], hielo: ['#a8dcff', '#eefaff', 'snowflake', .02, '#80b497', '#60a17b', '#3d57d6', 'overworld.snowy_slopes'],
  borde: ['#78a7ff', '#c0d8ff', null, 0, '#91bd59', '#77ab2f', '#3f76e4', 'game'], escalera: ['#8f8bff', '#ffd9b0', 'cloud', .001, '#91bd59', '#77ab2f', '#3f76e4', 'overworld.jagged_peaks'],
  tiro: ['#ffa45e', '#ffdfb0', 'white_ash', .004, '#bfb755', '#aea42a', '#2fd3e6', 'overworld.badlands'], batalla: ['#7fa3c9', '#d8dfe6', 'ash', .012, '#7a9a4a', '#6a8a3a', '#3f76e4', 'overworld.old_growth_taiga'],
  vasijas: ['#e88a55', '#ffd5a6', 'white_ash', .006, '#bfb755', '#aea42a', '#2fd3e6', 'overworld.desert'], pvp: ['#c2413a', '#ffb38a', 'ash', .02, '#90814d', '#9e814d', '#3f76e4', 'nether.basalt_deltas'],
  carrera: ['#7fe0ff', '#e6fbff', 'snowflake', .02, '#80b497', '#60a17b', '#3938c9', 'overworld.frozen_peaks'], caos: ['#78a7ff', '#c0d8ff', null, 0, '#91bd59', '#77ab2f', '#3f76e4', 'game'],
  tntbox: ['#ff5a2e', '#ff9d5c', 'ash', .02, '#90814d', '#9e814d', '#ff5a2e', 'nether.basalt_deltas']
};
const pon = (f, o) => { const p = path.join(D, f + '.json'); fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, JSON.stringify(o, null, 1) + '\n'); };
fs.rmSync(D, { recursive: true, force: true });
const vacio = Object.fromEntries(['ambient', 'axolotls', 'creature', 'misc', 'monster', 'underground_water_creature', 'water_ambient', 'water_creature'].map((k) => [k, []]));
const bioma = (id) => { const [cielo, niebla, p, f, hierba, hojas, agua, mus] = T[id] || T.supervivencia; const a = {
  'minecraft:audio/background_music': { default: { max_delay: 24000, min_delay: 6000, sound: 'minecraft:music.' + mus } }, 'minecraft:gameplay/natural_mob_spawns': { argument: { spawn_costs: {}, spawns_by_category: vacio }, modifier: 'overlay' },
  'minecraft:visual/sky_color': cielo, 'minecraft:visual/fog_color': niebla, 'minecraft:visual/water_fog_color': agua };
  if (p) a['minecraft:visual/ambient_particles'] = [{ particle: { type: 'minecraft:' + p }, probability: f }];
  pon('worldgen/biome/' + id, { attributes: a, carvers: [], downfall: .4, effects: { water_color: agua, grass_color: hierba, foliage_color: hojas }, features: [], has_precipitation: false, temperature: .8 }); };
for (const m of cat.modos) bioma(m.id); if (!cat.modos.some((m) => m.id === 'tntbox')) bioma('tntbox');
const tipo = (o) => ({ ambient_light: .08, attributes: { 'minecraft:gameplay/bed_rule': { can_set_spawn: 'never', can_sleep: 'never' }, 'minecraft:visual/ambient_light_color': '#141414', 'minecraft:visual/cloud_color': '#ccffffff', 'minecraft:visual/cloud_height': 192.33, 'minecraft:visual/fog_color': '#c0d8ff', 'minecraft:visual/sky_color': '#78a7ff' }, coordinate_scale: 1, default_clock: 'minecraft:overworld', has_ceiling: false, has_ender_dragon_fight: false, has_skylight: true, height: 384, infiniburn: '#minecraft:infiniburn_overworld', logical_height: 384, min_y: -64, monster_spawn_block_light_limit: 0, monster_spawn_light_level: 0, timelines: '#minecraft:in_overworld', ...o });
pon('dimension_type/arena', tipo({})); pon('dimension_type/tntbox', tipo({ ambient_light: .15, infiniburn: '#minecraft:infiniburn_overworld' }));
pon('dimension/arena', { type: 'livetok:arena', generator: { type: 'livetok:mundo', biome_source: { type: 'livetok:franjas', biomas: cat.modos.map((m) => 'livetok:' + m.id), ancho: 3000 } } });
pon('dimension/tntbox', { type: 'livetok:tntbox', generator: { type: 'livetok:mundo', tnt: true, biome_source: { type: 'minecraft:fixed', biome: 'livetok:tntbox' } } });
console.log(cat.modos.length + ' biomas y 2 mundos');
