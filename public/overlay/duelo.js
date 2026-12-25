// «Chicas contra chicos»: la arena. LiveTok dice quién apoya, por dónde va la línea y cuándo empieza la cuenta atrás (rust/src/duelo.rs);
// aquí se dibuja todo en un solo lienzo, a la velocidad de la pantalla. La forma (horizontal o vertical) sale del tamaño de la ventana.
'use strict';
(() => {
  const { Luchador, cabeza, estrella, rayo, imagenes, CLIPS, tope, mezcla } = Luchadores;
  const { sin, cos, PI, min, max, abs, hypot, random, exp, floor, round, ceil } = Math, TAU = PI * 2;
  const lienzo = document.getElementById('lienzo'), c = lienzo.getContext('2d', { alpha: false });
  const al = (a, b) => a + random() * (b - a), uno = l => l[floor(random() * l.length)], hoja = (w, h) => { const x = document.createElement('canvas'); x.width = max(1, ceil(w)); x.height = max(1, ceil(h)); return x; };
  const sale = k => 1 - (1 - k) ** 3, rebote = k => 1 + 2.7 * (k - 1) ** 3 + 1.7 * (k - 1) ** 2;
  // [claro, vivo, oscuro, muy oscuro] de cada lado, y el color de sus chispas.
  const TONO = [{ c: ['#ffb0da', '#ff5cae', '#d61f80', '#4d0a33'], luz: '#ff9fd4', chispa: '#ff6fbb' }, { c: ['#9fe6ff', '#35aef8', '#1169c9', '#08264f'], luz: '#a6ebff', chispa: '#4cc6ff' }];
  const LADO = [1, -1], PALABRAS = ['¡GENIAL!', '¡PERFECTO!', '¡TOMA!', '¡BRUTAL!', '¡VAMOS!', '¡INCREÍBLE!'];
  const J = { equipos: [{ name: 'CHICAS', di: 'G' }, { name: 'CHICOS', di: 'B' }], pos: 0, x: 0, v: 0, puntos: [0, 0], salto: [9, 9], cuenta: null, ultimo: [null, null], animo: [0, 0], sonido: true, volumen: 60 };
  const F = [new Luchador('chica'), new Luchador('chico')];
  let t = 0, W = 0, H = 0, E = 1, AW = 960, AH = 540, AY = 0, TOT = 540, vertical = false, calidad = 1, dpr = 1;
  let temblor = 0, lento = 0, destello = 0, acto = 0, corte = null, sombra = 0;
  const cola = [], globos = [], chispas = [], letras = [], aros = [], estelas = [[], []];
  const luego = (s, f) => cola.push({ t: t + s, f });

  // =====================================================================
  // Hojas ya pintadas (fondos, letreros, fotos): así cada fotograma solo las coloca.
  // =====================================================================
  let guardadas = new Map();
  function hecha(clave, w, h, pinta) {
    let s = guardadas.get(clave); if (s) { guardadas.delete(clave); guardadas.set(clave, s); return s; }
    const k = E * dpr, x = hoja(w * k, h * k), g = x.getContext('2d'); g.scale(k, k); pinta(g, w, h); s = { x, w, h }; guardadas.set(clave, s);
    if (guardadas.size > 170) for (const q of guardadas.keys()) { if (!q.startsWith('#')) { guardadas.delete(q); break; } }
    return s;
  }
  const pon = (s, x, y, k = 1) => c.drawImage(s.x, x - s.w * k / 2, y - s.h * k / 2, s.w * k, s.h * k);
  const letra = (n, p = 900) => `${p} ${n}px Outfit, 'Segoe UI', sans-serif`;
  /** Letrero grueso con borde, inclinado como en los cómics si se pide. */
  function letrero(txt, tam, { r = ['#fff', '#fff'], b = '#1a0a22', g = .2, b2 = '', inc = 0, max: tope2 = 0 } = {}) {
    const k = ['T', txt, tam, r, b, b2, inc, tope2].join('|'); if (guardadas.has(k)) return hecha(k);
    c.save(); c.font = letra(tam); let w = c.measureText(txt).width; c.restore(); if (tope2 && w > tope2) { tam *= tope2 / w; w = tope2; }
    const m = tam * (g + (b2 ? .16 : 0)) + 4;
    return hecha(k, w + m * 2 + tam * abs(inc) + 4, tam * 1.1 + m * 2, (z, W2, H2) => {
      z.font = letra(tam); z.textAlign = 'center'; z.textBaseline = 'middle'; z.lineJoin = 'round'; z.translate(W2 / 2, H2 / 2 + tam * .04); z.transform(1, 0, -inc, 1, 0, 0);
      if (b2) { z.strokeStyle = b2; z.lineWidth = tam * (g + .32); z.strokeText(txt, 0, tam * .05); }
      if (b) { z.strokeStyle = b; z.lineWidth = tam * g * 1.7; z.strokeText(txt, 0, tam * .035); }
      const d = z.createLinearGradient(0, -tam * .45, 0, tam * .4); d.addColorStop(0, r[0]); d.addColorStop(1, r[1]); z.fillStyle = d; z.fillText(txt, 0, 0);
    });
  }
  const brillo = (color, n = 64) => hecha('#b' + color, n, n, g => { const d = g.createRadialGradient(n / 2, n / 2, 0, n / 2, n / 2, n / 2); d.addColorStop(0, color); d.addColorStop(.35, color + '88'); d.addColorStop(1, color + '00'); g.fillStyle = d; g.fillRect(0, 0, n, n); });

  // ---------- fotos y regalos ----------
  const imgs = new Map();
  function imagen(src) {
    if (!src) return null; let i = imgs.get(src);
    if (!i) { if (imgs.size > 260) imgs.delete(imgs.keys().next().value); i = new Image(); i.referrerPolicy = 'no-referrer'; i.decoding = 'async'; i.onload = () => { i.lista = true; }; i.src = src; imgs.set(src, i); }
    return i.lista ? i : null;
  }
  const inicial = n => ([...String(n || '?').replace(/^[@\s]+/, '')][0] || '?').toUpperCase();
  function foto(u, eq) {
    const i = imagen(u?.avatar); let h = 0; for (const x of String(u?.nick || '')) h = (h * 31 + x.charCodeAt(0)) % 360;
    return hecha('F' + (i ? u.avatar : 'i' + inicial(u?.nick) + h) + eq, 110, 110, g => {
      g.save(); g.beginPath(); g.arc(55, 55, 49, 0, TAU); g.clip(); const d = g.createLinearGradient(0, 0, 110, 110); d.addColorStop(0, `hsl(${h} 70% 62%)`); d.addColorStop(1, `hsl(${(h + 40) % 360} 70% 38%)`); g.fillStyle = d; g.fillRect(0, 0, 110, 110);
      if (i) { const m = min(i.naturalWidth, i.naturalHeight); g.drawImage(i, (i.naturalWidth - m) / 2, (i.naturalHeight - m) / 2, m, m, 6, 6, 98, 98); } else { g.fillStyle = '#fff'; g.font = letra(54); g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(inicial(u?.nick), 55, 58); }
      g.restore(); g.lineWidth = 5; g.strokeStyle = '#fff'; g.beginPath(); g.arc(55, 55, 48, 0, TAU); g.stroke(); g.lineWidth = 4; g.strokeStyle = TONO[eq].c[1]; g.beginPath(); g.arc(55, 55, 52.5, 0, TAU); g.stroke();
    });
  }
  /** Dibujo de lo que ha hecho: bocadillo, corazón o su regalo. */
  function icono(g, tipo, img, x, y, r) {
    const i = tipo === 'regalo' ? imagen(img) : null; g.save(); g.translate(x, y);
    if (i) { const k = min(r * 2.3 / i.naturalWidth, r * 2.3 / i.naturalHeight); g.drawImage(i, -i.naturalWidth * k / 2, -i.naturalHeight * k / 2, i.naturalWidth * k, i.naturalHeight * k); }
    else if (tipo === 'like') { g.fillStyle = '#ff4d6d'; g.beginPath(); g.moveTo(0, r * .85); g.bezierCurveTo(-r * 1.5, -r * .25, -r * .7, -r * 1.2, 0, -r * .4); g.bezierCurveTo(r * .7, -r * 1.2, r * 1.5, -r * .25, 0, r * .85); g.fill(); }
    else if (tipo === 'chat') { g.fillStyle = '#fff'; g.beginPath(); g.roundRect(-r, -r * .85, r * 2, r * 1.45, r * .55); g.fill(); g.beginPath(); g.moveTo(-r * .55, r * .4); g.lineTo(-r * .7, r * 1.05); g.lineTo(r * .1, r * .5); g.fill(); g.fillStyle = '#2a2140'; for (const k of [-.48, 0, .48]) { g.beginPath(); g.arc(k * r, -r * .12, r * .15, 0, TAU); g.fill(); } }
    else { g.fillStyle = '#ffcf3f'; g.beginPath(); g.roundRect(-r * .85, -r * .3, r * 1.7, r * 1.2, r * .2); g.fill(); g.fillStyle = '#ffe48a'; g.beginPath(); g.roundRect(-r, -r * .55, r * 2, r * .5, r * .15); g.fill(); g.fillStyle = '#ff4d8d'; g.fillRect(-r * .17, -r * .55, r * .34, r * 1.45); g.strokeStyle = '#ff4d8d'; g.lineWidth = r * .22; g.beginPath(); g.ellipse(-r * .35, -r * .78, r * .32, r * .2, .5, 0, TAU); g.ellipse(r * .35, -r * .78, r * .32, r * .2, -.5, 0, TAU); g.stroke(); }
    g.restore();
  }

  // =====================================================================
  // Medidas
  // =====================================================================
  const GENTE = Array.from({ length: 34 }, (_, i) => ({ k: (i + .5) / 34 + al(-.012, .012), s: al(.85, 1.2), f: al(0, TAU), v: al(.85, 1.2), tipo: i % 4 === 1 ? 'bandera' : uno(['brazos', 'brazos', 'palo', 'puno']), fila: i % 2 }));
  function mide() {
    dpr = min(window.devicePixelRatio || 1, 2) * calidad; const w = innerWidth, h = innerHeight; if (!w || !h) return;
    // Más de 1080p no se nota y sí se paga.
    const m = max(w, h) * dpr; if (m > 1920) dpr *= 1920 / m;
    W = w; H = h; lienzo.width = round(w * dpr); lienzo.height = round(h * dpr); vertical = w / h < .95;
    if (vertical) { E = w / 720; AW = 720; TOT = h / E; AH = tope(TOT * .44, 430, 570); AY = max(0, min(TOT * .26, TOT - AH)); } else { E = h / 540; AW = w / E; AH = TOT = 540; AY = 0; }
    guardadas = new Map();
  }
  addEventListener('resize', mide);
  const suelo = () => AH - 74, lineaX = () => mezcla(104, AW - 104, (J.x + 1) / 2), INCLINA = .085;
  /** x de la línea a una altura: va un poco inclinada. */
  const enLinea = y => lineaX() - (y - AH * .55) * INCLINA;
  const parte = eq => tope(eq ? (1 - J.x) / 2 : (1 + J.x) / 2, 0, 1), talla = eq => (vertical ? 2.75 : 2.95) * mezcla(.62, 1.14, parte(eq));

  // =====================================================================
  // Sonido: hecho aquí mismo, sin archivos.
  // =====================================================================
  const S = { ctx: null, sal: null, ruido: null };
  function audio() {
    if (!J.sonido || !J.volumen || LT.preview || LT.param('sonido') === '0') return null;
    if (!S.ctx) { try { S.ctx = new AudioContext(); const k = S.ctx.createDynamicsCompressor(); S.sal = S.ctx.createGain(); S.sal.connect(k); k.connect(S.ctx.destination); const n = S.ctx.sampleRate; S.ruido = S.ctx.createBuffer(1, n, n); const d = S.ruido.getChannelData(0); for (let i = 0; i < n; i++) d[i] = random() * 2 - 1; } catch { return null; } }
    if (S.ctx.state === 'suspended') S.ctx.resume(); S.sal.gain.value = (J.volumen / 100) ** 1.4 * .8; return S.ctx;
  }
  function tono(de, a, dur, { v = .3, tipo = 'sine', en = 0 } = {}) { const x = audio(); if (!x) return; const o = x.createOscillator(), g = x.createGain(), q = x.currentTime + en; o.type = tipo; o.frequency.setValueAtTime(de, q); o.frequency.exponentialRampToValueAtTime(max(20, a), q + dur); g.gain.setValueAtTime(.0001, q); g.gain.linearRampToValueAtTime(v, q + .008); g.gain.exponentialRampToValueAtTime(.0001, q + dur); o.connect(g); g.connect(S.sal); o.start(q); o.stop(q + dur + .03); }
  function soplo(de, a, dur, { v = .3, tipo = 'bandpass', q: Q = 1, en = 0, sube = .01 } = {}) { const x = audio(); if (!x) return; const n = x.createBufferSource(), f = x.createBiquadFilter(), g = x.createGain(), q = x.currentTime + en; n.buffer = S.ruido; n.loop = true; f.type = tipo; f.Q.value = Q; f.frequency.setValueAtTime(de, q); f.frequency.exponentialRampToValueAtTime(a, q + dur); g.gain.setValueAtTime(.0001, q); g.gain.linearRampToValueAtTime(v, q + sube); g.gain.exponentialRampToValueAtTime(.0001, q + dur); n.connect(f); f.connect(g); g.connect(S.sal); n.start(q, random()); n.stop(q + dur + .03); }
  const SON = {
    aire: () => soplo(500, 1700, .16, { v: .1, sube: .07 }), pop: () => { if (t - (S.pop || 0) > .07) { S.pop = t; tono(al(520, 640), 980, .07, { v: .07 }); } },
    golpe: f => { tono(190 + f * 30, 48, .16 + f * .1, { v: .34 + f * .2 }); soplo(2600, 500, .09 + f * .05, { v: .22 + f * .12, tipo: 'lowpass' }); },
    super: () => { tono(120, 28, .7, { v: .8 }); soplo(5200, 160, .6, { v: .42, tipo: 'lowpass' }); tono(880, 1760, .3, { v: .08, tipo: 'triangle' }); },
    carga: d => { tono(110, 760, d, { v: .13, tipo: 'sawtooth' }); soplo(300, 4200, d, { v: .16, sube: d * .9 }); },
    punto: () => [523, 659, 784, 1047].forEach((n, i) => { tono(n, n, i === 3 ? .5 : .16, { v: .17, tipo: 'triangle', en: i * .09 }); tono(n / 2, n / 2, .16, { v: .09, tipo: 'square', en: i * .09 }); }),
    tic: n => { tono(n <= 3 ? 990 : 700, n <= 3 ? 980 : 690, .1, { v: n <= 3 ? .26 : .17, tipo: 'square' }); tono(70, 42, .2, { v: .36 }); if (n <= 3) tono(70, 42, .2, { v: .3, en: .2 }); },
    alarma: () => { for (let i = 0; i < 3; i++) tono(560, 840, .16, { v: .1, tipo: 'sawtooth', en: i * .2 }); },
    salva: () => [392, 523, 659, 784, 1047].forEach((n, i) => tono(n, n * 1.005, .3, { v: .16, tipo: 'triangle', en: i * .06 })),
    publico: f => soplo(900, 700, .9, { v: .05 + f * .06, q: .6, sube: .2 }),
  };

  // =====================================================================
  // Efectos
  // =====================================================================
  const cupo = n => round(n * calidad);
  function chispa(x, y, eq, n, f = 1, tipos = ['raya', 'raya', 'luz']) { for (let i = 0; i < cupo(n) && chispas.length < 320; i++) { const a = al(0, TAU), v = al(80, 430) * f; chispas.push({ x, y, vx: cos(a) * v, vy: sin(a) * v - 60 * f, t: 0, d: al(.25, .65), r: al(2, 5) * (.7 + f * .4), tipo: uno(tipos), col: random() < .3 ? '#ffffff' : TONO[eq].chispa, g: 420, a: al(0, TAU), w: al(-9, 9) }); } }
  function confeti(eq) { for (let i = 0; i < cupo(90) && chispas.length < 320; i++) chispas.push({ x: al(0, AW), y: al(-90, -8), vx: al(-40, 40), vy: al(60, 200), t: 0, d: al(1.6, 3), r: al(4, 7.5), tipo: 'papel', col: uno([...TONO[eq].c.slice(0, 2), '#ffffff', '#ffe25a']), g: 90, a: al(0, TAU), w: al(-7, 7) }); }
  const aro = (x, y, eq, r, d = .45) => aros.push({ x, y, eq, r, d, t: 0 });
  function dice(txt, eq, { x, y, tam = 46, d = 1.05, k = '' } = {}) { if (letras.length > 5) letras.shift(); letras.push({ s: () => letrero(txt, tam, { r: k === 'oro' ? ['#fffbe0', '#ffc933'] : ['#ffffff', TONO[eq].c[0]], b: TONO[eq].c[k === 'oro' ? 3 : 2], b2: '#ffffff', g: .17, inc: .2, max: AW * .8 }), x: tope(x, tam * 2.6, AW - tam * 2.6), y, t: 0, d, a: eq ? .09 : -.09 }); }
  const dicho = [];
  /** El golpe llega: chispas, sacudida, sonido y el rival encaja. */
  function impacto(eq, f, { palabra = '', luz = true } = {}) {
    const a = F[eq].puntos, y = tope((a ? a[/patada|giro|voladora|chica/.test(F[eq].ult) ? 'pie' : 'puno'][1] : AH * .5), 130, suelo() - 20), x = enLinea(y);
    chispa(x, y, eq, 8 + f * 22, .7 + f * .8); if (luz) aro(x, y, eq, 46 + f * 130, .32 + f * .16); if (f > .6) { chispa(x, y, eq, 16, 1.2, ['estrella']); aro(x, y, eq, 60 + f * 190, .6); }
    temblor = min(1.3, temblor + .1 + f * .65); J.v += LADO[eq] * (.35 + f * 1.1); J.animo[eq] = min(1.4, J.animo[eq] + .22 + f * .5); destello = max(destello, f > .8 ? .34 : 0);
    // Si el otro también está pegando, solo lo corta un golpe fuerte: así se ven los ataques de los dos.
    const r = F[1 - eq], pega = r.ocupado && CLIPS[r.clip.n].golpe; if (!r.clip?.super && (f > .45 || !pega) && t - (r.duele ?? -9) > .5) { r.duele = t; r.haz(f > .45 ? 'golpazo' : 'golpe'); }
    if (f > .8) { SON.super(); lento = .2; } else SON.golpe(f); if (palabra && t - (dicho[eq] || -9) > .7) dicho[eq] = t, dice(palabra, eq, { x: x + LADO[eq] * -al(60, 150), y: al(150, 215), tam: 36 + f * 22 });
  }
  /** Empieza un ataque para que pegue dentro de «en» segundos. Devuelve si ha podido. */
  function ataca(eq, en, fuerte) {
    const l = F[eq]; if (!fuerte && (l.libre || 0) > t + en - .1) return false; if (l.clip?.super && l.ocupado) return false;
    const n = l.elige(fuerte), g = CLIPS[n].golpe, ya = max(0, en - g); l.libre = t + ya + CLIPS[n].k.at(-1)[0] * .7;
    luego(ya, () => { if (l.clip?.super && l.ocupado) return; l.haz(n); acto = t; SON.aire(); if (CLIPS[n].otro) luego(CLIPS[n].otro, () => { if (l.clip?.n === n) { const y = l.puntos?.mano[1] || AH * .5; chispa(enLinea(y), y, eq, 6, .7); SON.golpe(.1); } }); });
    return true;
  }
  function globo(m, d, gr) {
    if (globos.length > 26) globos.shift(); const eq = m.eq, y1 = al(AH * .34, AH * .62);
    globos.push({ m, eq, t: 0, d, r: gr, x0: eq ? AW + gr : -gr, y0: al(AH * .4, AH * .85), x1: () => enLinea(y1), y1, alto: al(40, 130), g: al(-.25, .25) });
  }

  // =====================================================================
  // Lo que manda LiveTok
  // =====================================================================
  let turno = 0, desde = 0;
  function estado(m) {
    desde = ++turno; Object.assign(J, { equipos: m.equipos, sonido: m.sonido, volumen: m.volumen, pos: m.pos, puntos: [...m.puntos] }); if (!t) J.x = m.pos;
    J.cuenta = m.cuenta ? { gana: m.cuenta.gana, fin: performance.now() + m.cuenta.ms, t: 9 } : null; if (!m.puntos[0] && !m.puntos[1] && !m.pos) J.ultimo = [null, null];
    guardadas = new Map();
  }
  function llega(m) {
    if (m.que === 'estado') return estado(m);
    if (m.que === 'rescate') return rescate(m);
    const n = ++turno, eq = m.eq, regalo = m.tipo === 'regalo', sup = m.sup || m.que === 'salvado', f = regalo ? tope(.22 + m.f * 1.25, 0, 1) : .06;
    const u = J.ultimo[eq], mismo = u && u.id === (m.user?.id || m.user?.nick) && u.tipo === m.tipo && u.img === m.img && t - u.t < 12;
    J.ultimo[eq] = { id: m.user?.id || m.user?.nick, u: m.user, tipo: m.tipo, img: m.img, n: (mismo ? u.n : 0) + (m.n || 1), t, t0: mismo ? u.t0 : t };
    const cartel = sup && m.que !== 'salvado' && !J.cuenta && t - (corte?.ini ?? -9) > 7, d = cartel ? 1.12 : m.que === 'salvado' ? .82 : sup ? .78 : regalo ? .6 : .5, r = sup ? 62 : regalo ? mezcla(34, 52, f) : m.tipo === 'like' ? 19 : 23;
    if (cartel) luego(.46, () => globo(m, d - .46, r)); else globo(m, d, r); if (!regalo) SON.pop();
    if (m.que === 'salvado') { if (J.cuenta) J.cuenta.para = performance.now(); sombra = 1; }
    else if (cartel) corte = { eq, t: 0, ini: t };
    const pega = ataca(eq, d, sup);
    luego(d, () => {
      if (n < desde) return; aplica(m, n); // se reinició mientras volaba
      if (m.que === 'salvado') { impacto(eq, 1); J.cuenta = null; const q = (m.user?.nick || '').slice(0, 18); dice(q ? `¡${q} SALVA A ${J.equipos[eq].name}!` : `¡${J.equipos[eq].name} SE SALVAN!`, eq, { x: AW / 2, y: AH * .34, tam: 50, d: 2.6, k: 'oro' }); SON.salva(); J.animo[eq] = 1.5; return; }
      if (regalo) impacto(eq, sup ? max(.85, f) : f, { palabra: sup ? '¡SÚPER!' : f > .24 || random() < .5 ? uno(PALABRAS) : '' }); else if (pega) impacto(eq, f, { luz: false }); else { const y = al(AH * .35, AH * .6); chispa(enLinea(y), y, eq, 5, .6); J.v += LADO[eq] * .12; J.animo[eq] = min(1.4, J.animo[eq] + .06); }
      if (m.que === 'cuenta') punto(m);
    });
  }
  let puesto = 0;
  function aplica(m, n) { if (n < puesto) return; puesto = n; J.pos = m.pos; }
  function punto(m) {
    const eq = m.eq; J.puntos = [...m.puntos]; J.salto[eq] = 0; J.cuenta = { gana: eq, fin: m.cuentaFin, t: 0 }; confeti(eq); SON.punto(); SON.alarma(); SON.publico(1); J.animo[eq] = 1.5; temblor = 1;
  }
  /** Nadie ha llegado a tiempo: el propio personaje junta fuerzas y da la vuelta a la partida. */
  function rescate(m) {
    const n = ++turno, eq = m.eq, l = F[eq]; if (J.cuenta) J.cuenta.para = performance.now(); sombra = 1; l.haz('carga'); l.aura = 1; l.libre = t + 2; SON.carga(.5);
    dice('¡ÚLTIMO ALIENTO!', eq, { x: AW / 2, y: AH * .34, tam: 56, d: 1.9, k: 'oro' });
    luego(.42, () => { l.haz(l.elige(true)); }); luego(.42 + CLIPS[l.elige(true)].golpe, () => { aplica(m, n); J.cuenta = null; impacto(eq, 1); SON.salva(); J.animo[eq] = 1.5; });
  }

  // =====================================================================
  // Un paso
  // =====================================================================
  let tic = 0;
  function paso(real) {
    lento = max(0, lento - real); const dt = real * (lento ? .32 : 1); t += dt;
    for (let i = 0; i < cola.length; i++) if (cola[i].t <= t) { const x = cola.splice(i--, 1)[0]; x.f(); }
    // La línea va con muelle: arranca rápido y se asienta sin vibrar.
    for (let i = 0; i < 4; i++) { const h = dt / 4; J.v += ((J.pos - J.x) * 62 - J.v * 11.5) * h; J.x = tope(J.x + J.v * h, -1.06, 1.06); }
    const cu = J.cuenta; if (cu) cu.t += dt;
    F.forEach((l, eq) => {
      l.modo = cu ? (cu.gana === eq ? 'festeja' : 'borde') : parte(eq) < .2 ? 'borde' : 'guardia'; l.prisa = 1 + J.animo[eq] * .35; l.paso(dt); J.animo[eq] = max(0, J.animo[eq] - dt * .55); J.salto[eq] += dt; l.aura = max(0, l.aura - dt * .8);
      const e = estelas[eq]; for (const q of e) q.t += dt; while (e[0] && e[0].t > .13) e.shift();
    });
    // Sin nadie animando no se quedan quietos: se tantean, sin mover la línea.
    if (!cu && t - acto > 2.1 + sin(t) * .5) { const eq = random() < mezcla(.25, .75, parte(0)) ? 0 : 1; if (random() < .18 && parte(eq) > .5) { F[eq].haz('burla'); acto = t; } else if (ataca(eq, .35)) { acto = t; luego(.35, () => { const y = F[eq].puntos?.puno[1] || AH * .5; chispa(enLinea(y), y, eq, 7, .7); J.v += LADO[eq] * .16; if (!F[1 - eq].ocupado) F[1 - eq].haz('golpe'); SON.golpe(0); }); } }
    if (cu && !cu.para) { const q = ceil((cu.fin - performance.now()) / 1000); if (q !== tic && q > 0 && q <= 10) { SON.tic(q); cu.pum = t; if (q <= 3) temblor = max(temblor, .28); } tic = q; if (cu.fin < performance.now() - 4000) J.cuenta = null; } else tic = 0;
    temblor = max(0, temblor - real * 2.6); destello = max(0, destello - real * 2.2); sombra = cu ? min(1, sombra + real * 3) : max(0, sombra - real * 2.4); if (corte) { corte.t += real; if (corte.t > 1.15 && t - corte.ini > 7) corte = null; }
    for (const l of [globos, aros, letras]) for (let i = l.length - 1; i >= 0; i--) if ((l[i].t += dt) >= l[i].d) l.splice(i, 1);
    for (let i = chispas.length - 1; i >= 0; i--) { const p = chispas[i]; if ((p.t += dt) >= p.d) { chispas[i] = chispas.at(-1); chispas.pop(); continue; } p.vy += p.g * dt; const k = exp(-(p.tipo === 'papel' ? 1.1 : 2.6) * dt); p.vx *= k; p.vy *= k; p.x += p.vx * dt + (p.tipo === 'papel' ? sin(p.a) * 40 * dt : 0); p.y += p.vy * dt; p.a += p.w * dt; }
    if (abs(J.v) > .5 && random() < .5) { const y = al(90, suelo()); chispa(enLinea(y), y, J.v > 0 ? 0 : 1, 1, .5); }
  }

  // =====================================================================
  // Dibujo
  // =====================================================================
  /** Fondo de cada lado, ya pintado: degradado, focos y suelo. */
  const fondo = eq => hecha('#f' + eq, AW + 40, TOT + 20, (g, w, h) => {
    const q = TONO[eq].c, s = AY + suelo() - 62, d = g.createLinearGradient(0, 0, 0, h); d.addColorStop(0, q[2]); d.addColorStop(tope(s / h * .55, 0, 1), q[1]); d.addColorStop(tope(s / h, 0, 1), q[0]); g.fillStyle = d; g.fillRect(0, 0, w, h);
    const x = eq ? w * .72 : w * .28, r = g.createRadialGradient(x, s - 130, 10, x, s - 130, 420); r.addColorStop(0, 'rgba(255,255,255,.6)'); r.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = r; g.fillRect(0, 0, w, h);
    // Suelo en perspectiva.
    const f = g.createLinearGradient(0, s, 0, AY + AH); f.addColorStop(0, q[1]); f.addColorStop(1, q[2]); g.fillStyle = f; g.fillRect(0, s, w, h - s); g.save(); g.beginPath(); g.rect(0, s, w, h - s); g.clip(); g.strokeStyle = 'rgba(255,255,255,.17)'; g.lineWidth = 2;
    for (let i = -14; i <= 14; i++) { g.beginPath(); g.moveTo(w / 2 + i * 46, s); g.lineTo(w / 2 + i * 150, s + 190); g.stroke(); } for (const y of [10, 26, 50, 84, 130]) { g.beginPath(); g.moveTo(0, s + y); g.lineTo(w, s + y); g.stroke(); } g.restore();
    const b = g.createLinearGradient(0, s - 10, 0, s + 12); b.addColorStop(0, 'rgba(255,255,255,0)'); b.addColorStop(.5, 'rgba(255,255,255,.5)'); b.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = b; g.fillRect(0, s - 10, w, 22);
  });
  /** Dibujos que suben despacio por el fondo: estrellas en un lado y rayos en el otro. */
  const trama = eq => hecha('#t' + eq, 120, 120, g => { g.fillStyle = 'rgba(255,255,255,.2)'; for (const [x, y, r] of [[30, 30, 13], [90, 90, 13], [90, 30, 5], [30, 90, 5]]) { if (eq) rayo(g, x, y, r * 1.25); else estrella(g, x, y, r); g.fill(); } });
  const rayos = () => hecha('#r', 900, 900, g => { g.translate(450, 450); const d = g.createRadialGradient(0, 0, 40, 0, 0, 450); d.addColorStop(0, 'rgba(255,255,255,.8)'); d.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = d; for (let i = 0; i < 14; i++) { g.rotate(TAU / 14); g.beginPath(); g.moveTo(0, 0); g.lineTo(450, -52); g.lineTo(450, 52); g.fill(); } });
  const sombraPie = () => hecha('#s', 200, 60, g => { g.scale(1, .3); const d = g.createRadialGradient(100, 100, 10, 100, 100, 98); d.addColorStop(0, 'rgba(20,0,40,.55)'); d.addColorStop(.5, 'rgba(20,0,40,.3)'); d.addColorStop(1, 'rgba(20,0,40,0)'); g.fillStyle = d; g.fillRect(0, 0, 200, 200); });

  function lados(eq, f) {
    c.save(); c.beginPath(); const a = enLinea(-AY - 20), b = enLinea(TOT - AY + 20), fuera = eq ? AW + 40 : -40; c.moveTo(fuera, -AY - 20); c.lineTo(a, -AY - 20); c.lineTo(b, TOT - AY + 20); c.lineTo(fuera, TOT - AY + 20); c.closePath(); c.clip(); f(); c.restore();
  }
  function escenario() {
    for (const eq of [0, 1]) lados(eq, () => {
      c.drawImage(fondo(eq).x, -20, -AY - 10, AW + 40, TOT + 20);
      const x = F[eq].x || AW / 2, y = suelo() - 150; c.save(); c.translate(x, y); c.rotate(t * .12 * LADO[eq]); c.globalAlpha = .2 + J.animo[eq] * .12; const r = rayos(); c.drawImage(r.x, -560, -560, 1120, 1120); c.restore();
      const p = trama(eq), n = 130, o = (t * 14) % n; c.globalAlpha = .75; for (let i = 0; i * n < suelo() - 40; i++) for (let k = -1; k * n < AW + n; k++) { const px = k * n + (i % 2) * n / 2 + o * (eq ? -.4 : .4); if (eq ? px + n > lineaX() - 60 : px < lineaX() + 60) c.drawImage(p.x, px, i * n - o, n, n); } c.globalAlpha = 1;
    });
  }
  /** La línea que se empujan: resplandor, núcleo blanco y descargas que cambian varias veces por segundo. */
  function linea() {
    const y0 = -AY - 10, y1 = TOT - AY + 10, a = enLinea(y0), b = enLinea(y1), p = .5 + .5 * sin(t * 6), f = min(1, abs(J.v) * .5 + temblor * .5); c.save(); c.lineCap = 'round'; c.globalCompositeOperation = 'lighter';
    for (const [w, q] of [[46 + f * 30, .13], [24 + f * 16, .24], [13, .4]]) { c.globalAlpha = q + p * .05; c.strokeStyle = '#fff3c4'; c.lineWidth = w; c.beginPath(); c.moveTo(a, y0); c.lineTo(b, y1); c.stroke(); }
    c.globalAlpha = 1; c.globalCompositeOperation = 'source-over'; c.strokeStyle = '#ffffff'; c.lineWidth = 6 + p * 1.6; c.beginPath(); c.moveTo(a, y0); c.lineTo(b, y1); c.stroke();
    const s = floor(t * 18); for (const [q, col] of [[0, TONO[0].luz], [1, TONO[1].luz], [2, '#fff6b8']]) { c.strokeStyle = col; c.globalAlpha = .85; c.lineWidth = q === 2 ? 2 : 2.6; c.beginPath(); for (let i = 0; i <= 16; i++) { const y = mezcla(y0, y1, i / 16), z = sin((s + q * 7) * 12.9898 + i * 78.233) * 43758.5453, r = (z - floor(z) - .5) * (30 + f * 46); c.lineTo(enLinea(y) + r, y); } c.stroke(); } c.restore();
  }
  function emblema() {
    const y = 122 + 40 * tope((abs(J.x) - .45) * 3, 0, 1), x = tope(enLinea(y), 40, AW - 40), k = 1 + temblor * .12 + sin(t * 4) * .02; c.save(); c.translate(x, y); c.scale(k, k); c.globalCompositeOperation = 'lighter'; c.globalAlpha = .55; pon(brillo('#ffd84a'), 0, 0, 2.1); c.globalAlpha = 1; c.globalCompositeOperation = 'source-over';
    pon(hecha('#e', 90, 90, g => { g.translate(45, 45); g.rotate(PI / 4); const d = g.createLinearGradient(-26, -26, 26, 26); d.addColorStop(0, '#4b3a78'); d.addColorStop(1, '#150d2b'); g.fillStyle = d; g.strokeStyle = '#ffd84a'; g.lineWidth = 4; g.beginPath(); g.roundRect(-24, -24, 48, 48, 9); g.fill(); g.stroke(); g.rotate(-PI / 4); g.fillStyle = '#ffd84a'; rayo(g, 0, 0, 21); g.fill(); g.strokeStyle = '#fff6c9'; g.lineWidth = 1.5; g.stroke(); }), 0, 0); c.restore();
  }
  function luchador(eq) {
    const l = F[eq], u = talla(eq), y = suelo(), dir = LADO[eq], cu = J.cuenta; let x = lineaX() - dir * u * 34; if (cu?.gana === eq) x -= dir * u * 9; l.x = l.x === undefined ? x : l.x + (x - l.x) * .55; x = l.x;
    const aire = tope(1 + (l.pose.hy + 33) / 90, .45, 1); c.globalAlpha = aire; const s = sombraPie(); c.drawImage(s.x, x - u * 34 * aire + dir * l.pose.hx * u * .6, y - u * 7, u * 68 * aire, u * 15); c.globalAlpha = 1;
    // Aura al juntar fuerzas o en un súper.
    const a = max(l.aura, l.clip?.super ? .8 * min(1, l.clip.t * 6) * tope((l.clip.fin - l.clip.t) * 3, 0, 1) : 0); if (a > .02) { c.save(); c.globalCompositeOperation = 'lighter'; c.globalAlpha = a * .75; pon(brillo(TONO[eq].chispa, 128), x, y - u * 48, u * 1.25 + sin(t * 30) * .2); c.globalAlpha = a; for (let i = 0; i < 9; i++) { const k = (t * 1.7 + i * .37) % 1, q = x + sin(i * 2.4) * u * 34; c.fillStyle = TONO[eq].luz; c.globalAlpha = a * (1 - k) * .8; c.fillRect(q, y - k * u * 110, 3.4, 26 * (1 - k * .5)); } c.restore(); }
    l.pinta(c, x, y, u, dir, dtPinta);
    // Rastro del puño o del pie.
    const q = l.clip, g = q && CLIPS[q.n].golpe; if (g && q.t > g - .14 && q.t < (CLIPS[q.n].otro || g) + .1) estelas[eq].push({ p: [...l.puntos[/patada|giro|voladora|chica/.test(q.n) ? 'pie' : q.n === 'superchico' || (CLIPS[q.n].otro && q.t > g + .08) ? 'mano' : 'puno']], t: 0 });
    const e = estelas[eq]; if (e.length > 2) { c.save(); c.globalCompositeOperation = 'lighter'; c.lineCap = 'round'; for (let i = 1; i < e.length; i++) { const k = i / e.length; if (hypot(e[i].p[0] - e[i - 1].p[0], e[i].p[1] - e[i - 1].p[1]) > 170) continue; for (const [w, col, o] of [[u * 11, TONO[eq].chispa, .3], [u * 5, '#ffffff', .4]]) { c.globalAlpha = k * o; c.strokeStyle = col; c.lineWidth = w * k; c.beginPath(); c.moveTo(...e[i - 1].p); c.lineTo(...e[i].p); c.stroke(); } } c.restore(); }
  }
  let dtPinta = 0;
  function gente() {
    const lx = lineaX(), base = AH + 6;
    for (const fila of [0, 1]) for (const g of GENTE) {
      if (g.fila !== fila) continue; const x = g.k * AW, eq = x < lx ? 0 : 1, a = J.animo[eq], q = TONO[eq].c, s = g.s * (fila ? 1 : .86), y = base - (fila ? 0 : 13) - abs(sin(t * (3 + a * 3.4) * g.v + g.f)) * (3 + a * 15), b = sin(t * (4 + a * 3) * g.v + g.f);
      c.fillStyle = c.strokeStyle = fila ? q[3] : q[2]; c.globalAlpha = fila ? .94 : .8; c.lineCap = 'round';
      c.beginPath(); c.arc(x, y - 40 * s, 10.5 * s, 0, TAU); c.fill(); c.beginPath(); c.moveTo(x - 17 * s, y + 24); c.lineTo(x - 16 * s, y - 16 * s); c.quadraticCurveTo(x - 14 * s, y - 28 * s, x, y - 28 * s); c.quadraticCurveTo(x + 14 * s, y - 28 * s, x + 16 * s, y - 16 * s); c.lineTo(x + 17 * s, y + 24); c.fill();
      c.lineWidth = 6.5 * s; const mano = (d, dx, dy) => { c.beginPath(); c.moveTo(x + d * 13 * s, y - 20 * s); c.lineTo(x + d * dx * s, y - dy * s); c.stroke(); };
      if (g.tipo === 'brazos') { mano(-1, 20 + b * 3, 52); mano(1, 20 - b * 3, 52); } else if (g.tipo === 'puno') mano(1, 17 + b * 3, 54 + b * 4);
      else if (g.tipo === 'palo') { mano(1, 18 + b * 4, 48); c.strokeStyle = TONO[eq].luz; c.lineWidth = 4 * s; c.globalAlpha = .95; c.beginPath(); c.moveTo(x + (18 + b * 4) * s, y - 48 * s); c.lineTo(x + (20 + b * 12) * s, y - 72 * s); c.stroke(); }
      else { mano(1, 16, 50); const px = x + 16 * s, py = y - 50 * s, top = py - 36 * s; c.lineWidth = 3 * s; c.beginPath(); c.moveTo(px, py + 8); c.lineTo(px + b * 3, top); c.stroke(); c.globalAlpha = 1; c.fillStyle = q[1]; c.beginPath(); c.moveTo(px + b * 3, top); for (let i = 1; i <= 8; i++) c.lineTo(px + b * 3 + i * 5.4 * s, top + sin(t * 7 * g.v + g.f - i * .75) * i * .75 * s + i * .5); for (let i = 8; i >= 0; i--) c.lineTo(px + b * 2 + i * 5.4 * s, top + 24 * s + sin(t * 7 * g.v + g.f - i * .75) * i * .75 * s - i * .3); c.fill(); c.fillStyle = 'rgba(255,255,255,.92)'; const ex = px + b * 3 + 21 * s, ey = top + 13 * s + sin(t * 7 * g.v + g.f - 3) * 2.6; if (eq) rayo(c, ex, ey, 8 * s); else estrella(c, ex, ey, 7 * s); c.fill(); }
    }
    c.globalAlpha = 1;
  }
  function vuelan() {
    for (const g of globos) {
      const k = tope(g.t / g.d, 0, 1), e = k * k * .35 + k * .65, x = mezcla(g.x0, g.x1(), e), y = mezcla(g.y0, g.y1, e) - sin(k * PI) * g.alto, m = g.m, apa = min(1, k * 6), r = g.r * (.7 + .3 * apa) * (k > .93 ? 1 + (k - .93) * 3 : 1);
      c.save(); c.globalCompositeOperation = 'lighter'; for (let i = 5; i > 0; i--) { const q = max(0, e - i * .035), kk = max(0, k - i * .035); c.globalAlpha = .26 * (1 - i / 6); pon(brillo(TONO[g.eq].chispa), mezcla(g.x0, g.x1(), q), mezcla(g.y0, g.y1, q) - sin(kk * PI) * g.alto, r / 32 * (1.7 - i * .14)); } c.globalAlpha = .55; pon(brillo(TONO[g.eq].luz), x, y, r / 32 * 1.55); c.restore();
      c.save(); c.translate(x, y); c.rotate(g.g * (1 - k) + sin(t * 9 + g.g * 20) * .05); pon(foto(m.user, g.eq), 0, 0, r / 52); c.restore();
      if (m.tipo !== 'chat' || r > 30) icono(c, m.tipo, m.img, x + r * .74, y + r * .7, r * (m.tipo === 'regalo' ? .46 : .4)); else icono(c, 'chat', '', x + r * .8, y - r * .75, r * .42);
      if (m.tipo === 'regalo' && m.user?.nick) { const s = letrero(m.user.nick.slice(0, 16) + (m.n > 1 ? '  ×' + m.n : ''), 19, { b: TONO[g.eq].c[3], g: .2 }); pon(s, tope(x, s.w / 2, AW - s.w / 2), y + r + 18); }
    }
  }
  function efectos() {
    c.save(); for (const p of chispas) {
      const k = p.t / p.d, a = 1 - k * k; c.globalAlpha = a; c.fillStyle = c.strokeStyle = p.col;
      if (p.tipo === 'raya') { c.globalCompositeOperation = 'lighter'; c.lineWidth = p.r * (1 - k * .6); c.lineCap = 'round'; c.beginPath(); c.moveTo(p.x, p.y); c.lineTo(p.x - p.vx * .045, p.y - p.vy * .045); c.stroke(); }
      else if (p.tipo === 'luz') { c.globalCompositeOperation = 'lighter'; pon(brillo(p.col === '#ffffff' ? '#ffffff' : p.col), p.x, p.y, p.r / 13 * (1 - k * .5)); }
      else { c.globalCompositeOperation = 'source-over'; c.save(); c.translate(p.x, p.y); c.rotate(p.a); if (p.tipo === 'estrella') { estrella(c, 0, 0, p.r * 2.6 * (1 - k * .4)); c.fill(); } else { c.scale(1, abs(cos(p.a * 1.7)) * .9 + .1); c.fillRect(-p.r, -p.r * .55, p.r * 2, p.r * 1.1); } c.restore(); }
    }
    c.globalCompositeOperation = 'lighter'; for (const a of aros) { const k = sale(a.t / a.d); c.globalAlpha = (1 - k) * .9; c.strokeStyle = TONO[a.eq].luz; c.lineWidth = 16 * (1 - k) + 1.5; c.beginPath(); c.ellipse(a.x, a.y, a.r * k * .72, a.r * k, INCLINA, 0, TAU); c.stroke(); } c.restore();
  }
  function palabras() { for (const l of letras) { const k = l.t / l.d, e = min(1, l.t / .2), s = mezcla(.3, 1, rebote(e)) * (k > .82 ? 1 + (k - .82) * 1.2 : 1); c.save(); c.globalAlpha = min(1, e * 1.6) * (k > .82 ? 1 - (k - .82) / .18 : 1); c.translate(l.x, l.y - k * 26); c.rotate(l.a); pon(l.s(), 0, 0, s); c.restore(); } }
  /** Franja con el primer plano del personaje cuando llega un súper. */
  function franja() {
    if (!corte || corte.t > .82) return; const { eq, t: q } = corte, d = LADO[eq], en = sale(min(1, q / .2)), fu = q > .54 ? ((q - .54) / .28) ** 2 : 0, x = -d * AW * 1.15 * (1 - en) + d * AW * 1.2 * fu, y = AH * .43, h = 132 * (1 - fu * .5);
    c.save(); c.translate(x, 0); c.beginPath(); c.moveTo(-60, y - h * .5 + 26); c.lineTo(AW + 60, y - h * .5 - 26); c.lineTo(AW + 60, y + h * .5 - 26); c.lineTo(-60, y + h * .5 + 26); c.closePath(); const g = c.createLinearGradient(0, 0, AW, 0); g.addColorStop(eq ? 1 : 0, TONO[eq].c[1]); g.addColorStop(eq ? 0 : 1, TONO[eq].c[3]); c.fillStyle = g; c.fill(); c.lineWidth = 6; c.strokeStyle = '#fff'; c.stroke(); c.clip();
    c.globalAlpha = .35; c.fillStyle = '#fff'; for (let i = 0; i < 16; i++) { const l = 90 + (i * 53) % 170, px = ((i * 137 + q * 2300) % (AW + 400)) - 200, py = y - h / 2 + (i * 29) % h; c.fillRect(eq ? AW - px : px, py + 26 - (eq ? AW - px : px) / AW * 52, l, 2 + i % 3); } c.globalAlpha = 1;
    const cx = eq ? AW * .77 : AW * .23; c.save(); c.translate(cx + d * (q * 26 - 12), y + 10 - (cx / AW - .5) * 52); c.scale(d * 3.5, 3.5); cabeza(c, F[eq].quien, 'ataca', .5, 0); c.restore();
    const s = letrero('¡SÚPER ' + J.equipos[eq].name + '!', 62, { r: ['#ffffff', '#ffe25a'], b: TONO[eq].c[3], g: .16, inc: .2, max: AW * .52 }); c.save(); c.translate(eq ? AW * .36 : AW * .64, y - ((eq ? .36 : .64) - .5) * 52); c.rotate(-.054); pon(s, 0, 0, mezcla(1.5, 1, en)); c.restore(); c.restore();
  }

  // ---------- marcador ----------
  function fuego(x, y, w, h) {
    for (const [k, col] of [[1, '#ff3b1f'], [.76, '#ff9421'], [.5, '#ffe45c']]) { c.fillStyle = col; c.beginPath(); c.moveTo(x - w * k * .5, y); for (let i = 0; i <= 8; i++) { const p = i / 8, a = h * k * (.45 + .55 * sin(p * PI)) * (.72 + .28 * sin(t * 13 + i * 2.1 + k * 5)) * (i % 2 ? 1 : .56); c.quadraticCurveTo(x + (p - .5) * w * k - w * .05, y - a * .5, x + (p - .5) * w * k, y - a); } c.lineTo(x + w * k * .5, y); c.quadraticCurveTo(x, y + h * .2 * k, x - w * k * .5, y); c.fill(); }
  }
  const ficha = eq => hecha('#c' + eq, 74, 74, g => { g.save(); g.beginPath(); g.arc(37, 37, 33, 0, TAU); const d = g.createLinearGradient(0, 0, 0, 74); d.addColorStop(0, '#ffffff'); d.addColorStop(1, TONO[eq].c[0]); g.fillStyle = d; g.fill(); g.clip(); g.translate(eq ? 38 : 36, 42); g.scale(LADO[eq] * 1.32, 1.32); cabeza(g, F[eq].quien, 'feliz', 0, 0); g.restore(); g.strokeStyle = TONO[eq].c[1]; g.lineWidth = 5; g.beginPath(); g.arc(37, 37, 33, 0, TAU); g.stroke(); g.strokeStyle = '#fff'; g.lineWidth = 2; g.beginPath(); g.arc(37, 37, 30.5, 0, TAU); g.stroke(); });
  function marcador() {
    const w = min(292, AW * .405), lider = J.puntos[0] === J.puntos[1] ? (J.x > .12 ? 0 : J.x < -.12 ? 1 : -1) : J.puntos[0] > J.puntos[1] ? 0 : 1;
    for (const eq of [0, 1]) {
      const e = J.equipos[eq], d = LADO[eq], borde = eq ? AW - 14 : 14, X = q => borde + d * q, y = 44;
      const placa = hecha('P' + eq + e.name, w + 20, 76, g => { g.translate(eq ? w + 10 : 10, 38); g.scale(d, 1); const f = g.createLinearGradient(0, 0, w, 0); f.addColorStop(0, TONO[eq].c[2]); f.addColorStop(.62, TONO[eq].c[3]); f.addColorStop(1, '#120b22'); g.fillStyle = f; g.strokeStyle = '#ffffff'; g.lineWidth = 3; g.beginPath(); g.moveTo(26, -25); g.lineTo(w - 4, -25); g.lineTo(w - 22, 25); g.lineTo(26, 25); g.closePath(); g.lineJoin = 'round'; g.fill(); g.stroke(); g.fillStyle = 'rgba(255,255,255,.16)'; g.beginPath(); g.moveTo(26, -23); g.lineTo(w - 6, -23); g.lineTo(w - 13, -3); g.lineTo(26, -3); g.fill(); });
      c.drawImage(placa.x, eq ? AW - 14 - w - 10 : 4, y - 38, placa.w, placa.h); const nx = X(w - 52), sal = J.salto[eq];
      if (lider === eq) fuego(nx, y + 22, 78, 66 + (sal < 1 ? 40 * (1 - sal) : 0));
      pon(letrero(e.name, 29, { b: TONO[eq].c[3], g: .16, max: w - 164 }), X(74 + (w - 164) / 2), y + 1);
      const k = sal < .7 ? 1 + sin(min(1, sal / .7) * PI) * .75 : 1; pon(letrero(String(J.puntos[eq]), 42, { r: lider === eq ? ['#ffffff', '#fff0a8'] : ['#ffffff', '#e8e2f5'], b: '#170c28', g: .2, max: 74 }), nx, y + 1, k);
      if (sal < 1.3) { c.globalAlpha = 1 - sal / 1.3; pon(letrero('+1', 34, { r: ['#fffbe0', '#ffc933'], b: '#3a1606', g: .2 }), nx + d * 58, y + 20 - sal * 26); c.globalAlpha = 1; }
      pon(ficha(eq), X(33), y, 1 + (sal < .5 ? .16 * sin(sal / .5 * PI) : 0));
      const u = J.ultimo[eq]; if (u) {
        const pw = 200, en = rebote(min(1, (t - u.t0) / .28)), pu = 1 + max(0, .16 - (t - u.t) * .8), py = y + 54; c.save(); c.translate(X(pw / 2 + 4) - d * (1 - en) * pw * 1.2, py); c.scale(pu, pu); c.fillStyle = 'rgba(16,8,30,.8)'; c.beginPath(); c.roundRect(-pw / 2, -19, pw, 38, 19); c.fill();
        pon(foto(u.u, eq), -d * (pw / 2 - 19), 0, .33); icono(c, u.tipo, u.img, d * 25, 0, 12); pon(letrero('×' + (u.n > 9999 ? floor(u.n / 1000) + 'k' : u.n), 21, { b: '', g: .02, max: 44 }), d * 69, 1); const nn = letrero((u.u?.nick || '').slice(0, 14) || '—', 15, { b: '', g: .02, max: 60 }); pon(nn, -d * 27, 1); c.restore();
      }
    }
    // Etiqueta de directo.
    c.save(); c.translate(AW / 2, 32); const lw = 74; c.fillStyle = '#f0264f'; c.beginPath(); c.roundRect(-lw / 2, -14, lw, 28, 8); c.fill(); c.fillStyle = '#fff'; c.globalAlpha = .55 + .45 * sin(t * 4); c.beginPath(); c.arc(-lw / 2 + 15, 0, 4.6, 0, TAU); c.fill(); c.globalAlpha = 1; pon(letrero('LIVE', 17, { b: '', g: .02 }), 10, .5); c.restore();
  }
  /** Cómo se ayuda a cada equipo. En horizontal va en las esquinas de abajo; en vertical, encima de la arena. */
  function ayuda() {
    for (const eq of [0, 1]) {
      const e = J.equipos[eq], a = imagen(e.img), b = imagen(e.sup), clave = [eq, e.name, e.di, !!a, !!b, vertical].join('|');
      if (!vertical) {
        const s = hecha('H' + clave, 250, 40, (g, w, h) => { const x0 = 2; g.fillStyle = 'rgba(16,8,30,.8)'; g.strokeStyle = TONO[eq].c[1]; g.lineWidth = 2; let x = x0 + 14; const l = []; if (e.di) l.push(['t', e.di]); if (e.img) l.push(['i', e.img, '']); if (e.sup) l.push(['i', e.sup, 'SÚPER']); g.font = letra(16); const an = l.map(q => q[0] === 't' ? g.measureText('«' + q[1] + '»').width + 26 : 28 + (q[2] ? g.measureText(q[2]).width * .82 + 5 : 0)), tw = an.reduce((p, q) => p + q, 0) + (l.length - 1) * 13 + 28; if (!l.length) return; if (eq) g.translate(w - tw - 4, 0); g.beginPath(); g.roundRect(x0, 3, tw, 34, 17); g.fill(); g.stroke(); g.textBaseline = 'middle';
          l.forEach((q, i) => { if (q[0] === 't') { icono(g, 'chat', '', x + 9, 20, 8.5); g.fillStyle = '#fff'; g.font = letra(16); g.fillText('«' + q[1] + '»', x + 24, 21); } else { icono(g, 'regalo', q[1], x + 13, 20, 12); if (q[2]) { g.fillStyle = '#ffe25a'; g.font = letra(13); g.fillText(q[2], x + 31, 21); } } x += an[i] + 13; }); });
        c.drawImage(s.x, eq ? AW - 12 - s.w : 12, AH - 48, s.w, s.h);
      } else {
        const h = min(170, AY - max(10, AY * .36) - 14); if (h < 80) continue; const s = hecha('V' + clave + round(h), 340, h, (g, w) => {
          g.fillStyle = 'rgba(16,8,30,.8)'; g.strokeStyle = TONO[eq].c[1]; g.lineWidth = 3; g.beginPath(); g.roundRect(3, 3, w - 6, h - 6, 18); g.fill(); g.stroke(); g.fillStyle = TONO[eq].c[1]; g.beginPath(); g.roundRect(3, 3, w - 6, 40, [18, 18, 0, 0]); g.fill(); g.fillStyle = '#fff'; g.font = letra(23); g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(e.name, w / 2, 25, w - 30); g.textAlign = 'left';
          const l = [e.di && ['chat', '', `Escribe «${e.di}»`], e.img && ['regalo', e.img, 'Golpe'], e.sup && ['regalo', e.sup, 'SÚPER golpe']].filter(Boolean), an = (h - 54) / 3; l.forEach((q, i) => { const y = 47 + an * (i + .5); icono(g, q[0], q[1], 40, y, min(15, an * .42)); g.fillStyle = i === 2 ? '#ffe25a' : '#fff'; g.font = letra(min(23, an * .66), 800); g.fillText(q[2], 72, y + 1, w - 90); }); });
        c.drawImage(s.x, eq ? AW - 12 - 340 : 12, -h - 10, 340, h);
      }
    }
    // De quién es el juego: va siempre.
    const f = letrero('LiveTok · TikTok @nightkronzz', 13, { b: '#1a0a22', g: .16 }); c.globalAlpha = .85; pon(f, AW / 2, AH - 10); c.globalAlpha = 1;
  }
  function cuentaAtras() {
    const cu = J.cuenta; if (!cu) return; const falta = max(0, cu.fin - (cu.para || performance.now())) / 1000, n = tope(ceil(falta), 1, 10), eq = 1 - cu.gana, e = J.equipos[eq], en = rebote(min(1, cu.t / .3)), x = AW * (cu.gana ? 1 : 0) + LADO[cu.gana] * AW * (vertical ? .35 : .44), y = AH * .5, urge = n <= 3, late = t - (cu.pum || 0);
    c.save(); c.translate(x, y); c.scale(en, en); const R = 82; c.globalAlpha = .82; c.fillStyle = '#12081f'; c.beginPath(); c.arc(0, 0, R, 0, TAU); c.fill(); c.globalAlpha = 1; c.lineCap = 'round'; c.lineWidth = 13; c.strokeStyle = 'rgba(255,255,255,.18)'; c.beginPath(); c.arc(0, 0, R, 0, TAU); c.stroke(); c.strokeStyle = urge ? '#ff3b3b' : '#ffd84a'; c.beginPath(); c.arc(0, 0, R, -PI / 2, -PI / 2 + TAU * tope(falta / 10, 0, 1)); c.stroke();
    if (!cu.para) { c.globalAlpha = .5 * max(0, 1 - late * 2.4); c.lineWidth = 5; c.beginPath(); c.arc(0, 0, R + late * 120, 0, TAU); c.stroke(); c.globalAlpha = 1; }
    pon(letrero(String(n), 104, { r: urge ? ['#ffffff', '#ff8a7a'] : ['#ffffff', '#ffe25a'], b: urge ? '#7a0c18' : '#4a2a00', g: .09 }), 0, 4, 1 + .34 * max(0, 1 - late * 5)); c.restore();
    if (cu.para) return;
    c.save(); c.translate(x, y - 124 * en); c.rotate(-.03 + sin(t * 18) * .006 * (urge ? 2 : 1)); pon(letrero(`¡${e.name} AL BORDE!`, 44, { r: ['#ffffff', TONO[eq].c[0]], b: TONO[eq].c[2], b2: '#ffffff', g: .16, inc: .16, max: AW * .62 }), 0, 0, en); c.restore();
    // Cómo salvarlos.
    { const a = imagen(e.img), s = hecha(['K', eq, e.di, e.name, !!a].join('|'), 400, 50, (g, w, h) => { g.font = letra(20); const p = [['t', '¡Ayuda!'], ...(e.di ? [['t', `«${e.di}»`]] : []), ...(e.di && e.img ? [['t', 'o']] : []), ...(e.img ? [['i', e.img]] : [])], an = p.map(q => q[0] === 't' ? g.measureText(q[1]).width : 32), tw = an.reduce((q, r) => q + r, 0) + (p.length - 1) * 10 + 36; g.translate((w - tw) / 2, 0); g.fillStyle = 'rgba(16,8,30,.88)'; g.strokeStyle = '#fff'; g.lineWidth = 2; g.beginPath(); g.roundRect(0, 5, tw, 40, 20); g.fill(); g.stroke(); let q = 18; g.textBaseline = 'middle'; p.forEach((z, i) => { if (z[0] === 't') { g.fillStyle = i ? '#fff' : '#ffe25a'; g.fillText(z[1], q, 26); } else icono(g, 'regalo', z[1], q + 16, 25, 14); q += an[i] + 10; }); }); pon(s, x, y + 124, en * (1 + sin(t * 7) * .025)); }
  }

  function pinta() {
    const k = E * dpr; c.setTransform(k, 0, 0, k, 0, AY * k); const m = temblor * temblor * 11; if (m) c.translate(sin(t * 71) * m, cos(t * 59) * m);
    escenario(); if (sombra) { c.fillStyle = `rgba(14,4,26,${.46 * sombra})`; const eq = J.cuenta ? J.cuenta.gana : -1; if (eq >= 0) lados(eq, () => c.fillRect(-40, -AY - 20, AW + 80, TOT + 40)); } linea();
    // Detrás va el que recibe.
    const de = F[0].ocupado && CLIPS[F[0].clip.n].golpe ? 1 : F[1].ocupado && CLIPS[F[1].clip.n].golpe ? 0 : J.x > 0 ? 1 : 0; emblema(); luchador(de); luchador(1 - de);
    efectos(); gente();
    if (vertical) { const g = c.createLinearGradient(0, AH - 30, 0, AH + 90); g.addColorStop(0, 'rgba(14,6,26,0)'); g.addColorStop(1, 'rgba(14,6,26,.94)'); c.fillStyle = g; c.fillRect(-40, AH - 30, AW + 80, 121); c.fillStyle = 'rgba(14,6,26,.94)'; c.fillRect(-40, AH + 90, AW + 80, TOT - AY - AH - 60); const a = c.createLinearGradient(0, -AY, 0, 0); a.addColorStop(0, 'rgba(14,6,26,.9)'); a.addColorStop(1, 'rgba(14,6,26,.25)'); c.fillStyle = a; c.fillRect(-40, -AY - 20, AW + 80, AY + 20); }
    vuelan(); franja(); palabras(); if (m) c.setTransform(k, 0, 0, k, 0, AY * k); cuentaAtras(); marcador(); ayuda();
    if (letras.some(l => l.t < .9 && l.d > 1.5)) palabras();
    if (destello > .01) { c.globalAlpha = destello; c.fillStyle = '#fff'; c.fillRect(-40, -AY - 20, AW + 80, TOT + 40); c.globalAlpha = 1; }
  }

  // ---------- bucle ----------
  let antes = 0, medido = 0, cuadros = 0, peor = 0; const MED = window.DUELO = { fps: 0, ms: 0, J, F, S, llega: m => recibe(m) };
  function cuadro(ahora) {
    requestAnimationFrame(cuadro); if (!antes) { antes = medido = ahora; return; } const real = min(.05, (ahora - antes) / 1000); peor = max(peor, ahora - antes); antes = ahora; if (!W) { mide(); if (!W) return; } const a = performance.now(); dtPinta = real * (lento ? .32 : 1);
    paso(real); pinta(); MED.ms += (performance.now() - a - MED.ms) * .05; cuadros++;
    if (ahora - medido > 2000) { const f = cuadros * 1000 / (ahora - medido); MED.fps = f; MED.peor = peor; peor = 0; cuadros = 0; if (document.visibilityState === 'visible') { // Si el PC no llega, se baja un poco la definición antes que perder fluidez.
      if ((f < 50 && MED.ms > 9) && calidad > .55) { calidad -= .15; mide(); } } medido = ahora; }
  }
  function recibe(m) { if (m.cuenta) m.cuentaFin = performance.now() + m.cuenta.ms; llega(m); }
  LT.on(m => { if (m.kind === 'duelo') recibe(m); });
  mide(); requestAnimationFrame(cuadro); document.fonts?.load(letra(40)).then(() => { guardadas = new Map(); });
  if (window.DUELO_IMAGENES) F.forEach(l => imagenes(l, window.DUELO_IMAGENES));

  // =====================================================================
  // Vista previa del panel: una partida de ejemplo, con las mismas reglas.
  // =====================================================================
  if (LT.preview) {
    const D = { pos: .1, puntos: [2, 1], cuenta: null, fin: 0 }, g = LT.demoGift, vista = q => ({ kind: 'duelo', pos: D.pos, puntos: [...D.puntos], cuenta: D.cuenta === null ? null : { gana: D.cuenta, ms: max(0, D.fin - performance.now()) }, ...q }); let gana = 0;
    recibe(vista({ que: 'estado', equipos: [{ name: 'CHICAS', di: 'G', img: g.image, sup: '' }, { name: 'CHICOS', di: 'B', img: '', sup: '' }], sonido: false, volumen: 0 }));
    const toca = () => {
      const u = uno(LT.demoUsers), user = { id: u.nick, nick: u.nick }; let e = D.cuenta !== null ? D.cuenta : random() < .72 ? gana : 1 - gana; const r = random(), x = r < .55 ? { tipo: 'chat', n: 1, f: .05 } : r < .9 ? { tipo: 'regalo', n: 1, f: .14, img: e ? '' : g.image } : { tipo: 'regalo', n: 1, f: .3, sup: true, img: '' };
      let que = 'apoyo'; if (D.cuenta === null) { D.pos = tope(D.pos + LADO[e] * x.f, -1, 1); if (abs(D.pos) >= .995) { que = 'cuenta'; D.puntos[e]++; D.cuenta = e; D.fin = performance.now() + 10000; setTimeout(() => { const p = 1 - D.cuenta; D.cuenta = null; D.pos = LADO[p] * .16; gana = p; recibe(vista({ que: 'rescate', eq: p })); }, 9000); } }
      recibe(vista({ que, eq: e, user, ...x })); setTimeout(toca, D.cuenta !== null ? 1500 : al(420, 1300));
    }; setTimeout(toca, 700);
  }

  // =====================================================================
  // En su propia ventana: barra para moverla, cambiar la forma o cerrarla. Solo se ve con el ratón encima, así no sale en la captura.
  // =====================================================================
  if (LT.param('ventana') === '1') {
    const b = document.getElementById('barra'), manda = x => fetch('/api/duelo', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(x) }).catch(() => 0); let q; b.hidden = false; document.documentElement.classList.add('quieto');
    addEventListener('mousemove', () => { document.documentElement.classList.remove('quieto'); clearTimeout(q); q = setTimeout(() => document.documentElement.classList.add('quieto'), 1600); }); document.addEventListener('mouseleave', () => document.documentElement.classList.add('quieto'));
    addEventListener('mousedown', e => { if (e.button === 0 && !e.target.closest('button')) manda({ op: 'mover' }); });
    const gira = b.querySelector('[data-f]'), pone = () => { gira.textContent = vertical ? 'Horizontal' : 'Vertical'; }; pone(); addEventListener('resize', pone); gira.onclick = () => manda({ op: 'abrir', formato: vertical ? 'h' : 'v' }); b.querySelector('[data-r]').onclick = () => manda({ op: 'reiniciar' }); b.querySelector('[data-x]').onclick = () => manda({ op: 'cerrar' });
    addEventListener('contextmenu', e => e.preventDefault());
  }
})();
