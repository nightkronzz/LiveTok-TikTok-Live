// Los dos personajes de «Chicas contra chicos»: esqueleto, animaciones y dibujo. Todo se calcula en cada fotograma, así que
// va tan fluido como la pantalla. Medidas en unidades propias: el suelo es y = 0, miden unas 100 de alto y miran a la derecha.
// Si existen imágenes en overlay/duelo/ (ver IMAGENES), se usan en lugar del dibujo, con el mismo movimiento.
'use strict';
const Luchadores = (() => {
  const { sin, cos, PI, min, max, abs, hypot, atan2, acos, exp, floor, random } = Math, TAU = PI * 2;
  const mezcla = (a, b, k) => a + (b - a) * k, tope = (x, a, b) => max(a, min(b, x));
  const suave = k => k * k * (3 - 2 * k), sale = k => 1 - (1 - k) ** 3, rebote = k => 1 + 2.7 * (k - 1) ** 3 + 1.7 * (k - 1) ** 2, entra = k => k * k * k;
  const CURVAS = { suave, sale, rebote, entra, recta: k => k };

  // ---------- posturas ----------
  // h cadera · t torso · c cabeza · m mano de delante y n mano de detrás (desde el pecho) · p pie de delante y q pie de detrás (x, y, giro) · s aplastar · g de frente (1) o de espaldas (-1) · r voltereta
  const CAMPOS = ['hx', 'hy', 't', 'c', 'mx', 'my', 'nx', 'ny', 'px', 'py', 'pa', 'qx', 'qy', 'qa', 's', 'g', 'r'];
  const BASE = { hx: 0, hy: -33, t: .1, c: -.04, mx: 15, my: -5, nx: 9, ny: -2, px: 11, py: 0, pa: 0, qx: -12, qy: 0, qa: 0, s: 1, g: 1, r: 0 };
  const P = o => ({ ...BASE, ...o });
  // Cada animación: [segundo, postura, cara, curva]. «golpe» es el momento en el que alcanza al rival.
  const CLIPS = {
    patada: { golpe: .2, k: [[.09, P({ hx: -4, hy: -31, t: -.16, mx: 10, my: -4, nx: 12, ny: -4, px: 2, py: -16, pa: -.3, s: .96 }), 'ataca', 'sale'], [.2, P({ hx: 9, hy: -36, t: -.46, c: .3, mx: -4, my: 5, nx: 12, ny: 2, px: 46, py: -55, pa: -1.1, qx: -3, s: 1.03 }), 'ataca', 'sale'], [.34, P({ hx: 9, hy: -35, t: -.42, c: .26, mx: -5, my: 6, nx: 12, ny: 2, px: 45, py: -53, pa: -1.1, qx: -3 }), 'ataca'], [.6, BASE, 'normal']] },
    giro: { golpe: .3, k: [[.1, P({ hx: -5, hy: -28, t: .2, g: .5, mx: 4, my: 3, nx: 12, ny: 2, px: 4, qx: -8, s: .93 }), 'ataca', 'sale'], [.2, P({ hx: 4, hy: -40, t: -.1, g: -1, mx: 8, my: 6, nx: 8, ny: 6, px: 4, py: -10, qx: -4, qy: -4 }), 'ataca'], [.3, P({ hx: 12, hy: -42, t: -.5, c: .35, g: 1, mx: -8, my: 2, nx: 6, ny: 8, px: 50, py: -58, pa: -1.2, qx: 4, qy: -6, qa: .4 }), 'ataca', 'sale'], [.42, P({ hx: 11, hy: -37, t: -.42, c: .3, mx: -7, my: 3, nx: 7, ny: 8, px: 47, py: -52, pa: -1.2, qx: 2 }), 'ataca'], [.68, BASE, 'normal']] },
    palmas: { golpe: .13, otro: .32, k: [[.06, P({ hx: -2, t: .02, mx: 6, my: 0, nx: 12, ny: -4 }), 'ataca'], [.13, P({ hx: 8, hy: -32, t: .3, c: -.2, mx: 33, my: -4, nx: 4, ny: 1, px: 18, qx: -14 }), 'ataca', 'sale'], [.23, P({ hx: 6, hy: -33, t: .14, mx: 8, my: 0, nx: 8, ny: -2, px: 18, qx: -10 }), 'ataca'], [.32, P({ hx: 13, hy: -32, t: .42, c: -.3, mx: 5, my: 1, nx: 37, ny: -6, px: 21, qx: -14, qa: .3 }), 'ataca', 'sale'], [.44, P({ hx: 12, hy: -32, t: .38, c: -.26, mx: 6, my: 1, nx: 34, ny: -6, px: 21, qx: -13 }), 'ataca'], [.68, BASE, 'normal']] },
    punos: { golpe: .12, otro: .3, k: [[.05, P({ hx: -3, t: -.02, mx: 5, my: -2, nx: 10, ny: -6 }), 'ataca'], [.12, P({ hx: 9, hy: -31, t: .34, c: -.24, mx: 35, my: -7, nx: 6, ny: -5, px: 20, qx: -14 }), 'ataca', 'sale'], [.21, P({ hx: 5, hy: -32, t: .1, mx: 9, my: -4, nx: 2, ny: 0, px: 20, qx: -12 }), 'ataca'], [.3, P({ hx: 14, hy: -30, t: .5, c: -.36, mx: 6, my: -4, nx: 38, ny: -8, px: 23, qx: -15, qa: .4 }), 'ataca', 'sale'], [.42, P({ hx: 13, hy: -31, t: .46, c: -.32, mx: 7, my: -4, nx: 35, ny: -8, px: 23, qx: -14, qa: .3 }), 'ataca'], [.66, BASE, 'normal']] },
    gancho: { golpe: .24, k: [[.13, P({ hx: 2, hy: -24, t: .4, c: -.2, mx: 6, my: 15, nx: 12, ny: 3, px: 14, qx: -10, s: .88 }), 'ataca', 'sale'], [.24, P({ hx: 13, hy: -47, t: -.14, c: .16, mx: 27, my: -33, nx: 4, ny: 4, px: 16, py: -12, pa: .5, qx: 2, qy: -16, qa: .7, s: 1.08 }), 'ataca', 'sale'], [.38, P({ hx: 12, hy: -46, t: -.2, c: .2, mx: 22, my: -36, nx: 2, ny: 5, px: 15, py: -11, pa: .4, qx: 0, qy: -14, qa: .6, s: 1.04 }), 'ataca'], [.52, P({ hx: 8, hy: -27, t: .2, px: 14, qx: -8, s: .9 }), 'normal', 'entra'], [.72, BASE, 'normal']] },
    voladora: { golpe: .28, k: [[.12, P({ hx: -8, hy: -24, t: .3, c: -.1, mx: -2, my: 8, nx: -6, ny: 6, px: 6, qx: -16, s: .88 }), 'ataca', 'sale'], [.28, P({ hx: 17, hy: -52, t: -.55, c: .4, mx: -9, my: 2, nx: 9, ny: 9, px: 57, py: -50, pa: -1.35, qx: 12, qy: -30, qa: .9 }), 'ataca', 'sale'], [.42, P({ hx: 16, hy: -46, t: -.5, c: .34, mx: -8, my: 2, nx: 9, ny: 9, px: 54, py: -44, pa: -1.3, qx: 10, qy: -24, qa: .8 }), 'ataca'], [.56, P({ hx: 8, hy: -26, t: .22, px: 16, qx: -8, s: .9 }), 'normal', 'entra'], [.76, BASE, 'normal']] },
    superchica: { golpe: .62, super: 1, k: [[.2, P({ hx: -5, hy: -23, t: .34, c: -.1, mx: 5, my: 9, nx: -4, ny: 10, px: 8, qx: -13, s: .84 }), 'ataca', 'sale'], [.38, P({ hx: 2, hy: -74, t: -.05, g: -1, mx: 25, my: -20, nx: -25, ny: -20, px: 5, py: -44, pa: .6, qx: -4, qy: -46, qa: .7, s: 1.1 }), 'ataca', 'sale'], [.5, P({ hx: 8, hy: -80, t: -.35, c: .2, g: 1, r: -.2, mx: -24, my: -10, nx: 24, ny: -8, px: 26, py: -98, pa: -1.7, qx: 2, qy: -52, qa: .6, s: 1.05 }), 'ataca', 'suave'], [.62, P({ hx: 16, hy: -40, t: -.42, c: .35, mx: -13, my: -4, nx: 9, ny: 4, px: 56, py: -46, pa: -.7, qx: 6, qy: -5, qa: .3 }), 'ataca', 'entra'], [.86, P({ hx: 15, hy: -36, t: -.38, c: .3, mx: -12, my: -3, nx: 10, ny: 4, px: 54, py: -44, pa: -.7, qx: 5 }), 'ataca'], [1.16, BASE, 'feliz']] },
    superchico: { golpe: .6, super: 1, k: [[.16, P({ hx: -9, hy: -27, t: -.18, c: .1, mx: 13, my: -3, nx: -16, ny: 3, px: 9, qx: -20, s: .92 }), 'ataca', 'sale'], [.5, P({ hx: -13, hy: -25, t: -.3, c: .2, mx: 15, my: -5, nx: -21, ny: 2, px: 8, qx: -24, s: .9 }), 'ataca', 'recta'], [.6, P({ hx: 24, hy: -31, t: .62, c: -.45, mx: -9, my: 3, nx: 44, ny: -7, px: 36, qx: -10, qa: .7, s: 1.04 }), 'ataca', 'sale'], [.86, P({ hx: 23, hy: -31, t: .56, c: -.4, mx: -8, my: 4, nx: 41, ny: -7, px: 36, qx: -9, qa: .6 }), 'ataca'], [1.16, BASE, 'feliz']] },
    golpe: { k: [[.07, P({ hx: -7, hy: -33, t: -.36, c: -.34, mx: 16, my: 3, nx: 13, ny: 8, px: 12, qx: -17, s: .97 }), 'duele', 'sale'], [.2, P({ hx: -8, hy: -30, t: -.2, c: -.1, mx: 13, my: 4, nx: 10, ny: 7, px: 10, qx: -18 }), 'duele'], [.46, BASE, 'normal']] },
    golpazo: { k: [[.09, P({ hx: -15, hy: -44, t: -.7, c: -.45, mx: 22, my: 0, nx: 18, ny: 8, px: 18, py: -15, pa: -.7, qx: -2, qy: -13, qa: -.6 }), 'duele', 'sale'], [.26, P({ hx: -21, hy: -42, t: -.85, c: -.3, mx: 22, my: 2, nx: 20, ny: 9, px: 12, py: -17, pa: -.8, qx: -8, qy: -15, qa: -.7 }), 'duele'], [.42, P({ hx: -16, hy: -21, t: -.3, c: .2, mx: 8, my: 14, nx: -10, ny: 13, px: 4, pa: -.2, qx: -24, s: .86 }), 'duele', 'entra'], [.68, P({ hx: -8, hy: -28, t: .24, c: .06, mx: 12, my: 6, nx: 6, ny: 8 }), 'miedo'], [.95, BASE, 'normal']] },
    carga: { k: [[.18, P({ hx: -3, hy: -23, t: .36, c: -.1, mx: 7, my: 12, nx: -2, ny: 12, px: 10, qx: -14, s: .86 }), 'ataca', 'sale'], [.62, P({ hx: -3, hy: -22, t: .42, c: -.16, mx: 5, my: 13, nx: -4, ny: 13, px: 10, qx: -14, s: .84 }), 'ataca']] },
    burla: { k: [[.2, P({ hx: 2, hy: -34, t: -.08, c: .1, mx: 24, my: -10, nx: -7, ny: 11, px: 12 }), 'guino', 'rebote'], [.34, P({ hx: 2, t: -.08, c: .16, mx: 21, my: -15, nx: -7, ny: 11, px: 12 }), 'guino'], [.48, P({ hx: 2, t: -.08, c: .08, mx: 25, my: -9, nx: -7, ny: 11, px: 12 }), 'guino'], [.62, P({ hx: 2, t: -.08, c: .16, mx: 21, my: -15, nx: -7, ny: 11, px: 12 }), 'guino'], [.95, BASE, 'normal']] },
  };
  const ATAQUES = { chica: ['patada', 'giro', 'palmas'], chico: ['punos', 'gancho', 'voladora'] };

  /** Movimiento continuo cuando no está pegando: en guardia, al borde del abismo o celebrando. */
  function reposo(modo, t, quien, prisa) {
    if (modo === 'borde') { const a = t * 13, b = sin(t * 5.2); return [P({ hx: -4 + b * 2.4, hy: -32 + abs(sin(t * 10.4)) * 1.6, t: -.34 + b * .13, c: .16 - b * .16, mx: 9 + cos(a) * 11, my: -10 + sin(a) * 11, nx: -7 - cos(a + .8) * 10, ny: -8 + sin(a + .8) * 11, px: 6 + b * 1.6, py: min(0, -5 * sin(t * 10.4)), pa: -.12, qx: -8, qy: min(0, 5 * sin(t * 10.4)), qa: -.25 }), 'miedo']; }
    if (modo === 'festeja') {
      const b = t * 7.6, y = abs(sin(b)), k = 1 - y;
      return quien === 'chica' ? [P({ hx: sin(b / 2) * 3, hy: -32 - y * 12, t: sin(b / 2) * .1, c: -sin(b / 2) * .14, mx: 35 - y * 3, my: -13 - y * 8, nx: -27, ny: -14 - y * 9, px: 6, py: -y * 12, pa: y * .4, qx: -7, qy: -y * (10 + 5 * sin(b / 2)), qa: y * .8, s: 1 - k ** 6 * .12 }), 'feliz']
        : [P({ hx: 0, hy: -31 - y * 5, t: sin(b / 2) * .14, c: -sin(b / 2) * .1, mx: 29, my: -7 + sin(b) * 6, nx: -24, ny: -8 - sin(b) * 6, px: 10, py: -max(0, sin(b)) * 5, qx: -11, qy: -max(0, -sin(b)) * 5, s: 1 - k ** 6 * .08 }), 'feliz'];
    }
    // En guardia: saltitos de boxeo. Ella rebota ligera; él se balancea de lado a lado.
    const v = t * (quien === 'chica' ? 6.4 : 5.2) * prisa, y = abs(sin(v)), w = sin(v);
    return quien === 'chica' ? [P({ hx: w * 1.8, hy: -33 - y * 3.4, t: .1 + w * .03, c: -.04 - w * .04, mx: 15 + w * 1.6, my: -5 + y * 1.8, nx: 9 - w * 1.4, ny: -2 + y * 1.4, px: 11, py: -y * 2.6, pa: y * .1, qx: -12, qy: -y * 1.6, qa: y * .22, s: .985 + y * .03 }), null]
      : [P({ hx: w * 3.4, hy: -32 + abs(cos(v)) * -2.2, t: .13 + w * .075, c: -.06 - w * .06, mx: 15 + w * 2.6, my: -6 - w * 1.6, nx: 8 + w * 2, ny: -4 + w * 2, px: 12, py: -max(0, w) * 1.6, qx: -13, qy: -max(0, -w) * 1.6, qa: max(0, -w) * .12, s: 1 }), null];
  }

  // ---------- colores ----------
  const QUIEN = {
    chica: { piel: ['#ffe0c7', '#f6b98f', '#d98a62'], pelo: ['#a4562c', '#6a2f18', '#3a170d'], iris: ['#c98a4a', '#6b3714'], ropa: ['#ff6fb8', '#ee2f8d', '#a8125f'], ropa2: ['#ffffff', '#ffd9ec', '#e9a5ca'], pierna: ['#6a4a9c', '#43296f', '#281546'], zapato: ['#ffffff', '#ffe3f1', '#f05aa5'], guante: ['#ffa3d2', '#ff4fa3', '#b81f6c'], fx: '#ff5fb0' },
    chico: { piel: ['#ffdcbd', '#efae82', '#c97c52'], pelo: ['#5d4332', '#38261b', '#1c110b'], iris: ['#6aa7d8', '#22527e'], ropa: ['#59b8ff', '#1f86e6', '#0f4f9b'], ropa2: ['#ffffff', '#d7efff', '#9fc9ea'], pierna: ['#5b667c', '#39424f', '#1f252e'], zapato: ['#ffffff', '#e1f4ff', '#22b4ee'], guante: ['#8fe0ff', '#26b3f2', '#0d6da6'], fx: '#39c3ff' },
  };

  // ---------- dibujo ----------
  /** Codo o rodilla: dónde queda la articulación entre dos puntos. Si no llega, se estira un poco como en los dibujos. */
  function dobla(ax, ay, bx, by, l1, l2, signo) {
    let dx = bx - ax, dy = by - ay, d = max(.01, hypot(dx, dy)); const m = d > (l1 + l2) * .995 ? d / ((l1 + l2) * .995) : 1; l1 *= m; l2 *= m;
    const a = atan2(dy, dx), k = acos(tope((l1 * l1 + d * d - l2 * l2) / (2 * l1 * d), -1, 1)) * signo;
    return [ax + cos(a + k) * l1, ay + sin(a + k) * l1];
  }
  /** Brazo o pierna redondeado, con sombra por debajo y luz por encima. */
  function tubo(c, pts, g1, g2, col) {
    const [ax, ay, bx, by, cx, cy] = pts; c.lineCap = c.lineJoin = 'round';
    const traza = (w, color, ox = 0, oy = 0) => { c.strokeStyle = color; c.lineWidth = w; c.beginPath(); c.moveTo(ax + ox, ay + oy); c.quadraticCurveTo(bx + ox + (bx - (ax + cx) / 2) * .5, by + oy + (by - (ay + cy) / 2) * .5, cx + ox, cy + oy); c.stroke(); };
    traza(g1 + 1.3, col[2]); traza(g1, col[1], .2, -.3); c.globalAlpha *= .55; traza(g2, col[0], g1 * .1, -g1 * .2); c.globalAlpha /= .55;
  }
  const bola = (c, x, y, r, col, ry = r) => { const g = c.createRadialGradient(x + r * .3, y - ry * .45, r * .1, x, y, r * 1.15); g.addColorStop(0, col[0]); g.addColorStop(.6, col[1]); g.addColorStop(1, col[2]); c.fillStyle = g; c.beginPath(); c.ellipse(x, y, r, ry, 0, 0, TAU); c.fill(); };
  const vert = (c, y1, y2, col, m = .5) => { const g = c.createLinearGradient(3, y1, -3, y2); g.addColorStop(0, col[0]); g.addColorStop(m, col[1]); g.addColorStop(1, col[2]); return g; };
  function zapato(c, x, y, a, col) {
    c.save(); c.translate(x, y); c.rotate(a);
    c.fillStyle = col[2]; c.beginPath(); c.roundRect(-6.6, -2.3, 17.2, 3.4, 1.7); c.fill();
    c.fillStyle = vert(c, -10, -1, [col[0], col[1], '#c9c3d6'], .62); c.beginPath(); c.moveTo(-6, -2); c.bezierCurveTo(-7, -9.5, -3.5, -11, .5, -10.5); c.bezierCurveTo(3, -10, 3.5, -7.2, 7, -6.3); c.bezierCurveTo(10.5, -5.4, 10.8, -3.5, 10.4, -2); c.closePath(); c.fill();
    c.strokeStyle = col[2]; c.lineWidth = 1.5; c.lineCap = 'round'; c.beginPath(); c.moveTo(-3.5, -3.6); c.quadraticCurveTo(1, -3.4, 3.2, -7.3); c.stroke();
    c.strokeStyle = 'rgba(90,80,120,.45)'; c.lineWidth = .8; c.beginPath(); c.moveTo(2.6, -8.7); c.lineTo(5, -9.3); c.moveTo(4.3, -7.4); c.lineTo(6.7, -7.9); c.stroke();
    c.restore();
  }
  function mano(c, x, y, a, q, r = 5.6) {
    c.save(); c.translate(x, y); c.rotate(a);
    c.fillStyle = q.guante[2]; c.beginPath(); c.roundRect(-r * .8, -r * 1.45, r * 1.6, r * .8, 1.4); c.fill(); c.fillStyle = '#fff'; c.fillRect(-r * .78, -r * 1.2, r * 1.56, r * .24);
    bola(c, 0, 0, r, q.guante, r * .95); c.fillStyle = q.guante[1]; c.beginPath(); c.ellipse(r * .55, -r * .3, r * .36, r * .5, .5, 0, TAU); c.fill();
    c.fillStyle = 'rgba(255,255,255,.55)'; c.beginPath(); c.ellipse(r * .12, -r * .45, r * .36, r * .17, -.5, 0, TAU); c.fill(); c.restore();
  }
  const estrella = (c, x, y, r, n = 5, d = .48, a = -PI / 2) => { c.beginPath(); for (let i = 0; i < n * 2; i++) { const z = i % 2 ? r * d : r, k = a + i * PI / n; c.lineTo(x + cos(k) * z, y + sin(k) * z); } c.closePath(); };
  const rayo = (c, x, y, r) => { c.beginPath(); for (const [a, b] of [[.15, -1], [-.62, .16], [-.06, .16], [-.2, 1], [.62, -.24], [.06, -.24], [.42, -1]]) c.lineTo(x + a * r, y + b * r); c.closePath(); };

  function ojo(c, x, y, rx, ry, q, cara, px, chica) {
    if (cara === 'duele') { c.strokeStyle = '#3a1c14'; c.lineWidth = 1.7; c.lineCap = c.lineJoin = 'round'; c.beginPath(); const s = x > 7 ? 1 : -1; c.moveTo(x + s * 3, y - 3); c.lineTo(x - s * 2.2, y); c.lineTo(x + s * 3, y + 3); c.stroke(); return; }
    if (cara === 'feliz' || (cara === 'guino' && x < 7)) { c.strokeStyle = '#3a1c14'; c.lineWidth = 1.9; c.lineCap = 'round'; c.beginPath(); c.arc(x, y + 2.3, rx * .92, PI * 1.12, PI * 1.88); c.stroke(); return; }
    const m = cara === 'miedo' ? 1.14 : 1; rx *= m; ry *= m;
    c.save(); c.beginPath(); c.ellipse(x, y, rx, ry, 0, 0, TAU); c.fillStyle = '#fff'; c.fill(); c.clip();
    const g = c.createLinearGradient(0, y - ry, 0, y - ry * .2); g.addColorStop(0, 'rgba(120,90,130,.5)'); g.addColorStop(1, 'rgba(120,90,130,0)');
    const ir = cara === 'miedo' ? rx * .56 : rx * .86, ix = x + px, iy = y + .5, i = c.createRadialGradient(ix, iy + ir * .5, ir * .1, ix, iy, ir); i.addColorStop(0, q.iris[0]); i.addColorStop(1, q.iris[1]);
    c.fillStyle = i; c.beginPath(); c.ellipse(ix, iy, ir, ir * 1.14, 0, 0, TAU); c.fill(); c.fillStyle = '#1a0d0a'; c.beginPath(); c.ellipse(ix, iy, ir * .5, ir * .6, 0, 0, TAU); c.fill();
    c.fillStyle = g; c.fillRect(x - rx, y - ry, rx * 2, ry); c.fillStyle = '#fff'; c.beginPath(); c.arc(ix + ir * .34, iy - ir * .48, ir * .32, 0, TAU); c.arc(ix - ir * .4, iy + ir * .5, ir * .15, 0, TAU); c.fill(); c.restore();
    c.strokeStyle = '#2c1410'; c.lineCap = 'round'; c.lineWidth = chica ? 2 : 1.6; c.beginPath(); c.ellipse(x, y, rx, ry, 0, PI * 1.1, PI * 1.93); c.stroke();
    if (chica) { c.lineWidth = 1.2; c.beginPath(); c.moveTo(x - rx * .9, y - ry * .42); c.lineTo(x - rx * 1.42, y - ry * .74); c.moveTo(x - rx * .66, y - ry * .74); c.lineTo(x - rx * 1.05, y - ry * 1.12); c.stroke(); }
  }
  function boca(c, cara, y) {
    c.lineCap = 'round'; c.strokeStyle = '#7a2f26';
    const abierta = (x, y, w, h, lengua) => { c.save(); c.fillStyle = '#6d1a22'; c.beginPath(); c.moveTo(x - w, y - h * .35); c.quadraticCurveTo(x, y - h * .62, x + w, y - h * .45); c.quadraticCurveTo(x + w * .9, y + h, x, y + h); c.quadraticCurveTo(x - w * .95, y + h, x - w, y - h * .35); c.fill(); c.clip(); c.fillStyle = '#fff'; c.fillRect(x - w, y - h * .8, w * 2, h * .62); if (lengua) { c.fillStyle = '#f2727d'; c.beginPath(); c.ellipse(x, y + h * .95, w * .7, h * .5, 0, 0, TAU); c.fill(); } c.restore(); };
    if (cara === 'ataca') abierta(8.2, y, 4, 4, true); else if (cara === 'feliz' || cara === 'guino') abierta(8, y - .6, 4.7, 4.2, true);
    else if (cara === 'duele') { c.fillStyle = '#6d1a22'; c.beginPath(); c.ellipse(8.2, y + .4, 3.2, 2.7, 0, 0, TAU); c.fill(); }
    else if (cara === 'miedo') { c.fillStyle = '#fff'; c.lineWidth = 1.1; c.beginPath(); c.roundRect(4, y - 2, 8.6, 4.2, 1.8); c.fill(); c.stroke(); c.lineWidth = .7; c.beginPath(); for (const x of [6.2, 8.4, 10.6]) { c.moveTo(x, y - 1.9); c.lineTo(x, y + 2); } c.moveTo(4.2, y); c.lineTo(12.4, y); c.stroke(); }
    else { c.lineWidth = 1.5; c.beginPath(); c.moveTo(5, y - .4); c.quadraticCurveTo(8.4, y + 2.5, 11.6, y - 1); c.stroke(); }
  }
  /** La cabeza, con su centro en (0, 0). También se usa para las fichas del marcador. */
  function cabeza(c, quien, cara, mira = 0, t = 0, detras = false) {
    const q = QUIEN[quien], chica = quien === 'chica'; cara ||= 'normal';
    // Pelo de detrás.
    c.fillStyle = q.pelo[2]; c.beginPath(); if (chica) c.ellipse(-4, -1, 21.5, 21, -.1, 0, TAU); else c.ellipse(-4, -3, 21, 19, -.15, 0, TAU); c.fill();
    if (detras) { c.fillStyle = vert(c, -24, 18, q.pelo, .4); c.beginPath(); c.ellipse(1, -1.5, 20.5, chica ? 21 : 19, 0, 0, TAU); c.fill(); } else {
    // Cara.
    const g = c.createRadialGradient(9, -8, 2, 0, 1, 25); g.addColorStop(0, q.piel[0]); g.addColorStop(.62, q.piel[1]); g.addColorStop(1, q.piel[2]); c.fillStyle = g;
    c.beginPath(); c.moveTo(-17, -4); c.bezierCurveTo(-18, -20, -6, -21, 3, -21); c.bezierCurveTo(14, -21, 19.5, -12, 19, -1); c.bezierCurveTo(19, 5, 18.5, 9, 14, 14); c.bezierCurveTo(10, 18.5, 3, 19.5, -3, 17); c.bezierCurveTo(-11, 14, -16.5, 7, -17, -4); c.fill();
    // Oreja.
    bola(c, -13.5, 3, 4.2, q.piel, 5); c.fillStyle = q.piel[2]; c.globalAlpha *= .55; c.beginPath(); c.ellipse(-13.2, 3.2, 1.9, 2.8, 0, 0, TAU); c.fill(); c.globalAlpha /= .55;
    // Colorete, ojos, cejas, nariz y boca.
    c.fillStyle = chica ? 'rgba(255,90,120,.34)' : 'rgba(255,110,80,.24)'; c.beginPath(); c.ellipse(-2.5, 8.8, 4.2, 2.6, 0, 0, TAU); c.ellipse(15.5, 8, 2.6, 2.3, 0, 0, TAU); c.fill();
    const p = (t % 3.7) / 3.7 > .965 && cara === 'normal' ? 'feliz' : cara; // parpadeo
    ojo(c, 1.5, 1, 4.7, chica ? 6.3 : 5.7, q, p, .8 + mira, chica); ojo(c, 13.3, .6, 3.5, chica ? 5.9 : 5.3, q, p, .5 + mira * .8, false);
    const cj = cara === 'ataca' ? [2.2, -2.6] : cara === 'miedo' ? [-2.6, 1.6] : cara === 'duele' ? [1.2, -1.2] : cara === 'normal' ? [.7, -.9] : [-.7, -.5], sube = cara === 'miedo' || cara === 'feliz' ? -1.8 : 0;
    c.strokeStyle = q.pelo[chica ? 1 : 2]; c.lineWidth = chica ? 1.7 : 2.6; c.lineCap = 'round'; c.beginPath(); c.moveTo(-3.2, -8.3 - cj[0] * .6 + sube); c.quadraticCurveTo(1.5, -10.4 + sube, 5.6, -8 + cj[0] + sube); c.moveTo(10.6, -8 + cj[0] + sube); c.quadraticCurveTo(13.5, -10 + sube, 16.6, -8.6 + cj[1] * .5 + sube); c.stroke();
    c.strokeStyle = q.piel[2]; c.lineWidth = 1.3; c.beginPath(); c.moveTo(9.3, 5.7); c.quadraticCurveTo(10.9, 6.7, 10.6, 5); c.stroke(); boca(c, cara, 11);
    }
    if (chica) {
      // Flequillo ladeado, mechón y diadema con estrella.
      if (!detras) { c.fillStyle = vert(c, -24, 2, q.pelo, .55);
      c.beginPath(); c.moveTo(-19.5, 5); c.bezierCurveTo(-25, -14, -13, -27, 3, -25.5); c.bezierCurveTo(15, -25, 23, -15, 20.6, -3); c.bezierCurveTo(20, -9.5, 17, -13, 13.5, -14.5); c.bezierCurveTo(8, -10, -3, -8.6, -8.5, -9.5); c.bezierCurveTo(-10.5, -5, -10.2, 1, -11.5, 8); c.bezierCurveTo(-13.5, 14, -17.5, 13, -19.5, 5); c.fill();
      c.fillStyle = q.pelo[1]; c.beginPath(); c.moveTo(-13, -4); c.bezierCurveTo(-10, 4, -11, 12, -15, 19 + sin(t * 3)); c.bezierCurveTo(-18, 13, -18.5, 4, -16.5, -4); c.fill();
      c.strokeStyle = 'rgba(255,205,160,.5)'; c.lineWidth = 2; c.beginPath(); c.moveTo(-14.5, -11); c.quadraticCurveTo(-8, -20.5, 4, -20.8); c.stroke(); }
      c.strokeStyle = '#ff3d97'; c.lineWidth = 3; c.beginPath(); c.moveTo(-17, -9.5); c.quadraticCurveTo(-13, -23.5, 1, -26); c.stroke(); c.strokeStyle = 'rgba(255,255,255,.65)'; c.lineWidth = .9; c.beginPath(); c.moveTo(-16.6, -11.5); c.quadraticCurveTo(-12.5, -23.4, -1, -25.9); c.stroke();
      c.fillStyle = '#ffd84a'; estrella(c, -12.8, -17.5, 5); c.fill(); c.strokeStyle = '#e09a12'; c.lineWidth = .8; c.stroke();
    } else {
      // Cinta de luchador y pelo de punta.
      c.strokeStyle = '#1578d4'; c.lineWidth = 5.2; c.beginPath(); c.moveTo(-17.6, -7); c.quadraticCurveTo(2, -16.5, 19.4, -8); c.stroke(); c.strokeStyle = 'rgba(255,255,255,.5)'; c.lineWidth = 1; c.beginPath(); c.moveTo(-16, -9.6); c.quadraticCurveTo(2, -18.2, 18.4, -10); c.stroke();
      c.fillStyle = '#ffe45c'; rayo(c, 8.5, -12, 3.3); c.fill();
      c.fillStyle = vert(c, -34, -6, q.pelo, .5); c.beginPath(); c.moveTo(-19, 4);
      for (const [x, y, a, b] of [[-27, -4, -19, -8], [-31, -17, -19, -16], [-25, -30, -11, -23], [-10, -37, -2, -25], [8, -38, 8, -25], [22, -32, 16, -21], [27, -20, 19.5, -11]]) { c.quadraticCurveTo((x + a) / 2 - 4, (y + b) / 2 + 2, x, y); c.quadraticCurveTo(x * .82 + a * .18, y * .8 + b * .1, a, b); }
      c.bezierCurveTo(10, -18.5, -8, -18.5, -16.5, -9.5); c.bezierCurveTo(-14, -4, -14, 0, -15.5, 7); c.closePath(); c.fill();
      c.strokeStyle = 'rgba(255,220,190,.26)'; c.lineWidth = 1.7; c.beginPath(); c.moveTo(-15, -20); c.quadraticCurveTo(-13, -25, -8, -28); c.moveTo(-1, -25); c.quadraticCurveTo(1, -29, 4, -31); c.moveTo(12, -23); c.quadraticCurveTo(15, -26, 18, -27); c.stroke();
    }
    if (cara === 'miedo' && !detras) { c.fillStyle = '#7fd4ff'; const y = (t * 14) % 9; c.globalAlpha *= .9; c.beginPath(); c.moveTo(-9, -6 + y); c.quadraticCurveTo(-12, 0 + y, -9, 1 + y); c.quadraticCurveTo(-6, 0 + y, -9, -6 + y); c.fill(); c.globalAlpha /= .9; }
  }

  /** Cadena que cuelga y se balancea (la coleta de ella, las puntas de la cinta de él). */
  class Cadena {
    constructor(n, largo, peso, freno) { this.p = Array.from({ length: n }, () => null); this.l = largo; this.g = peso; this.f = freno; }
    paso(x, y, dt, viento) {
      const p = this.p; if (!p[0] || hypot(p[0].x - x, p[0].y - y) > 90) for (let i = 0; i < p.length; i++) p[i] = { x: x - i * this.l * .6, y: y + i * this.l * .8, a: x - i * this.l * .6, b: y + i * this.l * .8 };
      const k = exp(-this.f * dt); p[0].x = x; p[0].y = y;
      for (let i = 1; i < p.length; i++) { const q = p[i], vx = (q.x - q.a) * k, vy = (q.y - q.b) * k; q.a = q.x; q.b = q.y; q.x += vx + viento * dt * dt; q.y += vy + this.g * dt * dt; }
      for (let r = 0; r < 4; r++) for (let i = 1; i < p.length; i++) { const a = p[i - 1], b = p[i], dx = b.x - a.x, dy = b.y - a.y, d = max(.01, hypot(dx, dy)), e = (d - this.l) / d; if (i === 1) { b.x -= dx * e; b.y -= dy * e; } else { a.x += dx * e * .5; a.y += dy * e * .5; b.x -= dx * e * .5; b.y -= dy * e * .5; } }
    }
    pinta(c, ancho, col) {
      const p = this.p; if (!p[0]) return; const izq = [], der = [];
      for (let i = 0; i < p.length; i++) { const a = p[max(0, i - 1)], b = p[min(p.length - 1, i + 1)], d = max(.01, hypot(b.x - a.x, b.y - a.y)), w = ancho(i / (p.length - 1)); izq.push([p[i].x - (b.y - a.y) / d * w, p[i].y + (b.x - a.x) / d * w]); der.unshift([p[i].x + (b.y - a.y) / d * w, p[i].y - (b.x - a.x) / d * w]); }
      const l = [...izq, ...der]; c.beginPath(); c.moveTo(...l[0]); for (let i = 1; i < l.length; i++) { const a = l[i], b = l[(i + 1) % l.length]; c.quadraticCurveTo(a[0], a[1], (a[0] + b[0]) / 2, (a[1] + b[1]) / 2); } c.closePath();
      const g = c.createLinearGradient(p[0].x, p[0].y - 8, p.at(-1).x, p.at(-1).y); g.addColorStop(0, col[1]); g.addColorStop(.45, col[0]); g.addColorStop(1, col[2]); c.fillStyle = g; c.fill();
      c.strokeStyle = 'rgba(255,210,170,.28)'; c.lineWidth = 1.5; c.beginPath(); p.forEach((q, i) => i ? c.lineTo(q.x - 1, q.y) : c.moveTo(q.x - 1, q.y)); c.stroke();
    }
  }

  // ---------- imágenes ----------
  // Nombre de cada imagen y qué animaciones la usan. Se buscan en overlay/duelo/chica-guardia.webp, chico-patada.webp…
  const IMAGENES = { guardia: [], carga: ['carga'], patada: ['patada', 'giro', 'voladora'], puno: ['palmas', 'punos', 'gancho'], super: ['superchica', 'superchico'], golpe: ['golpe', 'golpazo'], borde: ['borde'], festeja: ['festeja', 'burla'] };
  const DE_CLIP = Object.fromEntries(Object.entries(IMAGENES).flatMap(([k, l]) => l.map(x => [x, k])));

  class Luchador {
    constructor(quien) {
      this.quien = quien; this.q = QUIEN[quien]; this.pose = { ...BASE }; this.cara = 'normal'; this.modo = 'guardia'; this.t = random() * 9; this.clip = null; this.prisa = 1; this.aura = 0; this.ult = ''; this.imgs = null;
      this.pelo = quien === 'chica' ? [new Cadena(7, 7, 330, 2.6)] : [new Cadena(4, 5.5, 210, 2.2), new Cadena(4, 4.6, 260, 2.6)];
    }
    get ocupado() { return !!this.clip && this.clip.t < this.clip.fin * .74; }
    /** Empieza una animación. Devuelve en cuántos segundos llega el golpe. */
    haz(nombre) { const k = CLIPS[nombre]; this.clip = { n: nombre, k: k.k, t: 0, fin: k.k.at(-1)[0], desde: { ...this.pose }, super: k.super }; this.ult = nombre; return k.golpe || 0; }
    /** Qué ataque toca: el súper de cada uno, o uno normal distinto del último. */
    elige(fuerte) { if (fuerte) return 'super' + this.quien; const l = ATAQUES[this.quien].filter(x => x !== this.ult); return l[floor(random() * l.length)]; }
    paso(dt) {
      this.t += dt; let meta, cara;
      if (this.clip) {
        const c = this.clip; c.t += dt; let a = [0, c.desde], b = null;
        for (const k of c.k) { if (c.t < k[0]) { b = k; break; } a = k; }
        if (!b) { this.clip = null; [meta, cara] = reposo(this.modo, this.t, this.quien, this.prisa); }
        else { const e = CURVAS[b[3] || 'suave'](tope((c.t - a[0]) / (b[0] - a[0]), 0, 1)); meta = {}; for (const f of CAMPOS) meta[f] = mezcla(a[1][f], b[1][f], e); cara = b[2]; }
      } else [meta, cara] = reposo(this.modo, this.t, this.quien, this.prisa);
      // Pegando sigue la animación al milímetro; el resto del tiempo se acerca con suavidad.
      const k = this.clip ? 1 - exp(-dt * 60) : 1 - exp(-dt * 13); for (const f of CAMPOS) this.pose[f] = mezcla(this.pose[f], meta[f], k);
      this.cara = cara || (this.modo === 'apuro' ? 'miedo' : 'normal');
    }
    /** x, y: dónde pisa. u: tamaño de una unidad. dir: 1 mira a la derecha, -1 a la izquierda. */
    pinta(c, x, y, u, dir, dt = 0) {
      const p = this.pose, q = this.q, chica = this.quien === 'chica';
      if (this.imgs) return this.pintaImagen(c, x, y, u, dir, dt);
      c.save(); c.translate(x, y); c.scale(u * dir, u); c.scale(1 / Math.sqrt(p.s), p.s);
      if (p.r) { c.translate(p.hx, p.hy); c.rotate(p.r); c.translate(-p.hx, -p.hy); }
      // De espaldas al girar: se estrecha y se abre como si diera la vuelta.
      const gx = abs(p.g) < .18 ? .18 : abs(p.g), lado = p.g < 0 ? -1 : 1; c.translate(p.hx, 0); c.scale(gx * lado, 1); c.translate(-p.hx, 0);
      const st = sin(p.t), ct = cos(p.t), pecho = [p.hx + st * 21, p.hy - ct * 21], rel = (dx, dy) => [pecho[0] + dx * ct - dy * st, pecho[1] + dx * st + dy * ct];
      const hd = rel(1, 3), ha = rel(-4, 3), md = rel(p.mx, p.my + 6), ma = rel(p.nx, p.ny + 6), cab = [pecho[0] + sin(p.t * .5 + p.c * .4) * 17, pecho[1] - cos(p.t * .5 + p.c * .4) * 17 - 1], ca = p.t * .45 + p.c;
      const cd = [p.hx + 3.6, p.hy + 1], ct2 = [p.hx - 3.6, p.hy + 1], pd = [p.px, p.py - 4.6], pt = [p.qx, p.qy - 4.6];
      // El pelo se mueve con su propio peso (en las mismas unidades, contando lo que se desplaza el personaje).
      const mov = this.antes ? tope((x - this.antes) / u * dir, -30, 30) : 0; this.antes = x;
      const coleta = chica ? [cab[0] + cos(ca + 2.56) * 20, cab[1] - sin(-ca + .62) * 19 - 4] : [cab[0] - cos(ca) * 18 - sin(ca) * 4, cab[1] - sin(ca) * 18 - 6];
      for (const h of this.pelo) { if (h.p[0]) for (const z of h.p) { z.x -= mov; z.a -= mov * .55; } if (dt) h.paso(coleta[0], coleta[1], min(dt, .034), chica ? -60 : -260); else if (!h.p[0]) for (let i = 0; i < 40; i++) h.paso(coleta[0], coleta[1], .016, chica ? -60 : -260); }
      // De detrás hacia delante.
      const brazo = (a, b, s) => { const e = dobla(...a, ...b, 11, 10.5, s); tubo(c, [...a, ...e, ...b], 7.6, 3, q.ropa); mano(c, b[0], b[1], atan2(b[1] - e[1], b[0] - e[0]) - PI / 2, q); };
      const pierna = (a, b, ang) => { const e = dobla(...a, ...b, 14.5, 14.5, -1); tubo(c, [...a, ...e, ...b], 9.6, 3.8, q.pierna); zapato(c, b[0], b[1] + 4.6, ang, q.zapato); };
      if (!chica) for (const h of this.pelo) h.pinta(c, k => 2.7 - k * .9, ['#4fb4ff', '#1578d4', '#0c4d8f']);
      brazo(ha, ma, 1); pierna(ct2, pt, p.qa);
      if (chica) this.pelo[0].pinta(c, k => 3.5 + sin(min(1, k * 1.25) * PI * .82) * 6.2 * (1 - k * .35), q.pelo);
      // Tronco: chaqueta con cremallera y estrella, o sudadera con rayo.
      c.save(); c.translate(p.hx, p.hy); c.rotate(p.t);
      bola(c, 0, .5, 9.2, q.pierna, 7.5);
      if (!chica) { c.fillStyle = q.ropa[2]; c.beginPath(); c.ellipse(-6.5, -20, 7, 5.5, -.4, 0, TAU); c.fill(); }
      c.fillStyle = vert(c, -24, 4, q.ropa, .55); c.beginPath(); c.moveTo(-7.5, -21); c.bezierCurveTo(-11.5, -14, -10.5, -5, -9.5, 1.5); c.quadraticCurveTo(0, 5, 9.5, 1.5); c.bezierCurveTo(11.5, -7, 11, -15, 7, -21.5); c.quadraticCurveTo(0, -25, -7.5, -21); c.fill();
      c.strokeStyle = q.ropa[2]; c.lineWidth = 2.4; c.lineCap = 'round'; c.beginPath(); c.moveTo(-9, 1); c.quadraticCurveTo(0, 4.2, 9, 1); c.stroke();
      if (chica) { c.strokeStyle = '#fff'; c.lineWidth = 2; c.beginPath(); c.moveTo(-8.8, -13); c.quadraticCurveTo(0, -9.5, 9.8, -13.5); c.stroke(); c.fillStyle = '#ffd84a'; estrella(c, 4, -6, 4); c.fill(); c.fillStyle = q.ropa2[0]; c.beginPath(); c.moveTo(-3, -23); c.lineTo(3, -16.5); c.lineTo(6.5, -22.5); c.closePath(); c.fill(); }
      else { c.fillStyle = '#ffe45c'; rayo(c, 3.6, -9, 5.6); c.fill(); c.strokeStyle = '#fff'; c.lineWidth = 1; c.beginPath(); c.moveTo(1, -21); c.lineTo(.6, -15.5); c.moveTo(5, -21); c.lineTo(5.4, -16); c.stroke(); }
      c.restore();
      pierna(cd, pd, p.pa);
      c.save(); c.translate(...cab); c.rotate(ca); cabeza(c, this.quien, this.cara, this.modo === 'guardia' ? sin(this.t * .9) * .5 : 0, this.t, p.g < 0); c.restore();
      if (chica) { const g = this.pelo[0].p[0]; c.fillStyle = '#ff3d97'; c.beginPath(); c.ellipse(g.x, g.y, 4.6, 3.6, -.7, 0, TAU); c.fill(); c.fillStyle = '#ff8dc4'; c.beginPath(); c.ellipse(g.x + .7, g.y - 1, 2.3, 1.3, -.7, 0, TAU); c.fill(); }
      brazo(hd, md, 1);
      c.restore();
      // Dónde quedan en la pantalla los puntos que usan los efectos.
      const pan = ([a, b]) => { const sx = 1 / Math.sqrt(p.s); return [x + dir * u * sx * (p.hx + (a - p.hx) * gx * lado), y + u * p.s * b]; };
      this.puntos = { mano: pan(ma), puno: pan(md), pie: pan(pd), pecho: pan(pecho), cabeza: pan(cab) };
    }
    /** Con imágenes: cambia de postura con un golpe de estiramiento y las dobla a tiras para que respiren y se balanceen. */
    pintaImagen(c, x, y, u, dir, dt) {
      const p = this.pose, clave = this.clip ? DE_CLIP[this.clip.n] : DE_CLIP[this.modo] || 'guardia', im = this.imgs[clave] || this.imgs.guardia;
      if (im !== this.im) { this.imA = this.im; this.im = im; this.cambio = 0; } this.cambio = min(1, (this.cambio ?? 1) + dt * 11);
      const k = this.cambio, alto = 100 * (im.escala || 1), w = im.width / im.height * alto, inclina = (p.t - .1) * 26, sx = 1 / Math.sqrt(p.s), dibuja = i => {
        const n = 36, h = 100 * (i.escala || 1), an = i.width / i.height * h;
        for (let j = 0; j < n; j++) { const v = j / n, sube = 1 - v, dx = (inclina * sube * sube * .45 + sin(this.t * 3.2 + v * 3) * .7 * sube); c.drawImage(i, 0, i.height * v, i.width, i.height / n + 1, -an * (i.pie ?? .5) + dx, -h * sube, an, h / n + .35); } };
      c.save(); c.translate(x + dir * u * (this.clip ? p.hx * .9 : p.hx * .5), y + u * min(0, (p.hy + 33) * .7)); c.scale(dir * u * sx * mezcla(1.09, 1, rebote(k)), u * p.s * mezcla(.93, 1, rebote(k))); if (p.r || abs(p.g) < .999) c.scale(tope(abs(p.g), .25, 1) * (p.g < 0 ? -1 : 1), 1);
      if (k < 1 && this.imA) { const i = this.imA, h = 100 * (i.escala || 1), an = i.width / i.height * h; c.globalAlpha = (1 - k) * .5; c.drawImage(i, -an * (i.pie ?? .5), -h, an, h); c.globalAlpha = 1; } dibuja(im); c.restore();
      const en = (a, b) => [x + dir * u * a, y + u * b]; this.puntos = { mano: en(w * .46, -50), puno: en(w * .46, -50), pie: en(w * .48, -46), pecho: en(0, -52), cabeza: en(4, -78) };
    }
  }
  /** Carga las imágenes de un personaje, si están. Sin la de guardia se queda con el dibujo. */
  async function imagenes(l, lista) {
    const de = {}; await Promise.all(Object.keys(IMAGENES).map(async k => { const d = lista?.[l.quien + '-' + k]; if (!d) return; const i = new Image(); i.src = d.f; try { await i.decode(); i.escala = d.alto; i.pie = d.pie; de[k] = i; } catch { /* se usa la de guardia */ } }));
    if (de.guardia) l.imgs = de;
  }
  return { Luchador, cabeza, estrella, rayo, imagenes, QUIEN, CLIPS, IMAGENES, tope, mezcla };
})();
