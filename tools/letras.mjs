// Dibuja las letras 3D de los títulos de Minecraft (una familia por ambiente) y las deja en los recursos del mod y en el panel.
// Uso: node tools/letras.mjs   → minecraft-mod/resources/assets/livetok y public/img/letras/<familia>.png
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');

// ---------------------------------------------------------------- letras de 5×7 (y 2 filas más arriba para tildes)
const G = {
  A: '01110 11011 11011 11111 11011 11011 11011', B: '11110 11011 11011 11110 11011 11011 11110', C: '01111 11011 11000 11000 11000 11011 01111', D: '11110 11011 11011 11011 11011 11011 11110',
  E: '11111 11000 11000 11110 11000 11000 11111', F: '11111 11000 11000 11110 11000 11000 11000', G: '01111 11000 11000 11011 11011 11011 01111', H: '11011 11011 11011 11111 11011 11011 11011',
  I: '1111 0110 0110 0110 0110 0110 1111', J: '00111 00011 00011 00011 11011 11011 01110', K: '11011 11011 11110 11100 11110 11011 11011', L: '11000 11000 11000 11000 11000 11000 11111',
  M: '1100011 1110111 1111111 1101011 1100011 1100011 1100011', N: '110011 111011 111111 110111 110011 110011 110011', O: '01110 11011 11011 11011 11011 11011 01110', P: '11110 11011 11011 11110 11000 11000 11000',
  Q: '01110 11011 11011 11011 11011 01110 00011', R: '11110 11011 11011 11110 11110 11011 11011', S: '01111 11000 11000 01110 00011 00011 11110', T: '111111 001100 001100 001100 001100 001100 001100',
  U: '11011 11011 11011 11011 11011 11011 01110', V: '11011 11011 11011 11011 11011 01110 00100', W: '1100011 1100011 1100011 1101011 1111111 1110111 1100011', X: '11011 11011 01110 00100 01110 11011 11011',
  Y: '110011 110011 011110 001100 001100 001100 001100', Z: '11111 00011 00110 01100 11000 11000 11111',
  0: '01110 11011 11011 11011 11011 11011 01110', 1: '0110 1110 0110 0110 0110 0110 1111', 2: '11110 00011 00011 01110 11000 11000 11111', 3: '11110 00011 00011 01110 00011 00011 11110', 4: '11011 11011 11011 11111 00011 00011 00011',
  5: '11111 11000 11000 11110 00011 00011 11110', 6: '01110 11000 11000 11110 11011 11011 01110', 7: '11111 00011 00011 00110 00110 01100 01100', 8: '01110 11011 11011 01110 11011 11011 01110', 9: '01110 11011 11011 01111 00011 00011 01110',
  '!': '11 11 11 11 11 00 11', '¡': '11 00 11 11 11 11 11', '?': '11110 00011 00011 00110 00100 00000 00100', '¿': '00100 00000 00100 01100 11000 11000 01111', '.': '00 00 00 00 00 11 11', ',': '00 00 00 00 11 11 10', ':': '00 11 11 00 11 11 00',
  "'": '11 11 10 00 00 00 00', '-': '0000 0000 0000 1111 0000 0000 0000', '+': '00000 00100 00100 11111 00100 00100 00000', '/': '00011 00011 00110 00110 01100 11000 11000', '%': '11001 11011 00010 00110 01100 11011 10011', '&': '01100 11110 11100 01101 11111 11011 01101',
};
const T = { 'Ñ': ['N', '011010 101100'], 'Á': ['A', '00011 00110'], 'É': ['E', '00011 00110'], 'Í': ['I', '0011 0110'], 'Ó': ['O', '00011 00110'], 'Ú': ['U', '00011 00110'], 'Ü': ['U', '11011 00000'] };
const orden = [...Object.keys(G).filter(k => !/\d/.test(k)), ...'0123456789', ...Object.keys(T)];

