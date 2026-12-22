// Generador de mallas de pocos polígonos con color por cara. Y hacia arriba, frente hacia -Z, medidas en studs.
export const hex = h => [parseInt(h.slice(1, 3), 16) / 255, parseInt(h.slice(3, 5), 16) / 255, parseInt(h.slice(5, 7), 16) / 255];
export const mix = (a, b, t) => a.map((x, i) => x + (b[i] - x) * Math.max(0, Math.min(1, t)));
export const rng = s => () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 4294967296; };
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]], mul = (a, k) => a.map(x => x * k);
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const norm = a => { const l = Math.hypot(...a) || 1; return a.map(x => x / l); };
const C = c => typeof c === 'string' ? hex(c) : c;

export class M {
  constructor() { this.v = []; this.f = []; } // f: [a,b,c,color,suave]
  add(o) { const k = this.v.length; this.v.push(...o.v); for (const f of o.f) this.f.push([f[0] + k, f[1] + k, f[2] + k, f[3], f[4]]); return this; }
  map(fn) { this.v = this.v.map(fn); return this; }
  move(x, y, z) { return this.map(p => [p[0] + x, p[1] + y, p[2] + z]); }
  scale(x, y = x, z = x) { this.map(p => [p[0] * x, p[1] * y, p[2] * z]); if (x * y * z < 0) this.f = this.f.map(f => [f[0], f[2], f[1], f[3], f[4]]); return this; }
  rx(d) { const a = d * Math.PI / 180, c = Math.cos(a), s = Math.sin(a); return this.map(p => [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c]); }
  ry(d) { const a = d * Math.PI / 180, c = Math.cos(a), s = Math.sin(a); return this.map(p => [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c]); }
  rz(d) { const a = d * Math.PI / 180, c = Math.cos(a), s = Math.sin(a); return this.map(p => [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]); }
  copy() { const m = new M(); m.v = this.v.map(p => [...p]); m.f = this.f.map(f => [...f]); return m; }
  // fn(centro, normal, color) → color
  paint(fn) { for (const f of this.f) { const [a, b, c] = [this.v[f[0]], this.v[f[1]], this.v[f[2]]]; f[3] = C(fn(mul(add(add(a, b), c), 1 / 3), norm(cross(sub(b, a), sub(c, a))), f[3])); } return this; }
  luz(k = 0.22) { return this.paint((p, n, c) => mix(c, n[1] > 0 ? [1, 1, 0.92] : [0.08, 0.05, 0.2], Math.abs(n[1]) * k)); }
  suave() { for (const f of this.f) f[4] = true; return this; }
  box() { const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (const p of this.v) for (let i = 0; i < 3; i++) { lo[i] = Math.min(lo[i], p[i]); hi[i] = Math.max(hi[i], p[i]); } return { lo, hi, size: sub(hi, lo) }; }
}
const quad = (m, a, b, c, d, col) => { m.f.push([a, b, c, col], [a, c, d, col]); };

