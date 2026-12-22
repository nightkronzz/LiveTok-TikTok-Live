// node gen.mjs [carpeta de salida]  → mallas.json con todos los modelos propios
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
import { empaquetar } from './lib.mjs'; import { MODELOS } from './modelos.mjs'; import { MODELOS2 } from './modelos2.mjs';
const D = process.argv[2] || path.dirname(fileURLToPath(import.meta.url)), out = {}; let tot = 0;
for (const [n, f] of Object.entries({ ...MODELOS, ...MODELOS2 })) { const e = empaquetar(f()); if (e.v.includes('NaN')) throw new Error(n + ' tiene NaN'); out[n] = e; tot += e.tri; }
fs.writeFileSync(path.join(D, 'mallas.json'), JSON.stringify(out));
console.log(Object.keys(MODELOS2).map(n => `${n}:${out[n].tri} (${out[n].size.map(x => x.toFixed(0)).join('×')}) ${(JSON.stringify(out[n]).length / 1024).toFixed(0)}K`).join(' · '), '\n', Object.keys(out).length, 'modelos', tot, 'triángulos');