// ---------------------------------------------------------------- familias: cara (arriba→abajo), brillo, canto y borde
export const F = {
  fuego: { n: 'Fuego', c: ['#fff27a', '#ffb21f', '#ff5a1f', '#d1230f'], b: '#fffbd0', k: '#7a1206', o: '#2b0503', tx: 'llama' },
  hielo: { n: 'Hielo', c: ['#ffffff', '#d4f6ff', '#8fdcff', '#4aa8f0'], b: '#ffffff', k: '#1f5fa8', o: '#0a2547', tx: 'grieta' },
  madera: { n: 'Madera', c: ['#f0c27b', '#d99a4e', '#b87535', '#8f5524'], b: '#ffe0a8', k: '#5a3213', o: '#241206', tx: 'veta' },
  oro: { n: 'Oro', c: ['#fff7b0', '#ffe04a', '#ffb81f', '#e08a0c'], b: '#ffffff', k: '#8a4b06', o: '#2f1802', tx: 'pulido' },
  neon: { n: 'Neón', c: ['#7dfcff', '#6ab8ff', '#b06bff', '#ff4fd8'], b: '#ffffff', k: '#3a1a8a', o: '#0c0630', tx: 'linea' },
  piedra: { n: 'Piedra', c: ['#d8dbe0', '#b4b9c1', '#8d939d', '#6d737e'], b: '#f4f6f8', k: '#3c4149', o: '#14161a', tx: 'musgo' },
  dulce: { n: 'Dulce', c: ['#fff0fb', '#ffb3e6', '#ff7ac8', '#ff5a9e'], b: '#ffffff', k: '#a3247a', o: '#3d0a30', tx: 'chispa' },
  oceano: { n: 'Océano', c: ['#d5fff6', '#5ff0dd', '#1fb8d6', '#1673c4'], b: '#ffffff', k: '#0c3f7a', o: '#041a33', tx: 'ola' },
  selva: { n: 'Selva', c: ['#eaff8f', '#a6ee3f', '#4fc72e', '#23902e'], b: '#fbffd6', k: '#14521f', o: '#06200b', tx: 'hoja' },
  blanco: { n: 'Blanco', c: ['#ffffff', '#f2f2f2', '#dcdcdc', '#c2c2c2'], b: '#ffffff', k: '#6e6e6e', o: '#1c1c1c', tx: 'pulido' },
  end: { n: 'End', c: ['#fbd9ff', '#d98bff', '#a14dff', '#6a22d9'], b: '#ffffff', k: '#350c80', o: '#140433', tx: 'estrella' },
};

const E = 3, AL = 9, CW = 7 * E + 4, CH = AL * E + 7; // tamaño de cada celda
const hex = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
const mezcla = (a, b, f) => a.map((v, i) => Math.round(v + (b[i] - v) * f));
const azar = s => () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };

function mascara(ch) {
  let filas = Array(AL).fill('');
  if (T[ch]) { const b = G[T[ch][0]].split(' '), t = T[ch][1].split(' '); filas = [...t, ...b]; } else filas = ['', '', ...G[ch].split(' ')];
  const w = Math.max(...filas.map(f => f.length)); return { w, on: (x, y) => filas[y]?.[x] === '1' };
}
function glifo(ch, f, r) {
  const m = mascara(ch), px = new Uint8Array(CW * CH * 4), set = (x, y, c, a = 255) => { if (x < 0 || y < 0 || x >= CW || y >= CH) return; const i = (y * CW + x) * 4; px[i] = c[0]; px[i + 1] = c[1]; px[i + 2] = c[2]; px[i + 3] = a; };
  const W = m.w * E, H = AL * E, lleno = (x, y) => x >= 0 && y >= 0 && x < W && y < H && m.on(Math.floor(x / E), Math.floor(y / E)), ox = 2, oy = 2, K = 3;
  const cara = f.c.map(hex), k = hex(f.k), o = hex(f.o), br = hex(f.b);
  for (let y = -2; y < H + K + 2; y++) for (let x = -2; x < W + 2; x++) { // borde alrededor de la cara y del canto
    let cerca = false; for (let d = 0; d <= K && !cerca; d++) for (let u = -1; u <= 1 && !cerca; u++) for (let v = -1; v <= 1; v++) if (lleno(x + u, y + v - d)) { cerca = true; break; }
    if (cerca) set(x + ox, y + oy, o);
  }
  for (let d = K; d >= 1; d--) for (let y = 0; y < H + K; y++) for (let x = 0; x < W; x++) if (lleno(x, y - d)) set(x + ox, y + oy, mezcla(k, o, d === K ? .35 : 0));
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    if (!lleno(x, y)) continue; const q = Math.max(0, (y - 2 * E)) / (7 * E - 1) * (cara.length - 1), i = Math.min(cara.length - 2, Math.floor(q)); let c = mezcla(cara[i], cara[i + 1], Math.round((q - i) * 3) / 3);
    const s = r();
    switch (f.tx) {
      case 'llama': if ((x * 7 + y * 3) % 11 === 0) c = mezcla(c, br, .35); break; case 'grieta': if (s < .06) c = mezcla(c, k, .3); if ((x - y + 60) % 9 === 0) c = mezcla(c, br, .5); break;
      case 'veta': if (y % 4 === 3) c = mezcla(c, k, .38); else if (s < .12) c = mezcla(c, k, .16); break; case 'pulido': if ((x + y) % 13 < 2) c = mezcla(c, br, .6); break; case 'linea': if (y % 3 === 1) c = mezcla(c, br, .16); break;
      case 'musgo': if (s < .16) c = mezcla(c, k, .25); if (s > .93 && y > 14) c = [96, 140, 70]; break; case 'chispa': if (s < .035) c = [255, 240, 120]; else if (s < .07) c = [140, 235, 255]; break; case 'ola': if ((y + Math.round(Math.sin(x * .9) * 1.4)) % 6 === 0) c = mezcla(c, br, .4); break;
      case 'hoja': if (s < .1) c = mezcla(c, k, .3); else if (s < .16) c = mezcla(c, br, .4); break; case 'estrella': if (s < .03) c = br; break; default: break;
    }
    if (!lleno(x, y - 1) || !lleno(x - 1, y)) c = mezcla(c, br, .72); else if (!lleno(x, y + 1) || !lleno(x + 1, y)) c = mezcla(c, k, .42);
    set(x + ox, y + oy, c);
  }
  return { px, w: W + 4 };
}

