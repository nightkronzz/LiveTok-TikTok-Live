// Piezas con las que se arman los modelos. El frente mira a +Z.
export const P = (f, g, m, c, p, s, r, x) => ({ f, g, m, c, p, s, r, ...x });
const forma = (f) => (g, m, c, p, s, r, x) => P(f, g, m, c, p, s, r, x);
export const caja = forma('caja'), esf = forma('esfera'), cil = forma('cilindro'), cono = forma('cono'), aleta = forma('aleta'), ala = forma('ala'), torno = forma('torno'), aro = forma('aro'), roca = forma('roca'), gema = forma('gema'), placa = forma('placa');
/** Tubo que pasa por los puntos k = [[x, y, z, radio], …]. */
export const tubo = (g, m, c, k, x) => P('tubo', g, m, c, [0, 0, 0], [1, 1, 1], undefined, { k, ...x });
/** Membrana que sale de o y llega a las puntas t. */
export const vela = (g, m, c, o, t, x) => P('vela', g, m, c, [0, 0, 0], [1, 1, 1], undefined, { ...x, k: { o, t, ...x?.k } });
/** Resplandor que siempre mira a la cámara. */
export const halo = (g, c, p, t, a) => ({ f: 'halo', g, m: 'luz', c, p, s: [t, t, t], a });
const otroLado = ([x, ...q]) => [-x, ...q];
/** La pieza y su reflejo a la derecha; «otro» es el grupo del lado contrario. */
export const par = (o, otro) => [o, { ...o, g: otro ?? o.g, p: otroLado(o.p), r: o.r ? [o.r[0], -o.r[1], -o.r[2]] : undefined, k: o.f === 'tubo' || o.f === 'placa' ? o.k.map(otroLado) : o.f === 'vela' ? { ...o.k, o: otroLado(o.k.o), t: o.k.t.map(otroLado) } : o.k }];
export const fila = (n, f) => Array.from({ length: n }, (_, i) => f(i, n > 1 ? i / (n - 1) : 0)).flat(), luz = { luz: 1 };
export const anillo = (n, r, f, g0 = 0) => fila(n, (i) => { const a = 2 * Math.PI * i / n + g0 * Math.PI / 180; return f(Math.sin(a) * r, Math.cos(a) * r, a * 180 / Math.PI, i); });
export const ojo = (g, c, p, t, r) => [esf(g, 'liso', '#ffffff', p, [t, t * 1.15, t * .5], r), esf(g, 'luz', c, [p[0], p[1], p[2] + t * .16], [t * .62, t * .75, t * .4], r, luz), esf(g, 'liso', '#0b0b12', [p[0], p[1], p[2] + t * .28], [t * .26, t * .55, t * .28], r), esf(g, 'luz', '#ffffff', [p[0] + t * .14, p[1] + t * .2, p[2] + t * .36], [t * .16, t * .16, t * .12], r, luz)];
export const garras = (g, c, p, n, a, s = .16) => fila(n, (i, f) => cono(g, 'hueso', c, [p[0] + (f - .5) * a, p[1], p[2]], [s, s * 2.4, s], [78, 0, 0]));
/** Contorno cerrado suavizado que pasa por los puntos. */
export const suaviza = (p, n = 4) => p.flatMap((b, i) => { const a = p[(i + p.length - 1) % p.length], c = p[(i + 1) % p.length], d = p[(i + 2) % p.length]; return Array.from({ length: n }, (_, j) => { const t = j / n; return [0, 1].map((k) => .5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t * t * t)); }); });
/** Hélice alrededor del eje Y. */
export const helice = (r, y0, y1, v, n, g, fase = 0, r2 = r) => Array.from({ length: n + 1 }, (_, i) => { const f = i / n, a = (fase + f * v) * 2 * Math.PI, q = r + (r2 - r) * f; return [Math.sin(a) * q, y0 + (y1 - y0) * f, Math.cos(a) * q, typeof g === 'function' ? g(f) : g]; });
const PLUMA = [[0, -1], [.42, -.72], [.8, -.1], [.86, .4], [.5, .78], [0, 1], [-.5, .78], [-.86, .4], [-.8, -.1], [-.42, -.72]];
/** Pluma acostada que sale de «b» hacia el ángulo «g» (0 = al frente, 90 = a la izquierda del modelo). */
export const pluma = (gr, m, c, c2, b, l, w, g, x) => { const a = g * Math.PI / 180; return placa(gr, m, c, [b[0] + Math.sin(a) * l / 2, b[1], b[2] + Math.cos(a) * l / 2], [w, l, .07], [90, g, 0], { k: PLUMA, c2, deg: 1, ...x }); };