export function caja(w, h, d, col = '#ffffff', bisel = 0) {
  const m = new M(), c = C(col), x = w / 2, y = h / 2, z = d / 2, b = bisel;
  if (!b) { m.v = [[-x, -y, -z], [x, -y, -z], [x, y, -z], [-x, y, -z], [-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]]; quad(m, 0, 3, 2, 1, c); quad(m, 4, 5, 6, 7, c); quad(m, 0, 4, 7, 3, c); quad(m, 1, 2, 6, 5, c); quad(m, 3, 7, 6, 2, c); quad(m, 0, 1, 5, 4, c); return m; }
  // Bisel: octógono en planta extruido, con aristas de arriba y abajo recortadas.
  const an = (k, yy) => [[-x + b + k, yy, -z + k], [x - b - k, yy, -z + k], [x - k, yy, -z + b + k], [x - k, yy, z - b - k], [x - b - k, yy, z - k], [-x + b + k, yy, z - k], [-x + k, yy, z - b - k], [-x + k, yy, -z + b + k]];
  return anillos([an(b, -y), an(0, -y + b), an(0, y - b), an(b, y)], c);
}
// Une anillos de igual número de puntos (vistos desde arriba, sentido antihorario en XZ como cos,-sin → se corrige solo) y tapa los extremos.
export function anillos(rs, col = '#ffffff', tapas = true) {
  const m = new M(), n = rs[0].length, c = C(col);
  for (const r of rs) m.v.push(...r);
  for (let i = 0; i < rs.length - 1; i++) for (let j = 0; j < n; j++) { const a = i * n + j, b = i * n + (j + 1) % n; quad(m, a, a + n, b + n, b, c); }
  if (tapas) { for (const [i, up] of [[0, false], [rs.length - 1, true]]) { const k = m.v.length; m.v.push(mul(rs[i].reduce(add, [0, 0, 0]), 1 / n)); for (let j = 0; j < n; j++) { const a = i * n + j, b = i * n + (j + 1) % n; m.f.push(up ? [k, b, a, c] : [k, a, b, c]); } } }
  return orientar(m);
}
// Pone las caras hacia afuera si el volumen sale negativo.
function orientar(m) { let vol = 0; for (const f of m.f) { const a = m.v[f[0]], b = m.v[f[1]], c = m.v[f[2]]; vol += a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0]); } if (vol < 0) m.f = m.f.map(f => [f[0], f[2], f[1], f[3], f[4]]); return m; }
export function torno(perfil, n = 12, col = '#ffffff', giro = 0) { return anillos(perfil.map(([r, y]) => Array.from({ length: n }, (_, j) => { const a = (j + giro) / n * Math.PI * 2; return [Math.cos(a) * Math.max(r, 0.001), y, Math.sin(a) * Math.max(r, 0.001)]; })), col); }
export const cil = (r0, r1, h, n = 10, col = '#ffffff') => torno([[r0, 0], [r1, h]], n, col);
export function ico(r, det = 1, ruido = 0, semilla = 1, col = '#ffffff') {
  const t = (1 + Math.sqrt(5)) / 2, m = new M(), c = C(col);
  m.v = [[-1, t, 0], [1, t, 0], [-1, -t, 0], [1, -t, 0], [0, -1, t], [0, 1, t], [0, -1, -t], [0, 1, -t], [t, 0, -1], [t, 0, 1], [-t, 0, -1], [-t, 0, 1]].map(norm);
  let f = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
  for (let d = 0; d < det; d++) { const k = new Map(), g = []; const mid = (a, b) => { const q = a < b ? a + '_' + b : b + '_' + a; if (!k.has(q)) { k.set(q, m.v.length); m.v.push(norm(add(m.v[a], m.v[b]))); } return k.get(q); }; for (const [a, b, e] of f) { const x = mid(a, b), y = mid(b, e), z = mid(e, a); g.push([a, x, z], [b, y, x], [e, z, y], [x, y, z]); } f = g; }
  const R = rng(semilla * 7919 + 13); m.v = m.v.map(p => mul(p, r * (1 + (R() - 0.5) * 2 * ruido))); m.f = f.map(x => [...x, c]); return orientar(m);
}
export function toro(R, r, n = 20, k = 8, col = '#ffffff') { const m = new M(), c = C(col); for (let i = 0; i < n; i++) for (let j = 0; j < k; j++) { const a = i / n * 2 * Math.PI, b = j / k * 2 * Math.PI; m.v.push([(R + r * Math.cos(b)) * Math.cos(a), r * Math.sin(b), (R + r * Math.cos(b)) * Math.sin(a)]); } for (let i = 0; i < n; i++) for (let j = 0; j < k; j++) { const p = (x, y) => (x % n) * k + y % k; quad(m, p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j), c); } return orientar(m); }
// Tubo por una lista de puntos; radio: número o función (0..1)
export function tubo(ps, radio, n = 8, col = '#ffffff') {
  const rf = typeof radio === 'function' ? radio : () => radio; let u = [0, 0, 1]; const rs = [];
  ps.forEach((p, i) => { const t = norm(sub(ps[Math.min(i + 1, ps.length - 1)], ps[Math.max(i - 1, 0)])); let a = cross(t, u); if (Math.hypot(...a) < 0.1) a = cross(t, [1, 0, 0]); a = norm(a); u = norm(cross(a, t)); const r = Math.max(rf(i / (ps.length - 1)), 0.001); rs.push(Array.from({ length: n }, (_, j) => { const w = j / n * 2 * Math.PI; return add(p, add(mul(a, Math.cos(w) * r), mul(u, Math.sin(w) * r))); })); });
  return anillos(rs, col);
}
// Polígono 2D (XY) con grosor en Z. bisel encoge las caras para que no quede plano.
export function placa(poly, g, col = '#ffffff', bisel = 0) {
  const c = C(col), n = poly.length; let area = 0; poly.forEach((p, i) => { const q = poly[(i + 1) % n]; area += p[0] * q[1] - q[0] * p[1]; }); if (area < 0) poly = [...poly].reverse();
  const cx = poly.reduce((s, p) => s + p[0], 0) / n, cy = poly.reduce((s, p) => s + p[1], 0) / n;
  const enc = (p, i) => { if (!bisel) return p; const a = poly[(i + n - 1) % n], b = poly[(i + 1) % n], d1 = norm([p[0] - a[0], p[1] - a[1], 0]), d2 = norm([b[0] - p[0], b[1] - p[1], 0]), nn = norm([-(d1[1] + d2[1]), d1[0] + d2[0], 0]); return [p[0] + nn[0] * bisel, p[1] + nn[1] * bisel]; };
  const inn = poly.map(enc), m = new M(), z = g / 2; void cx; void cy;
  m.v.push(...inn.map(p => [p[0], p[1], -z]), ...poly.map(p => [p[0], p[1], bisel ? -z * 0.4 : -z]), ...poly.map(p => [p[0], p[1], bisel ? z * 0.4 : z]), ...inn.map(p => [p[0], p[1], z]));
  for (let r = 0; r < 3; r++) { if (!bisel && r !== 1) continue; for (let i = 0; i < n; i++) { const j = (i + 1) % n; quad(m, r * n + i, r * n + j, (r + 1) * n + j, (r + 1) * n + i, c); } }
  for (const [a, b, d] of orejas(inn)) { m.f.push([3 * n + a, 3 * n + b, 3 * n + d, c], [a, d, b, c]); }
  return m;
}
function orejas(p) {
  const id = p.map((_, i) => i), out = [], A = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]); let guard = 0;
  while (id.length > 3 && guard++ < 5000) { let ok = false; for (let i = 0; i < id.length; i++) { const a = id[(i + id.length - 1) % id.length], b = id[i], c = id[(i + 1) % id.length]; if (A(p[a], p[b], p[c]) <= 1e-9) continue; if (id.some(k => k !== a && k !== b && k !== c && A(p[a], p[b], p[k]) >= 0 && A(p[b], p[c], p[k]) >= 0 && A(p[c], p[a], p[k]) >= 0)) continue; out.push([a, b, c]); id.splice(i, 1); ok = true; break; } if (!ok) { out.push([id[0], id[1], id[2]]); id.splice(1, 1); } }
  if (id.length === 3) out.push([...id]); return out;
}
export const junta = (...xs) => { const m = new M(); for (const x of xs.flat(4)) m.add(x); return m; };
// Texto compacto: colores | vértices*100 | caras (a,b,c,color,suave)
export function empaquetar(m) {
  const { lo, hi } = m.box(), ctr = [0, 1, 2].map(i => (lo[i] + hi[i]) / 2), cols = [], ck = new Map();
  const v = m.v.map(p => p.map((x, i) => Math.round((x - ctr[i]) * 200)));
  const f = m.f.map(f => { const h = f[3].map(x => Math.round(Math.max(0, Math.min(1, x)) * 51) * 5).join(','); if (!ck.has(h)) { ck.set(h, cols.length + 1); cols.push(h); } return [f[0] + 1, f[1] + 1, f[2] + 1, ck.get(h), f[4] ? 1 : 0]; });
  return { cols: cols.join(';'), v: v.map(p => p.join(',')).join(';'), f: f.map(x => x.join(',')).join(';'), size: [0, 1, 2].map(i => +(hi[i] - lo[i]).toFixed(3)), centro: ctr.map(x => +x.toFixed(3)), tri: f.length };
}