// ---------------------------------------------------------------- PNG sin dependencias
const crcT = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ n >>> 1 : n >>> 1; return n >>> 0; });
const crc = b => { let c = ~0; for (const v of b) c = crcT[(c ^ v) & 255] ^ c >>> 8; return ~c >>> 0; };
function png(w, h, px) {
  const raw = Buffer.alloc((w * 4 + 1) * h); for (let y = 0; y < h; y++) Buffer.from(px.buffer, px.byteOffset + y * w * 4, w * 4).copy(raw, y * (w * 4 + 1) + 1);
  const tr = (t, d) => { const b = Buffer.concat([Buffer.from(t), d]), l = Buffer.alloc(4), c = Buffer.alloc(4); l.writeUInt32BE(d.length); c.writeUInt32BE(crc(b)); return Buffer.concat([l, b, c]); };
  const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = 6;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), tr('IHDR', ih), tr('IDAT', zlib.deflateSync(raw, { level: 9 })), tr('IEND', Buffer.alloc(0))]);
}

// ---------------------------------------------------------------- hoja de cada familia
const COL = 12, filas = []; for (let i = 0; i < orden.length; i += COL) filas.push(orden.slice(i, i + COL)); while (filas.at(-1).length < COL) filas.at(-1).push('\0');
const mini = Object.fromEntries([...'abcdefghijklmnopqrstuvwxyz'].map((c, i) => [c.toUpperCase(), [...'ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘǫʀѕᴛᴜᴠᴡхʏᴢ'][i]]));
const filasDe = f => filas.map(r => r.map(c => c === '\0' ? '\0' : f(c)).join(''));
const img = path.join(root, 'public', 'img', 'letras'), mod = path.join(root, 'minecraft-mod', 'resources', 'assets', 'livetok'); for (const d of [img, path.join(mod, 'font'), path.join(mod, 'textures', 'font')]) fs.mkdirSync(d, { recursive: true });
for (const [id, f] of Object.entries(F)) {
  const r = azar(id.length * 977 + id.charCodeAt(0)), W = COL * CW, H = filas.length * CH, px = new Uint8Array(W * H * 4);
  filas.forEach((fila, j) => fila.forEach((c, i) => { if (c === '\0') return; const g = glifo(c, f, r); for (let y = 0; y < CH; y++) px.set(g.px.subarray(y * CW * 4, (y + 1) * CW * 4), ((j * CH + y) * W + i * CW) * 4); }));
  const p = png(W, H, px); fs.writeFileSync(path.join(img, id + '.png'), p); fs.writeFileSync(path.join(mod, 'textures', 'font', id + '.png'), p);
  // Tres tamaños (g, m, p) con la misma imagen; minúsculas y versalitas usan las mismas letras.
  for (const [t, h, a, e] of [['g', 17, 13, 5], ['m', 11, 9, 4], ['p', 8, 7, 3]]) {
    const prov = f2 => ({ type: 'bitmap', file: `livetok:font/${id}.png`, height: h, ascent: a, chars: filasDe(f2) });
    fs.writeFileSync(path.join(mod, 'font', `${id}_${t}.json`), JSON.stringify({ providers: [{ type: 'space', advances: { ' ': e } }, prov(c => c), prov(c => /[A-ZÑÁÉÍÓÚÜ]/.test(c) ? c.toLowerCase() : '\0'), prov(c => mini[c] ?? '\0')] }));
  }
}
fs.writeFileSync(path.join(root, 'public', 'letras.json'), JSON.stringify({ cw: CW, ch: CH, col: COL, orden: orden.join(''), an: orden.map(c => mascara(c).w * E + 4), f: Object.fromEntries(Object.entries(F).map(([k, v]) => [k, v.n])) }));
console.log(`${Object.keys(F).length} familias · ${orden.length} letras`);
