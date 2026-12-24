// LiveTok · Códigos QR hechos aquí mismo (ISO 18004: modo byte, corrección M, versiones 1 a 10). No se envía nada a ningún sitio.
'use strict';
(() => {
  // Por versión: [corrección por bloque, [bloques, datos], [bloques, datos]] y posiciones de los cuadros de alineación.
  const V = [null, [10, [1, 16]], [16, [1, 28]], [26, [1, 44]], [18, [2, 32]], [24, [2, 43]], [16, [4, 27]], [18, [4, 31]], [22, [2, 38], [2, 39]], [22, [3, 36], [2, 37]], [26, [4, 43], [1, 44]]];
  const AL = [null, [], [6, 18], [6, 22], [6, 26], [6, 30], [6, 34], [6, 22, 38], [6, 24, 42], [6, 26, 46], [6, 28, 50]];
  const EXP = new Uint8Array(512), LOG = new Uint8Array(256);
  for (let i = 0, x = 1; i < 255; i++) { EXP[i] = EXP[i + 255] = x; LOG[x] = i; x <<= 1; if (x & 256) x ^= 0x11d; }
  const por = (a, b) => a && b ? EXP[LOG[a] + LOG[b]] : 0;
  function correccion(datos, n) {
    let g = [1]; for (let i = 0; i < n; i++) { const h = Array(g.length + 1).fill(0); g.forEach((c, k) => { h[k] ^= c; h[k + 1] ^= por(c, EXP[i]); }); g = h; }
    const r = [...datos, ...Array(n).fill(0)];
    for (let i = 0; i < datos.length; i++) { const c = r[i]; if (c) g.forEach((x, k) => { r[i + k] ^= por(x, c); }); }
    return r.slice(datos.length);
  }
  const bch = (v, gen, n) => { let r = v << n; const L = 31 - Math.clz32(gen); for (let i = 31 - Math.clz32(r || 1); i >= L; i = 31 - Math.clz32(r || 1)) r ^= gen << (i - L); return v << n | r; };
  const MASC = [(y, x) => (y + x) % 2, y => y % 2, (y, x) => x % 3, (y, x) => (y + x) % 3, (y, x) => (Math.floor(y / 2) + Math.floor(x / 3)) % 2, (y, x) => y * x % 2 + y * x % 3, (y, x) => (y * x % 2 + y * x % 3) % 2, (y, x) => ((y + x) % 2 + y * x % 3) % 2];

  /** Devuelve la matriz (true = cuadro oscuro). «fija» obliga a usar una máscara (para las pruebas). */
  function qr(texto, fija) {
    const b = [...new TextEncoder().encode(texto)];
    const caben = v => V[v].slice(1).reduce((a, [n, d]) => a + n * d, 0);
    let v = 1; while (v <= 10 && b.length > caben(v) - (v < 10 ? 2 : 3)) v++;
    if (v > 10) throw new Error('Demasiado largo para un código QR');
    // Datos: modo byte, longitud, contenido, cierre y relleno.
    const bits = []; const mete = (n, k) => { for (let i = k - 1; i >= 0; i--) bits.push(n >> i & 1); };
    mete(4, 4); mete(b.length, v < 10 ? 8 : 16); b.forEach(x => mete(x, 8));
    const total = caben(v) * 8; mete(0, Math.min(4, total - bits.length)); while (bits.length % 8) bits.push(0);
    const datos = []; for (let i = 0; i < bits.length; i += 8) datos.push(parseInt(bits.slice(i, i + 8).join(''), 2)); for (let i = 0; datos.length < total / 8; i++) datos.push(i % 2 ? 17 : 236);
    const bloques = []; let p = 0; for (const [n, d] of V[v].slice(1)) for (let i = 0; i < n; i++) { bloques.push(datos.slice(p, p + d)); p += d; }
    const cor = bloques.map(x => correccion(x, V[v][0])), sec = [];
    for (let i = 0; i < Math.max(...bloques.map(x => x.length)); i++) for (const x of bloques) if (i < x.length) sec.push(x[i]);
    for (let i = 0; i < V[v][0]; i++) for (const x of cor) sec.push(x[i]);
    // Dibujos fijos.
    const N = 17 + 4 * v, m = Array.from({ length: N }, () => Array(N).fill(null));
    const pon = (y, x, c) => { if (y >= 0 && x >= 0 && y < N && x < N) m[y][x] = c; };
    for (const [Y, X] of [[0, 0], [0, N - 7], [N - 7, 0]]) for (let y = -1; y < 8; y++) for (let x = -1; x < 8; x++) { const d = Math.max(Math.abs(y - 3), Math.abs(x - 3)); pon(Y + y, X + x, d !== 2 && d !== 4); }
    for (const y of AL[v]) for (const x of AL[v]) if (m[y][x] === null) for (let a = -2; a < 3; a++) for (let c = -2; c < 3; c++) pon(y + a, x + c, Math.max(Math.abs(a), Math.abs(c)) !== 1);
    for (let i = 8; i < N - 8; i++) { if (m[6][i] === null) m[6][i] = i % 2 === 0; if (m[i][6] === null) m[i][6] = i % 2 === 0; }
    const formato = mk => { const f = bch(mk, 0x537, 10) ^ 0x5412; for (let i = 0; i < 15; i++) { const c = !!(f >> i & 1); m[i < 6 ? i : i < 8 ? i + 1 : N - 15 + i][8] = c; m[8][i < 8 ? N - 1 - i : i < 9 ? 7 : 14 - i] = c; } m[N - 8][8] = true; };
    formato(0);
    if (v > 6) { const f = bch(v, 0x1f25, 12); for (let i = 0; i < 18; i++) { const c = !!(f >> i & 1), y = Math.floor(i / 3), x = i % 3 + N - 11; m[y][x] = c; m[x][y] = c; } }
    // Los datos suben y bajan en columnas de dos.
    const hueco = m.map(f => f.map(c => c === null)); let k = 0;
    for (let x = N - 1, sube = true; x > 0; x -= 2, sube = !sube) { if (x === 6) x--; for (let i = 0; i < N; i++) { const y = sube ? N - 1 - i : i; for (const c of [x, x - 1]) if (hueco[y][c]) { m[y][c] = !!(sec[k >> 3] >> 7 - (k & 7) & 1); k++; } } }
    const base = m.map(f => [...f]);
    const con = mk => { formato(mk); for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) if (hueco[y][x]) m[y][x] = base[y][x] !== (MASC[mk](y, x) === 0); return m.map(f => [...f]); };
    if (fija != null) return con(fija);
    let mejor = null, menos = Infinity; for (let i = 0; i < 8; i++) { const r = con(i), q = pena(r); if (q < menos) { menos = q; mejor = r; } } return mejor;
  }
  function pena(m) {
    const N = m.length; let s = 0, os = 0;
    for (const f of [m, m[0].map((_, x) => m.map(r => r[x]))]) for (const r of f) {
      let n = 1; for (let i = 1; i <= N; i++) { if (i < N && r[i] === r[i - 1]) n++; else { if (n >= 5) s += n - 2; n = 1; } }
      const t = r.map(Number).join(''); for (const z of ['10111010000', '00001011101']) for (let i = t.indexOf(z); i >= 0; i = t.indexOf(z, i + 1)) s += 40;
    }
    for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { if (m[y][x]) os++; if (y && x && m[y][x] === m[y - 1][x] && m[y][x] === m[y][x - 1] && m[y][x] === m[y - 1][x - 1]) s += 3; }
    return s + Math.floor(Math.abs(os * 20 - N * N * 10) / (N * N)) * 10;
  }
  /** El código como dibujo, siempre oscuro sobre blanco para que lo lea cualquier cámara. */
  qr.svg = texto => {
    const m = qr(texto), N = m.length + 8, s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'), p = document.createElementNS('http://www.w3.org/2000/svg', 'path'), f = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    s.setAttribute('viewBox', `0 0 ${N} ${N}`); s.setAttribute('role', 'img'); s.setAttribute('aria-label', 'Código QR'); s.setAttribute('shape-rendering', 'crispEdges');
    f.setAttribute('d', `M0 0h${N}v${N}h-${N}z`); f.setAttribute('fill', '#fff'); p.setAttribute('fill', '#000');
    p.setAttribute('d', m.flatMap((r, y) => r.map((c, x) => c ? `M${x + 4} ${y + 4}h1v1h-1z` : '')).join('')); s.append(f, p); return s;
  };
  window.LT_QR = qr;
})();
