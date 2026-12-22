// Convierte descripciones de piezas en mallas 3D: cajas biseladas, esferas, cilindros, conos, aletas y tubos.
// Pieza: { g grupo, f forma, m material, c color, p [x,y,z], s [ancho,alto,fondo], r [rx,ry,rz], k extra, c2 color de abajo }
export const MAT = ['liso', 'metal', 'pelo', 'escama', 'piedra', 'lava', 'madera', 'tela', 'cuero', 'tierra', 'hueso', 'cristal', 'luz', 'membrana', 'nube', 'hielo', 'ladrillo', 'hoja', 'carne', 'agua', 'fuego', 'plasma', 'arena', 'rejilla'];
export const LADO = 5; // materiales por fila en la imagen
const R = Math.PI / 180, V = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], X = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], N = (a) => { const l = Math.hypot(...a) || 1; return a.map((v) => v / l); };
const gira = (v, [rx, ry, rz]) => { let [x, y, z] = v, c, s; c = Math.cos(rz * R); s = Math.sin(rz * R); [x, y] = [x * c - y * s, x * s + y * c]; c = Math.cos(rx * R); s = Math.sin(rx * R); [y, z] = [y * c - z * s, y * s + z * c]; c = Math.cos(ry * R); s = Math.sin(ry * R); [x, z] = [x * c + z * s, -x * s + z * c]; return [x, y, z]; };
export const rgb = (h) => { h = h.replace('#', ''); if (h.length === 3) h = [...h].map((q) => q + q).join(''); return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)); };
/** Cada vértice: posición, normal, uv en bloques dentro del material, color. */
export function malla(p) {
  if (p.f === 'halo') return { g: p.g, halo: [...p.p, p.s[0], ...rgb(p.c), p.a], q: [] };
  const q = [], [w, h, d] = p.s, a = w / 2, b = h / 2, c = d / 2, cara = (vs, ns, us) => q.push(vs.map((v, i) => ({ v, n: ns.length === 1 ? ns[0] : ns[i], u: us[i] })));
  const f = p.f || 'caja', k = p.k;
  if (f === 'caja') {
    const e = Math.min(k ?? .09, Math.min(w, h, d) * .32); // bisel
    const ej = [[[1, 0, 0], a, [0, 0, -1], c, [0, 1, 0], b], [[-1, 0, 0], a, [0, 0, 1], c, [0, 1, 0], b], [[0, 1, 0], b, [1, 0, 0], a, [0, 0, -1], c], [[0, -1, 0], b, [1, 0, 0], a, [0, 0, 1], c], [[0, 0, 1], c, [1, 0, 0], a, [0, 1, 0], b], [[0, 0, -1], c, [-1, 0, 0], a, [0, 1, 0], b]];
    for (const [n, dn, x, dx, y, dy] of ej) { const v = (i, j) => [0, 1, 2].map((o) => n[o] * dn + x[o] * i * (dx - e) + y[o] * j * (dy - e)); cara([v(-1, -1), v(1, -1), v(1, 1), v(-1, 1)], [n], [[-dx, dy], [dx, dy], [dx, -dy], [-dx, -dy]]); }
    if (e > .012) {
      const D = [a, b, c], P = (s, o) => [0, 1, 2].map((i) => s[i] * (i === o ? D[i] : D[i] - e));
      for (let o = 0; o < 3; o++) { const u = (o + 1) % 3, w2 = (o + 2) % 3; for (const s1 of [-1, 1]) for (const s2 of [-1, 1]) { const s = (t) => { const r = [0, 0, 0]; r[o] = t; r[u] = s1; r[w2] = s2; return r; }, n1 = [0, 0, 0], n2 = [0, 0, 0]; n1[u] = s1; n2[w2] = s2; const L = D[o]; let vs = [P(s(-1), u), P(s(1), u), P(s(1), w2), P(s(-1), w2)], ns = [n1, n1, n2, n2].map((n, i) => N(n.map((z, j) => z + (i < 2 ? n2 : n1)[j] * .45))), us = [[-L, 0], [L, 0], [L, e], [-L, e]]; const nn = X(V(vs[1], vs[0]), V(vs[2], vs[0])), m = [0, 0, 0]; m[u] = s1; m[w2] = s2; if (nn[0] * m[0] + nn[1] * m[1] + nn[2] * m[2] < 0) { vs = vs.reverse(); ns = ns.reverse(); us = us.reverse(); } cara(vs, ns, us); } }
      for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) { const s = [x, y, z]; let vs = [P(s, 0), P(s, 1), P(s, 2)]; if (x * y * z < 0) vs = [vs[0], vs[2], vs[1]]; const n = N(s); cara([...vs, vs[2]], [n], [[0, 0], [e, 0], [e, e], [e, e]]); }
    }
  } else if (f === 'esfera') {
    const L = Math.max(8, Math.min(20, Math.round(8 + Math.max(w, h, d) * 3))), M = Math.max(5, Math.round(L * .6)), P = (i, j) => { const t = Math.PI * j / M, g = 2 * Math.PI * i / L, n = [Math.sin(t) * Math.sin(g), Math.cos(t), Math.sin(t) * Math.cos(g)], z = k || 1, y = Math.sign(n[1]) * Math.abs(n[1]) ** z; return { v: [n[0] * a, y * b, n[2] * c], n: N([n[0] / a, n[1] / b, n[2] / c]), u: [i / L * Math.PI * (a + c) - (a + c) * 1.5, t / Math.PI * h * 1.5] }; };
    for (let j = 0; j < M; j++) for (let i = 0; i < L; i++) q.push([P(i, j), P(i, j + 1), P(i + 1, j + 1), P(i + 1, j)]);
  } else if (f === 'cilindro' || f === 'cono') {
    const L = Math.max(8, Math.min(20, Math.round(8 + Math.max(w, d) * 3))), z = f === 'cono' ? k ?? 0 : k ?? 1, P = (i, y) => { const g = 2 * Math.PI * i / L, s = y > 0 ? z : 1; return { v: [Math.sin(g) * a * s, y * b, Math.cos(g) * c * s], n: N([Math.sin(g) / a, (1 - z) / h, Math.cos(g) / c]), u: [i / L * Math.PI * (a + c) - (a + c) * 1.5, -y * b] }; };
    for (let i = 0; i < L; i++) { q.push([P(i, 1), P(i, -1), P(i + 1, -1), P(i + 1, 1)]); for (const y of z > .02 ? [1, -1] : [-1]) { const A = P(i, y), B = P(i + 1, y), o = { v: [0, y * b, 0], n: [0, y, 0], u: [0, 0] }, t = (e) => ({ v: e.v, n: [0, y, 0], u: [e.v[0], e.v[2]] }); q.push(y > 0 ? [o, t(A), t(B), t(B)] : [o, t(B), t(A), t(A)]); } }
  } else if (f === 'aleta') { // triángulo con grosor: base delante-detrás, punta arriba y hacia atrás (k = cuánto se echa atrás)
    const z = k ?? .5, T = [0, b, -c + z * d * .2], T2 = [0, b, -c - z * d * .25], g = a, A = [0, -b, c], B = [0, -b, -c]; for (const s of [-1, 1]) { const n = [s, .12, 0]; const o = [[g * s, A[1], A[2] * .82], [g * s, B[1], B[2]], [g * s * .25, T2[1], T2[2]], [g * s * .25, T[1], T[2]]]; const us = o.map((v) => [v[2], -v[1]]); if (s < 0) cara(o, [N(n)], us); else cara([...o].reverse(), [N(n)], us.reverse()); }
    const F = [[g, -b, c * .82], [g * .25, b, T[2]], [-g * .25, b, T[2]], [-g, -b, c * .82]]; cara(F, [N([0, .4, 1])], F.map((v) => [v[0], -v[1]])); const E = [[-g, -b, -c], [-g * .25, b, T2[2]], [g * .25, b, T2[2]], [g, -b, -c]]; cara(E, [[0, 0, -1]], E.map((v) => [v[0], -v[1]])); cara([[g * .25, b, T2[2]], [-g * .25, b, T2[2]], [-g * .25, b, T[2]], [g * .25, b, T[2]]], [[0, 1, 0]], [[0, 0], [.1, 0], [.1, .1], [0, .1]]);
  } else if (f === 'ala') { // membrana curva entre el hueso (z = +c) y el borde rasgado; k = puntas
    const n = k || 4, y = 0; for (let i = 0; i < n; i++) for (const s of [1, -1]) { const x0 = -a + w * i / n, x1 = -a + w * (i + 1) / n, xm = (x0 + x1) / 2, z = (x) => -c * (1 - .35 * Math.abs(x) / a), D = -b; const o = [[x0, y, c], [x0, D * .4, z(x0)], [xm, D * .15, z(xm) + d * .22], [xm, y + b * .5, c]], o2 = [[xm, y + b * .5, c], [xm, D * .15, z(xm) + d * .22], [x1, D * .4, z(x1)], [x1, y, c]]; for (const t of [o, o2]) { const us = t.map((v) => [v[0], v[2]]); if (s > 0) cara(t, [[0, 1, 0]], us); else cara([...t].reverse(), [[0, -1, 0]], us.reverse()); } }
  } else throw new Error('forma ' + f);
  const m = MAT.indexOf(p.m); if (m < 0) throw new Error('material ' + p.m); const c1 = rgb(p.c), c2 = p.c2 ? rgb(p.c2) : null, y0 = p.p[1] - b, al = p.a ?? 255;
  const out = q.map((t) => t.map((o) => { const v = gira(o.v, p.r || [0, 0, 0]).map((z, i) => z + p.p[i]), n = gira(o.n, p.r || [0, 0, 0]), y = Math.max(0, Math.min(1, (v[1] - y0) / (h || 1))), s = p.luz ? 1 : .8 + .2 * y, base = c2 ? c1.map((z, i) => c2[i] + (z - c2[i]) * y) : c1; return { v, n, u: o.u, c: base.map((z) => Math.round(Math.min(255, z * s))), a: al }; }));
  return { g: p.g || '', capa: p.luz ? 2 : al < 255 || p.m === 'cristal' || p.m === 'agua' ? 1 : 0, m, q: out };
}
/** uv final dentro de la imagen de materiales. */
export const uv = (m, [u, v]) => { const x = m % LADO, y = Math.floor(m / LADO), e = .06, t = (z) => { z = z / 4 + .5; const f = z - Math.floor(z); return e / 4 + (z >= 0 && z <= 1 ? z : f) * (1 - e / 2); }; return [(x + t(u)) / LADO, (y + t(v)) / LADO]; };
