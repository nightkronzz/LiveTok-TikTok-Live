// Conexión compartida de los overlays con LiveTok. Fondo transparente para OBS / LIVE Studio.
window.LT = {
  // Lo que pone LiveTok en la página al servirla: qué overlay es (id), versión (v), diseño guardado (dis) y direcciones de este PC (hosts).
  page: window.LT_PAGE || {},
  preview: new URLSearchParams(location.search).has('preview'),
  handlers: [],
  on(handler) { LT.handlers.push(handler); LT.connect(); },
  el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  },
  img(src, cls) { const i = document.createElement('img'); if (cls) i.className = cls; if (src) i.src = src; else i.style.visibility = 'hidden'; return i; },
  param(k, d) { return LT.q.get(k) ?? d; },
  fmt(n) { return Number(n || 0).toLocaleString('es'); },
  demoUsers: [
    { nick: 'Valentina', coins: 1250, likes: 3400, points: 15200 }, { nick: 'Mateo_gg', coins: 980, likes: 2100, points: 11800 },
    { nick: 'Sofi✨', coins: 540, likes: 1800, points: 9400 }, { nick: 'CarlosMC', coins: 300, likes: 950, points: 6100 }, { nick: 'Lu', coins: 120, likes: 400, points: 2300 }
  ]
};

// =====================================================================
// DISEÑO GUARDADO: lo que se elige en el panel se guarda en LiveTok y llega aquí, así que la URL no cambia nunca.
//   · Lo guardado manda sobre los parámetros de diseño de la URL (las URL antiguas llevaban el diseño dentro y también se actualizan).
//   · ?fijo=1  se queda con el diseño de la URL aunque se cambie en el panel (para tener dos iguales con distinto diseño).
//   · Los demás parámetros (?key, ?mode, ?only, ?screen, ?from…) siempre salen de la URL.
// =====================================================================
// Se aplican al vuelo con LT.restyle(); los demás recargan el overlay.
LT.LIVE = new Set('scale bg skin align accent plain keepc flat hide st frame card cardop radius bw bcolor pad boxw rot op font fs fw ls up it ow oc tcolor tshadow tshc rowbg rowop rowr rowbw rowbc rowgap rowpad avsz avr avring icsz barc barc2 barbg barh barr loop el css'.split(' '));
LT.mix = dis => {
  const q = new URLSearchParams(location.search);
  if (!dis || LT.preview || q.has('fijo')) return q;
  const keys = new Set([...LT.LIVE, 'theme', 'tx', 'in', 'idle', 'aspeed', 'update', ...(dis.own || [])]); keys.delete('screen');
  // Diseño traído de una versión anterior y sin tocar desde entonces: si la URL lleva el suyo, se respeta.
  if (dis.mig && [...q.keys()].some(k => keys.has(k))) return q;
  for (const k of keys) q.delete(k);
  for (const [k, v] of new URLSearchParams(dis.q || '')) if (keys.has(k)) q.set(k, v);
  return q;
};
LT.q = LT.mix(LT.page.dis);
LT.P = { get: k => LT.q.get(k) };
/** Cambia el diseño sin recargar. Devuelve false si algún cambio necesita recargar la página. */
LT.apply = query => {
  const a = LT.q, b = new URLSearchParams(query), emo = q => (q.get('hide') || '').split(',').includes('emo');
  const dif = [...new Set([...a.keys(), ...b.keys()])].filter(k => k !== 'preview' && k !== 'key' && a.get(k) !== b.get(k));
  if (!dif.length) return true;
  if (!dif.every(k => LT.LIVE.has(k)) || emo(a) !== emo(b)) return false;
  LT.restyle(query); return true;
};

// =====================================================================
// CONEXIÓN: una por overlay. Se recupera sola si se cierra LiveTok, se corta la red, se duerme el otro PC o cambia su IP.
// =====================================================================
(() => {
  const Q = new URLSearchParams(location.search), key = Q.get('key') || '', PAGE = LT.page;
  let started = false, linked = false, fails = 0, boot = '', cacheT = 0, designT = 0;
  // Solo se recarga con LiveTok respondiendo (acaba de mandar algo). Como mucho 8 veces cada 15 s cada overlay, para que nunca entre en bucle.
  const reload = () => {
    const now = Date.now(), K = 'ltReload ' + PAGE.id; let last = [];
    try { last = JSON.parse(sessionStorage[K] || '[]').filter(t => now - t < 15000); if (last.length >= 8 || now - (last.at(-1) || 0) < 600) return false; sessionStorage[K] = JSON.stringify([...last, now]); } catch { }
    location.reload(); return true;
  };
  // OBS guarda la página para poder abrirla con LiveTok cerrado: se renueva cuando cambia el diseño.
  const renew = () => { clearTimeout(cacheT); cacheT = setTimeout(() => fetch(location.href, { cache: 'reload' }).catch(() => {}), 1200); };
  const design = dis => {
    if (LT.preview || !PAGE.id) return;
    clearTimeout(designT);
    if (LT.apply(LT.mix(dis).toString())) { if (JSON.stringify(dis) !== JSON.stringify(PAGE.dis ?? null)) { PAGE.dis = dis; renew(); } } else if (!reload()) designT = setTimeout(() => design(dis), 700);
  };
  const hello = m => {
    if (LT.preview) return;
    // Se abrió antes que LiveTok, LiveTok se reinició o trae una versión nueva: se vuelve a cargar entero, con todos sus datos.
    const again = (!linked && fails) || (boot && m.boot !== boot) || (PAGE.v && m.v !== PAGE.v);
    linked = true; fails = 0; boot = m.boot;
    if (again && reload()) return;
    design(m.dis);
  };
  // El PC de LiveTok ya no contesta en esta dirección: se prueba con su nombre en la red y sus otras IP.
  const search = () => {
    if (!key || LT.preview) return;
    for (const h of PAGE.hosts || []) {
      if (h === location.host) continue;
      const i = new Image(); i.onload = () => { if (fails) location.replace(location.href.replace('//' + location.host, '//' + h)); };
      i.src = `http://${h}/icons/bolt.svg?key=${encodeURIComponent(key)}&t=${Date.now()}`;
    }
  };
  const open = () => {
    // Si se abre antes que LiveTok no se ve nada hasta conectar (y entonces se recarga entero).
    let done = false, seen = performance.now(), ws;
    const end = () => { if (done) return; done = true; clearInterval(watch); try { ws.onclose = ws.onmessage = null; ws.close(); } catch { } fails++; if (!linked && !LT.preview) document.documentElement.style.visibility = 'hidden'; if (fails === 2 || fails % 8 === 0) search(); setTimeout(open, 1500); };
    // LiveTok manda un latido cada 8 s: si no llega nada, la conexión está muerta aunque parezca abierta.
    const watch = setInterval(() => { if (performance.now() - seen > (ws.readyState === 1 ? 25000 : 10000)) end(); }, 2500);
    try { ws = new WebSocket(`ws://${location.host}/ws?` + new URLSearchParams({ ...(LT.preview || !PAGE.id ? {} : { ov: PAGE.id }), ...(key ? { key } : {}) })); } catch { ws = {}; return end(); }
    ws.onmessage = e => {
      seen = performance.now(); const m = JSON.parse(e.data);
      if (m.kind === 'latido') return;
      if (m.kind === 'hola') return hello(m);
      if (m.kind === 'diseno') return design(m.dis);
      if (m.kind === 'recarga') { if (!LT.preview && (!m.ov || m.ov === PAGE.id)) reload(); return; }
      // ?only=kick|twitch|tiktok filtra los eventos en todos los overlays.
      if (m.kind === 'event' && LT.platformOk && !LT.platformOk(m.event)) return;
      // Mensaje borrado o persona silenciada: fuera también de lo que ya está en pantalla.
      if (m.kind === 'borra') document.querySelectorAll('[data-de]').forEach(x => { if ((m.mid && x.dataset.mid === m.mid) || (m.id && x.dataset.de === m.id)) x.remove(); });
      for (const h of LT.handlers) try { h(m); } catch (x) { console.error(x); }
    };
    ws.onclose = end;
  };
  LT.connect = () => { if (!started) { started = true; open(); } };
  // Los que no escuchan eventos (marcos, nieve, redes…) también se conectan, para recibir su diseño.
  if (!LT.preview) document.addEventListener('DOMContentLoaded', () => LT.connect());
})();

// TEXTOS PROPIOS (1.7): ?tx=<base64url de [[original, nuevo, frase?], …]>. Cambia cualquier texto del overlay.
// Por defecto el texto tiene que coincidir entero; con «frase» = 1 también se cambia dentro de frases más largas.
(() => {
  const raw = LT.q.get('tx'); if (!raw) return;
  let list = [];
  try { list = JSON.parse(decodeURIComponent(escape(atob(raw.replace(/-/g, '+').replace(/_/g, '/'))))).filter(x => Array.isArray(x) && x[0]); } catch { return; }
  if (!list.length) return;
  const whole = new Map(list.filter(x => !x[2]).map(x => [String(x[0]).trim(), String(x[1] ?? '')]));
  const part = list.filter(x => x[2]).map(x => [String(x[0]), String(x[1] ?? '')]);
  const fix = t => {
    const s = t.nodeValue; if (!s || !s.trim()) return;
    let n = whole.has(s.trim()) ? s.replace(s.trim(), whole.get(s.trim())) : s;
    for (const [a, b] of part) if (n.includes(a)) n = n.split(a).join(b);
    if (n !== s) t.nodeValue = n;
  };
  const walk = r => { if (r.nodeType === 3) return fix(r); if (r.nodeType !== 1 || /^(SCRIPT|STYLE)$/.test(r.tagName)) return; const w = document.createTreeWalker(r, NodeFilter.SHOW_TEXT); const l = []; while (w.nextNode()) l.push(w.currentNode); l.forEach(fix); };
  const go = () => { walk(document.body); new MutationObserver(ms => { for (const m of ms) { if (m.type === 'characterData') fix(m.target); else m.addedNodes.forEach(walk); } }).observe(document.body, { childList: true, subtree: true, characterData: true }); };
  // Antes que el cambio de emojis por imágenes (para que el texto original coincida tal cual).
  if (document.body) go(); else document.addEventListener('DOMContentLoaded', go);
  LT.tx = list;
})();
// IMÁGENES EN VEZ DE EMOJIS (?icons=0 lo desactiva): se cargan antes que el código del overlay.
if (LT.param('icons') !== '0' && document.readyState === 'loading') {
  document.write(`<script src="/icons/map.js${LT.page.v ? '?v=' + LT.page.v : ''}"><\/script><script src="/icons/use.js${LT.page.v ? '?v=' + LT.page.v : ''}"><\/script>` + '<script>document.body ? LTI.watch(document.body) : addEventListener("DOMContentLoaded", () => LTI.watch(document.body))<\/script>');
}
// VISTA PREVIA SIN SONIDO: en el panel (?preview=1) los overlays nunca reproducen audio.
if (LT.preview) {
  HTMLMediaElement.prototype.play = function () { this.muted = true; return Promise.resolve(); };
  window.AudioContext = window.webkitAudioContext = function () { throw new Error('sin audio en la vista previa'); };
  // PAUSA (solo en el editor): mientras está en pausa, lo que iba a pasar espera, y nada desaparece mientras se edita.
  let paused = false, waiting = [];
  const run = (f, a) => typeof f === 'function' ? f(...a) : void 0, st = window.setTimeout.bind(window), si = window.setInterval.bind(window);
  window.setTimeout = (f, ms, ...a) => st(() => paused ? waiting.push(() => run(f, a)) : run(f, a), ms);
  window.setInterval = (f, ms, ...a) => si(() => { if (!paused) run(f, a); }, ms);
  LT.pause = on => { paused = !!on; if (!paused) { const w = waiting; waiting = []; w.forEach(f => f()); } };
}
// =====================================================================
// ADAPTATIVO: tamaño, formato (16:9, 9:16, cuadrado…), fondo y estilo de tarjeta.
// Cada overlay declara su tamaño de diseño en <body data-w data-h data-mode>:
//   mode=fit    → el widget se escala para caber entero en la fuente de OBS (por defecto)
//   mode=width  → se escala según el ancho (listas que crecen hacia arriba)
//   mode=screen → pantalla completa: base 1920×1080 en horizontal o 1080×1920 en vertical
// Parámetros de la URL:
//   ?scale=1.2   multiplicador sobre el tamaño automático (0.3–4)
//   ?bg=none|black|dark|gray|light|white|green|blue|magenta|gradient|#rrggbb
//   ?skin=glass|dark|black|gray|light|white|clear|neon|candy
//   ?align=center|left|right|top|bottom (dónde colocar el widget dentro de la fuente)
// =====================================================================
(() => {
  const P = LT.P;
  const root = document.documentElement;
  const BG = { black: '#000', dark: '#0d0a14', gray: '#3a3a42', light: '#f2eff7', white: '#fff', green: '#00ff00', blue: '#0000ff', magenta: '#ff00ff' };
  const apply = () => {
    const b = document.body; if (!b) return;
    const bg = P.get('bg') || 'none', skin = P.get('skin') || 'glass';
    [...root.classList].forEach(c => { if (/^(skin|align)-|^bg-gradient$/.test(c)) root.classList.remove(c); });
    root.style.background = '';
    accent();
    root.classList.add('skin-' + skin.replace(/[^a-z]/g, ''));
    if (bg === 'gradient') root.classList.add('bg-gradient');
    else if (BG[bg]) root.style.background = BG[bg];
    else if (/^#?[0-9a-f]{3,8}$/i.test(bg)) root.style.background = (bg[0] === '#' ? '' : '#') + bg;
    const align = P.get('align'); if (align) root.classList.add('align-' + align.replace(/[^a-z]/g, ''));
    fit();
  };
  // Color de acento (?accent=ff3366)
  function accent() {
    const acc = (P.get('accent') || '').replace(/[^0-9a-f]/gi, ''), on = acc.length === 6 || acc.length === 3;
    for (const v of ['--lt-accent', '--lt-p2', '--lt-pink']) on ? root.style.setProperty(v, '#' + acc) : root.style.removeProperty(v);
    root.classList.toggle('lt-has-accent', on);
  }
  LT.applyLook = apply;
  accent();
  function fit() {
    const b = document.body; if (!b) return;
    const mode = b.dataset.mode || 'fit';
    const vw = innerWidth, vh = innerHeight;
    const portrait = vh > vw * 1.1;
    root.classList.toggle('lt-portrait', portrait);
    root.classList.toggle('lt-square', !portrait && vw < vh * 1.25);
    let s;
    if (mode === 'screen') s = portrait ? Math.min(vw / 1080, vh / 1920) : Math.min(vw / 1920, vh / 1080);
    else {
      const w = Number(b.dataset.w) || 400, h = Number(b.dataset.h) || 200;
      s = mode === 'width' ? vw / w : Math.min(vw / w, vh / h);
    }
    const SIZE = { s: .8, m: 1, l: 1.25, xl: 1.5 };
    const user = Math.max(.3, Math.min(4, (Number(P.get('scale')) || 1) * (SIZE[P.get('size')] || 1)));
    s = Math.max(.25, Math.min(5, s * user));
    LT.baseScale = s;
    s = Math.max(.05, s * (mode === 'screen' ? 1 : shrink));
    root.style.setProperty('--lt-scale', s.toFixed(4));
    LT.scale = s;
  }
  // AJUSTE AUTOMÁTICO (1.7): si con la letra grande, el tamaño XL, textos largos o muchas filas el overlay
  // no cabe en la fuente de OBS, se reduce lo justo para que se vea entero; si vuelve a sobrar sitio, recupera su tamaño.
  // ?autofit=0 lo desactiva.
  let shrink = 1, busy = false;
  const AUTO = P.get('autofit') !== '0';
  // Lo que está apareciendo, saltando o yéndose no se mide: a mitad de camino se sale de su sitio y, medido así, el overlay se iba encogiendo poco a poco.
  function moviendose() {
    const s = new Set();
    for (const a of document.getAnimations?.() || []) { const f = a.effect; if (a.playState === 'running' && f?.target && !f.pseudoElement && f.getComputedTiming().endTime <= 2500) s.add(f.target); }
    return s;
  }
  function extent(mueve) {
    let R = 0, B = 0, L = Infinity, T = Infinity;
    const visit = e => {
      if (mueve.has(e)) return;
      const cs = getComputedStyle(e);
      if (cs.display === 'none' || cs.visibility === 'hidden' || cs.position === 'fixed' || e.matches('.out, canvas, script, style')) return;
      const r = e.getBoundingClientRect();
      if (r.width > 1 && r.height > 1) { R = Math.max(R, r.right); B = Math.max(B, r.bottom); L = Math.min(L, r.left); T = Math.min(T, r.top); }
      // Lo que queda dentro de una caja con overflow oculto (cintas, ruletas) no cuenta: no se ve fuera de ella.
      if (cs.overflowX !== 'visible' || cs.overflowY !== 'visible') return;
      for (const c of e.children) visit(c);
    };
    document.querySelectorAll('.lt-scale').forEach(visit);
    return { R, B, L, T };
  }
  const sale = ({ R, B, L, T }) => R - Math.min(0, L) > innerWidth + 1 || B - Math.min(0, T) > innerHeight + 1 || L < -1 || T < -1;
  /** Prueba un tamaño algo mayor y, si no cabe, vuelve al que había. Se mide antes de pintar: no se ve ningún salto. */
  function crece(mueve) { const antes = shrink; shrink = Math.min(1, shrink * 1.12); fit(); if (sale(extent(mueve))) { shrink = antes; fit(); } }
  function autofit(repaso) {
    const b = document.body; if (!AUTO || !b || busy || (b.dataset.mode || 'fit') === 'screen' || b.dataset.autofit === '0') return;
    const mueve = moviendose(); if (mueve.size) { clearTimeout(quieto); quieto = setTimeout(autofit, 600); }
    const { R, B, L, T } = extent(mueve); if (!R || !B) return;
    const vw = innerWidth, vh = innerHeight;
    const w = R - Math.min(0, L), h = B - Math.min(0, T);
    let k = 1;
    if (sale({ R, B, L, T })) k = Math.min(vw / Math.max(w, 1), vh / Math.max(h, 1)) * .985;
    else if (shrink < 1 && w < vw * .9 && h < vh * .9) k = Math.min(1 / shrink, Math.min(vw / w, vh / h) * .97);
    else if (shrink < 1 && repaso === true) return crece(mueve);
    if (Math.abs(k - 1) < .01) return;
    shrink = Math.max(.08, Math.min(1, shrink * k));
    busy = true; fit(); requestAnimationFrame(() => { busy = false; });
  }
  let t = 0, quieto = 0; const later = () => { clearTimeout(t); t = setTimeout(autofit, 120); };
  LT.fit = () => { fit(); later(); };
  LT.autofit = autofit;
  addEventListener('resize', () => { shrink = 1; fit(); later(); });
  const startAuto = () => {
    if (!AUTO) return;
    new MutationObserver(later).observe(document.body, { childList: true, subtree: true, characterData: true });
    if (window.ResizeObserver) { const ro = new ResizeObserver(later); document.querySelectorAll('.lt-scale').forEach(e => ro.observe(e)); }
    // Las fuentes y las imágenes tardan un poco en cargar: se vuelve a comprobar unas cuantas veces al abrir.
    [150, 500, 1200, 2500, 4500].forEach(ms => setTimeout(autofit, ms));
    document.fonts?.ready?.then(later);
    setInterval(() => autofit(true), 3000);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', () => { apply(); startAuto(); }); else { apply(); startAuto(); }
})();
// =====================================================================
// TEMA DE INVIERNO (?theme=winter) Y ESTADO EN VIVO COMPARTIDO
// =====================================================================
(() => {
  const root = document.documentElement;
  if (LT.param('theme') === 'winter') {
    root.classList.add('theme-winter');
    const snow = () => {
      if (document.getElementById('lt-snow')) return;
      const c = document.createElement('canvas'); c.id = 'lt-snow';
      c.style.cssText = 'position:fixed;inset:0;width:100%;height:100%;pointer-events:none;z-index:2147483000';
      document.body.appendChild(c);
      const x = c.getContext('2d'); let W, H; const F = [];
      const size = () => { W = c.width = innerWidth; H = c.height = innerHeight; };
      size(); addEventListener('resize', size);
      for (let i = 0; i < 70; i++) F.push({ x: Math.random(), y: Math.random(), r: 1 + Math.random() * 2.6, s: .15 + Math.random() * .5, w: Math.random() * 6.28 });
      (function tick() { x.clearRect(0, 0, W, H); x.fillStyle = 'rgba(255,255,255,.85)';
        for (const f of F) { f.y += f.s / 300; f.w += .01; if (f.y > 1.02) { f.y = -.02; f.x = Math.random(); }
          x.beginPath(); x.arc((f.x + Math.sin(f.w) * .01) * W, f.y * H, f.r, 0, 7); x.fill(); }
        requestAnimationFrame(tick); })();
    };
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', snow); else snow();
  }
})();

// =====================================================================
// DISEÑO A MEDIDA — sirve para todos los overlays. Son parámetros: los pone el panel (diseño guardado) o se escriben en la URL.
// Lo de siempre (1.5): ?frame=0 · ?card=none|hex + ?cardop · ?radius · ?bw + ?bcolor · ?font · ?fs · ?tcolor · ?tshadow=0|1|2|3 · ?loop=0
// MODO SIMPLE: ?plain=1  sin marcos, fondos, brillos ni degradados: quedan los textos (y las fotos o iconos que no se oculten)
//   ?keepc=1  conserva los colores del texto   ?flat=1  solo quita los degradados del texto
// QUITAR PARTES: ?hide=title,name,text,sub,val,num,badge,av,ico,gift,emo,bar,deco,fx
// POR PARTES:   ?st=title.c.ff0000,title.z.140,name.f.impact,name.w.700   (c color · z tamaño % · f letra · w grosor)
// TEXTO:        ?fw=100-900  ?ls=-3..20 (espaciado)  ?up=1 (mayúsculas)  ?it=1 (cursiva)  ?ow=0-10 + ?oc=hex (contorno)  ?tshc=hex (color de sombra)
// FILAS:        ?rowbg=none|hex + ?rowop  ?rowr (esquinas)  ?rowbw + ?rowbc (borde)  ?rowgap  ?rowpad
// CAJA:         ?pad (relleno)  ?boxw (ancho)  ?rot (giro)  ?op (opacidad)
// FOTOS:        ?avsz (tamaño %)  ?avr=0|22|50 (forma)  ?avring=0 (sin aro)   ICONOS: ?icsz (tamaño %)
// BARRAS:       ?barc + ?barc2 (color/degradado)  ?barbg  ?barh (alto)  ?barr (esquinas)
// ELEMENTOS SUELTOS: ?el=<base64url de [[selector, {h,c,b,z,x,y,o,r,f,w}], …]>     CSS PROPIO: ?css=<base64url>
// El editor del panel llama a LT.restyle(query) para verlo al instante, sin recargar.
// =====================================================================
(() => {
  const P = LT.P, root = document.documentElement;
  const FILE = (location.pathname.split('/').pop() || '').replace(/\.html$/, '');
  // Partes de cada overlay. box = tarjeta(s), row = filas, list = contenedor de filas (separación), rm = filas con margen propio;
  // bar: t = carril, f = relleno, x = barras sin texto dentro (al quitarlas desaparecen), team = colores de equipo (el modo simple los respeta);
  // grad = textos con degradado y su color liso; keep = lo que el modo simple no toca; fix[parte] = arreglos al ocultarla; plain = arreglos del modo simple.
  const M = {
    avisos: { box: '.card', title: '.t', name: '.nm', text: '.x', gift: '.ic', fix: { gift: '.card{grid-template-columns:1fr!important;padding-left:20px!important}' } },
    carrera: { title: 'h1', sub: '#pie, .libre', av: '.cara img:not(.lti), .cara .lt-initial', name: '.et span', val: '.et b', deco: '.estela, .meta', keep: '.co, .cara, .gana, .gana *' },
    clanes: { title: 'h1', row: '.r', list: '#list', num: '.n', name: '.nm b', sub: '.nm small, .pie, .empty', val: '.v', bar: { f: '.bf', x: '.bf', team: 1 } },
    creditos: { title: '.t1', sub: '.t2, h2', name: '.p b', val: '.p small, .res b', av: '.p img:not(.lti), .p .lt-initial', text: '.fin' },
    espera: { title: '#t', sub: '#s', val: '#r', name: '#red', deco: '.puntos', keep: '.puntos i' },
    jefe: { box: '.box', title: '#nm', badge: '#nv', val: '#vn, .p b', name: '.p span', av: '.p img:not(.lti), .p .lt-initial', row: '.p', list: '.top', bar: { t: '.vida', f: '.vida .f', x: '.vida', team: 1 }, keep: '.esc, .esc *, .fin, .fin *' },
    juego: { title: '#ttl', badge: '.prem', text: '.q, .pista, .rango', name: '.op, .gana', sub: '.pie', val: '.let span, .int b', row: '.op', bar: { t: '.reloj', f: '.reloj i', x: '.reloj' }, keep: '.op.si, .op.no, .globo, .globo *, .muneco, .muneco *, .linea, .linea i' },
    mapa: { title: 'h1', val: '#pc', sub: '.pie span', text: '.fin b, .fin span', bar: { t: '.bar', f: '.bar i', x: '.bar' }, keep: 'canvas, .fin' },
    mascota: { box: '.ficha', title: '#nm', badge: '#nv', sub: '#et, #ult', val: '.mas', bar: { t: '.bar', f: '.bar i', x: '.bar' }, deco: '.cor, .zzz', keep: '.esc, #bicho, #bicho *' },
    muro: { title: 'h1', av: '.f', name: '.p b', val: '.p .lt-coin', sub: '.empty' },
    retos: { title: 'h1', row: '.r', list: '#list', ico: '.r .ic', name: '.r .t', val: '.r .v', sub: '.empty', bar: { t: '.r .bar', f: '.r .bar i', x: '.r .bar' }, fix: { ico: '.r{grid-template-columns:1fr auto!important}' } },
    tienda: { title: 'h1', row: '.r', list: '#list', num: '.n', ico: '.r > img', name: '.r b', val: '.lt-coin', sub: '.pie', fix: { ico: '.r{grid-template-columns:26px 1fr auto!important}' } },
    alerts: { box: '#alert .card, #wheelTitle, #wheelWin', title: '#aTitle', text: '#aText', val: '#combo', gift: '#alert .hero', deco: '.rays, .orb, .lt-shine', fx: '#fx', bar: { f: '#aBar', x: '#aBar' }, keep: '#wheel, #wheel *, #pointer, #hub, .flashbang, .scare, .scare *, .rim, .bulb', fix: { gift: '#alert .card{padding-top:26px!important}' } },
    battle: { title: '.head span:first-child', val: '.time, .seg, .win', name: '.names span', gift: '.names img', bar: { t: '.track', f: '.seg', team: 1 } },
    bigift: { box: '.tk > .bar', gift: '.tk > .gift', deco: '.burst, .rays, .spark', av: '.bar img:not(.lti), .bar i', name: '.bar b', sub: '.bar small', val: '.x' },
    board: { row: '.r, .hero', rm: 1, av: '.hero img:not(.lti), .hero .lt-initial, .snd img:not(.lti), .snd .lt-initial', gift: '.r > .g', name: '.r .t b, .hero b, .snd b', sub: '.r .t small, .hero small, .empty', val: '.r .c, .hero .x', num: '.r .n', fix: { gift: '.r{grid-template-columns:1fr auto auto!important}' }, plain: '.r.on > :not(.snd){visibility:hidden!important}' },
    bonus: { box: '.barw', title: '.lbl', val: '.tm, .x', bar: { t: '.barw', f: '.bar', x: '.bar' }, grad: { '.x': '#93c5fd' } },
    buddies: { av: '.face', name: '.tag', text: '.say', deco: '.crown' },
    captcha: { off: 1 }, dock: { off: 1 }, fx: { off: 1 },
    card: { av: '.pic', gift: '.gift', title: '.lab', name: '.name', sub: '.sub', val: '.big', grad: { '.big': '#fff' } },
    chat: { box: '.msg.lt-glass, html.panel #list, html.panel #entran, html.tiktok #caja', row: '#list .msg, #entran .msg', list: '#list, #entran, #combos', av: '.msg > img:not(.lti), .msg > i, .combo > img:not(.lti, .g), .combo > i', gift: '.msg img.g, .combo img.g', name: '.msg b > .n, .combo b > .n', text: '.msg span.t, .combo span.t', val: '.combo .x', ico: '.msg > svg', badge: '.bd' },
    days: { box: '.s-cal .t', title: '.txt', num: '.txt .n', sub: '.sub', bar: { t: '.bar', f: '.bar i', x: '.bar' }, grad: { '.n': '#fff', '.s-cal .n': '#1e1033' } },
    dashboard: { row: '.st, .it', list: '.ls', title: '.col h3', av: '.it img:not(.g):not(.lti), .it .lt-initial', gift: '.it img.g', ico: '.st span, .it > span:not(.n):not(.v)', name: '.it b', val: '.it .v, .st b', sub: '.st small, .it .tx div, .empty', num: '.n', keep: 'select' },
    destacado: { av: '.av', name: '.nm b', text: '.t', badge: '#pf' },
    drop: { box: '.banner', text: '.banner', name: '.name', keep: '.coin' },
    energia: { title: '.nm', val: '.pc', bar: { t: '.bar', f: '.bar i', x: '.bar' }, deco: '.marcas' },
    feed: { box: '.e', row: '.e', list: '#list', av: '.e .av', gift: '.e .gift', ico: '.e .ico', name: '.e b', text: '.e .tx span:not(.lt-coin)', val: '.e .cnt, .e .lt-coin', deco: '.e::before' },
    followers: { title: '.ttl', av: '.u img:not(.lti), .u i', name: '.u span', sub: '.empty' },
    frame: { name: '.tag', keep: '.f, .corner' },
    frenzy: { title: '.ttl', val: '.ends b, .rate b, .done', sub: '.ends, .rate small, .nums, .tap', ico: '.heart', av: '.tap img:not(.lti), .tap i', bar: { t: '.barw', f: '.bar', x: '.barw' }, deco: '.pop' },
    goal: { box: '.goal.s1, .goal.s3', title: '#label', val: '#nums, #pct, #ringPct, .left', bar: { t: '.bar', f: '.fill', svg: '.ring' }, grad: { '.left': '#fff' }, plain: '.fill::after{display:none!important}' },
    goals: { row: '.g', list: '.box', ico: '.g .ic', name: '.g b', sub: '.g small', val: '.g .p', bar: { f: '.g .fill', x: '.g .fill' }, fix: { ico: '.g{grid-template-columns:1fr auto!important}' } },
    horario: { title: '.ttl', row: '.r', list: '#list', name: '.r b, .dia', val: '.r span, .que', sub: '.pie', grad: { '.dia': '#fff' } },
    info: { box: '.box', list: '#stack', av: '.av', text: '.t', val: '.pts', badge: '.lv', grad: { '.pts': '#fbbf24' } },
    interactions: { ico: '.ic', title: '.when', name: '.what', deco: '.dots' },
    jar: { title: '.lab' },
    match: { title: '.title', val: '.time, .c, .win', row: '.row', rm: 1, num: '.n', av: '.row img:not(.lti), .row i', name: '.nick' },
    mchud: { row: '.it', list: '.box', ico: '.ic', val: '.it b', sub: '.it small', deco: '.sep' },
    menu: { title: '.head', sub: '.sub, .when, .empty', row: '.it', list: '.list', gift: '.gift, .ic', ico: '.act', num: '.qty', name: '.name, .what', val: '.coin, .coins', deco: '.eq', plain: '.view{-webkit-mask:none!important;mask:none!important}' },
    notify: { av: '.card > img:not(.lti), .card > .lt-initial', title: '.ev', name: '.nm', sub: '.msg', ico: '.ic' },
    pk: { title: '.mid small', name: '.side small', val: '.side b, .mid b, .win', av: '.side img:not(.lti), .side i, .tops', bar: { t: '.bar', f: '.bar .a, .bar .b', x: '.bar', team: 1 }, deco: '.knob' },
    poll: { title: '.q', badge: '.tag', row: '.op', rm: 1, num: '.op .n', name: '.op .t', val: '.op .p, .tm', sub: '.votes, .ft, .op small', bar: { f: '.op .fill', x: '.op .fill' } },
    qr: { title: '.ttl', sub: '.pie', keep: '.q, .q *', grad: { '.ttl': '#fff' } },
    rankup: { box: '.card', av: '.card > .av', title: '.up', name: '.nm', sub: '.co', deco: '.rays, .badge' },
    reloj: { title: '.ttl', val: '.h', sub: '.f', grad: { '.h': '#fff' } },
    serverip: { title: '.ttl', row: '.r', list: '#list', ico: '.ic', badge: '.ed', val: '.ip, .pt b', sub: '.pl, .pt small, .pie' },
    smartbar: { row: '.p', list: '.box', ico: '.p > .ic', av: '.p > img:not(.lti), .p > .lt-initial', sub: '.p small', val: '.p b', bar: { t: '.mini', f: '.mini i', x: '.mini' }, keep: '.p.live .ic' },
    social: { box: '.pill', ico: '.ic', name: '.tx' },
    songs: { gift: '.now img:not(.lti), .now > i', title: '.tt', name: '.ar', sub: '.by, .q div', deco: '.eq', keep: '.eq b' },
    spinner: { title: '.hd b', sub: '.by', av: '.by img:not(.lti), .by i', row: '.it', ico: '.it .ic', name: '.it span', val: '.res', badge: '.res .r', deco: '.needle', keep: '.needle' },
    spotlight: { title: '.lbl', name: '.nm, .r b', val: '.co, .r .lt-coin', sub: '.r small, .empty', num: '.r .n', av: '.av img:not(.lti), .av i, .r img:not(.lti), .r i', row: '.r', deco: '.crown' },
    streak: { title: '#ttl', num: '.lv', name: '.last', sub: '.cnt, .tm', av: '.faces', bar: { t: '.seg', f: '.seg.on', x: '.segs' } },
    timer: { title: '.lab', val: '.clock', row: '.add', list: '.adds', av: '.add img:not(.lti), .add i', name: '.add span', sub: '.add b', badge: '.st', bar: { svg: '.ring' }, grad: { '.clock': '#fff', '.low .clock': '#f87171', '.done .clock': '#fbbf24' } },
    timervalues: { title: '.title', ico: '.ic', row: '.item', list: '.list, .grid', name: '.lbl', sub: '.unit, .empty', val: '.val, .clock', badge: '.mult', deco: '.dots, .eq', grad: { '.val': '#4ade80', '.val.menos': '#f87171' } },
    top: { title: 'h1', row: '.r, .br, .gmid, .gsm, .gbig, .c8', rm: 1, num: '.r .n, .br .n, .cr .n, .gmid .n, .gbig .num, .gsm > span', av: '.av img:not(.lti), .av i, .r > img:not(.lti), .r > i, .br > img:not(.lti), .br > i, .gbig > img:not(.lti), .gbig > i, .gmid > img:not(.lti), .gmid > i, .gsm > img:not(.lti), .gsm > i, .c8 > img:not(.lti), .c8 > i, .one > img:not(.lti), .one > i',
      name: '.nm, .name, .gbig b, .gmid b, .gsm b, .c8 b, .one b', val: '.lt-coin', sub: '.empty', deco: '.crown, .crown1, .step', bar: { f: '.bf', x: '.bf' }, plain: '.podium{margin-top:34px!important}.step{height:auto!important;margin-top:2px!important;text-align:center}', fix: { av: '.pl .av{min-height:34px}.crown{top:0!important;position:relative!important}', deco: '.podium{margin-top:6px!important}' } },
    topgift: { title: 'h1', gift: '.gw', av: '.who img:not(.lti), .who i', name: '.who b', val: '.val', deco: '.gw::before' },
    viewers: { badge: '.live', val: '.num', sub: '.lbl, .peak' },
    wins: { box: '.frac, .bar', val: '.bar b, .n, .d', sub: 'small, .lbl', ico: '.tr', deco: '.mid, hr', bar: { f: '.bar .l, .bar .w', team: 1 } },
  };
  const R = M[FILE] || {};
  const TEXT = ['title', 'name', 'text', 'val', 'sub', 'num', 'badge'];
  // Lo que el panel necesita saber de este overlay (qué partes tiene).
  LT.parts = R.off ? { off: 1 } : Object.fromEntries([...TEXT, 'av', 'ico', 'gift', 'deco', 'fx', 'row', 'list'].filter(k => R[k]).map(k => [k, R[k]]));
  if (R.bar) LT.parts.bar = [R.bar.t, R.bar.f, R.bar.svg].filter(Boolean).join(', ');
  const BOX = ['.lt-glass', R.box].filter(Boolean).join(', ');

  const hex = v => { const h = String(v || '').replace(/[^0-9a-f]/gi, ''); return h.length === 3 || h.length === 6 || h.length === 8 ? '#' + h : ''; };
  const num = (k, d, lo, hi) => { const x = Number(P.get(k)); return P.get(k) == null || P.get(k) === '' || isNaN(x) ? d : Math.max(lo, Math.min(hi, x)); };
  const lim = (v, lo, hi) => Math.max(lo, Math.min(hi, Number(v) || 0));
  const FONTS = { outfit: "'Outfit'", impact: "Impact, 'Arial Black'", arial: 'Arial, Helvetica', comic: "'Comic Sans MS', 'Comic Neue'", georgia: "Georgia, 'Times New Roman'", mono: "Consolas, 'Courier New', monospace",
    trebuchet: "'Trebuchet MS'", verdana: 'Verdana', segoe: "'Segoe UI'", rounded: "'Segoe UI Rounded', 'Arial Rounded MT Bold', 'Outfit'", black: "'Arial Black', Impact", narrow: "'Arial Narrow', 'Bahnschrift SemiCondensed', Arial",
    bahn: "Bahnschrift, 'Segoe UI'", calibri: 'Calibri, Arial', times: "'Times New Roman', Georgia", script: "'Segoe Script', 'Brush Script MT', cursive", ink: "'Ink Free', 'Segoe Print', cursive", print: "'Segoe Print', cursive", gothic: "'Century Gothic', 'Segoe UI'", courier: "'Courier New', monospace", palatino: "'Palatino Linotype', Georgia" };
  // Prefija cada selector para que gane a las reglas propias del overlay.
  const at = (sel, pre = 'html body ', post = '') => String(sel).split(/,(?![^(]*\))/).map(s => { s = s.trim(); const m = /^html([^\s]*)\s+(.*)$/.exec(s); return m ? `html${m[1]} body ${m[2]}${post}` : pre + s + post; }).join(',');
  const all = sel => at(sel) + ',' + at(sel, 'html body ', ' *:not(.lti)');
  const dec = v => { try { return decodeURIComponent(escape(atob(String(v).replace(/-/g, '+').replace(/_/g, '/')))); } catch { return ''; } };
  // El tamaño se aplica con zoom: sirve igual en textos sueltos y en los que ya escala ?fs= (que lee --lt-z).
  try { CSS.registerProperty({ name: '--lt-z', syntax: '<number>', inherits: false, initialValue: '1' }); } catch { }
  const zoom = z => `--lt-z:${z};zoom:${z}`;
  const solid = c => `color:${c}!important;-webkit-text-fill-color:${c}!important;background:none!important`;

  function build() {
    const css = [], g = k => P.get(k), hide = new Set(String(g('hide') || '').split(',').filter(Boolean));
    const plain = g('plain') === '1' && !R.off, ts = g('tshadow'), tc = hex(g('tcolor'));
    const GLASS = BOX, pseudo = s => at(BOX, 'html body ', s);
    if (g('frame') === '0') css.push(`.lt-ring::before{display:none!important}${GLASS}{box-shadow:none!important;border:0!important}.lt-glass::after{display:none!important}`);
    const card = g('card');
    if (card === 'none') css.push(`${GLASS}{background:none!important;box-shadow:none!important;backdrop-filter:none!important;border-color:transparent!important}.lt-glass::after{display:none!important}body *{text-shadow:0 2px 4px rgba(0,0,0,.9),0 0 10px rgba(0,0,0,.6)}body .lt-grad,body .lt-gold{text-shadow:none!important;filter:drop-shadow(0 2px 3px rgba(0,0,0,.85))}`);
    // ---------- modo simple ----------
    const shadow = c => ts === '0' ? 'none' : ts === '2' ? `0 2px 0 ${c || '#000'},0 0 3px ${c || '#000'},0 3px 10px ${c || 'rgba(0,0,0,.9)'}` : ts === '3' ? `0 0 8px ${c || '#a855f7'},0 0 18px ${c || '#a855f7'}` : `0 1px 3px ${c || 'rgba(0,0,0,.85)'},0 0 8px ${c || 'rgba(0,0,0,.45)'}`;
    const sc = hex(g('tshc'));
    const GRAD = { '.lt-grad': '#fff', '.lt-gold': '#fbbf24', ...(R.grad || {}) };
    const flat = () => { for (const [s, c] of Object.entries(GRAD)) css.push(`${at(s)}{${solid(c)};animation-name:none;filter:none!important}`); };
    if (plain) {
      const keep = [R.keep, R.bar && R.bar.team ? [R.bar.t, R.bar.f].filter(Boolean).join(', ') : '', '#lt-snow', '.lt-pf'].filter(Boolean).join(', ');
      const w = `:not(:where(${keep}))`;
      css.push(`body *${w},body *${w}::before,body *${w}::after{background:none!important;box-shadow:none!important;border-color:transparent!important;filter:none!important;backdrop-filter:none!important}`);
      css.push(`body *${w}::after,body *${w}::before{border-color:transparent!important}.lt-ring::before,.lt-glass::after,.lt-shine{display:none!important}`);
      if (g('keepc') === '1') flat(); else css.push(`body,body *${w}{color:${tc || '#fff'}!important;-webkit-text-fill-color:${tc || '#fff'}!important}`);
      css.push(`body *${w}{text-shadow:${shadow(sc)}!important;-webkit-text-stroke-width:0!important}`);
      css.push(`${at('.lt-initial')}{background:rgba(255,255,255,.2)!important}`);
      if (R.av) css.push(`${at(R.av, 'html body ', ':is(i,.pic,.face,div.av:not(:has(img,i)))')}{background:rgba(255,255,255,.2)!important}`);
      if (R.bar) { const b = R.bar;
        if (b.t && !b.team) css.push(`${at(b.t)}{background:rgba(255,255,255,.22)!important}`);
        if (b.f && !b.team) css.push(`${at(b.f)}{background:rgba(255,255,255,.55)!important}`);
        if (b.svg) css.push(`${at(b.svg)} .fg{stroke:#fff!important}`); }
      if (R.plain) css.push(R.plain);
    } else {
      if (tc) css.push(`body, body *{color:${tc}!important}.lt-grad,.lt-gold{background:none!important;-webkit-text-fill-color:${tc}!important}`);
      if (g('flat') === '1' && !tc) flat();
      if (ts === '0') css.push('body *{text-shadow:none!important}');
      else if (ts === '2' || ts === '3' || sc) css.push(`body *{text-shadow:${shadow(sc)}!important}body .lt-grad,body .lt-gold{text-shadow:none!important;filter:drop-shadow(0 ${ts === '3' ? 0 : 2}px ${ts === '3' ? 6 : 0}px ${sc || (ts === '3' ? '#a855f7' : '#000')}) drop-shadow(0 0 4px ${sc || (ts === '3' ? '#a855f7' : '#000')})}`);
    }
    // ---------- tarjeta ----------
    if (hex(card) && card !== 'none') { const op = num('cardop', 92, 0, 100); css.push(`${pseudo('')}{background:color-mix(in srgb, ${hex(card)} ${op}%, transparent)!important;backdrop-filter:${op < 90 && !plain ? 'blur(8px)' : 'none'}!important}`); }
    else if (g('cardop') != null && card !== 'none' && !plain) { const op = num('cardop', 100, 0, 100) / 100; css.push(`:root{--lt-op:${op}}.lt-glass:not(.lt-liso){background:linear-gradient(155deg, rgba(58,22,120,${(.78 * op).toFixed(2)}), rgba(20,8,44,${(.86 * op).toFixed(2)}) 55%, rgba(12,5,28,${(.9 * op).toFixed(2)}))!important}`); }
    if (g('radius') != null) css.push(`${GLASS}{border-radius:${num('radius', 24, 0, 60)}px!important}`);
    if (num('bw', 0, 0, 12) > 0) css.push(`${pseudo('')}{border:${num('bw', 2, 0, 12)}px solid ${hex(g('bcolor')) || 'var(--lt-accent, #a855f7)'}!important}`);
    if (num('pad', -1, 0, 80) >= 0) css.push(`${at(BOX)}{padding:${num('pad', 0, 0, 80)}px!important}`);
    if (num('boxw', 0, 0, 1900) > 0) css.push(`${at(BOX)}{width:${num('boxw', 0, 60, 1900)}px!important;max-width:none!important;min-width:0!important}`);
    if (num('rot', 0, -45, 45)) css.push(`body .lt-scale{rotate:${num('rot', 0, -45, 45)}deg}`);
    if (num('op', 100, 5, 100) < 100) css.push(`body{opacity:${num('op', 100, 5, 100) / 100}}`);
    // ---------- texto en general ----------
    if (FONTS[g('font')]) css.push(`html,body,body *{font-family:${FONTS[g('font')]},'Segoe UI',system-ui,sans-serif!important}`);
    if (num('fw', 0, 0, 900)) css.push(`body *{font-weight:${num('fw', 400, 100, 900)}!important}`);
    if (g('ls') != null) css.push(`body *{letter-spacing:${num('ls', 0, -5, 30)}px!important}`);
    if (g('up') === '1') css.push('body *{text-transform:uppercase!important}');
    if (g('it') === '1') css.push('body *{font-style:italic!important}');
    const ow = num('ow', 0, 0, 14);
    if (ow > 0) { if (!plain && !tc) flat(); css.push(`body *{-webkit-text-stroke:${ow}px ${hex(g('oc')) || '#000'}!important;paint-order:stroke fill!important}`); }
    if (num('fs', 100, 30, 300) !== 100) css.push(`body{--lt-fs:${num('fs', 100, 30, 300) / 100}}`);
    // ---------- cada parte ----------
    for (const x of String(g('st') || '').split(',')) {
      const [part, k, v] = x.split('.'); const sel = TEXT.includes(part) && R[part]; if (!sel || !v) continue;
      if (k === 'c' && hex(v)) css.push(`${all(sel)}{${solid(hex(v))}}`);
      if (k === 'z') css.push(`${at(sel)}{${zoom(lim(v, 20, 400) / 100)}}`);
      if (k === 'f' && FONTS[v]) css.push(`${all(sel)}{font-family:${FONTS[v]},'Segoe UI',sans-serif!important}`);
      if (k === 'w') css.push(`${all(sel)}{font-weight:${lim(v, 100, 900)}!important}`);
    }
    // ---------- filas ----------
    if (R.row) {
      const rb = g('rowbg');
      if (rb === 'none') css.push(`${at(R.row)}{background:none!important;box-shadow:none!important;border-color:transparent!important;backdrop-filter:none!important}${at(R.row, 'html body ', '::before')}{display:none!important}${at(R.row, 'html body ', '::after')}{background:none!important}`);
      else if (hex(rb)) css.push(`${at(R.row)}{background:color-mix(in srgb, ${hex(rb)} ${num('rowop', 80, 0, 100)}%, transparent)!important}`);
      if (g('rowr') != null) css.push(`${at(R.row)}{border-radius:${num('rowr', 14, 0, 60)}px!important}`);
      if (num('rowbw', 0, 0, 10) > 0) css.push(`${at(R.row)}{border:${num('rowbw', 0, 0, 10)}px solid ${hex(g('rowbc')) || '#fff'}!important}`);
      if (g('rowpad') != null) css.push(`${at(R.row)}{padding:${num('rowpad', 8, 0, 40)}px!important}`);
      if (g('rowgap') != null) { if (R.rm) css.push(`${at(R.row)}{margin-top:${num('rowgap', 6, 0, 60)}px!important;margin-bottom:0!important}`); if (R.list) css.push(`${at(R.list)}{gap:${num('rowgap', 6, 0, 60)}px!important}`); }
    }
    // ---------- fotos, iconos y barras ----------
    if (R.av) {
      if (g('avring') === '0') css.push(`${all(R.av)}{box-shadow:none!important;border-width:0!important}`);
      if (num('avsz', 100, 20, 400) !== 100) css.push(`${at(R.av)}{zoom:${num('avsz', 100, 20, 400) / 100}}`);
      if (g('avr') != null) css.push(`${at(R.av)},${at(R.av, 'html body ', ' > img')}{border-radius:${num('avr', 50, 0, 50)}%!important}`);
    }
    if (num('icsz', 100, 20, 400) !== 100) for (const k of ['ico', 'gift']) if (R[k]) css.push(`${at(R[k])}{zoom:${num('icsz', 100, 20, 400) / 100}}`);
    if (R.bar) {
      const b = R.bar, c1 = hex(g('barc')), c2 = hex(g('barc2')), bg = hex(g('barbg'));
      if (c1 && b.f && !b.team) css.push(`${at(b.f)}{background:${c2 ? `linear-gradient(90deg, ${c1}, ${c2})` : c1}!important;box-shadow:none!important;border-color:${c1}!important}`);
      if (c1 && c2 && b.f && b.team) css.push(b.f.split(',').map((s, i) => `${at(s.trim() === '.seg' ? '.seg:first-child' : s)}{background:${i ? c2 : c1}!important}`).join('') + (b.f === '.seg' ? `${at('.seg:last-child')}{background:${c2}!important}` : ''));
      if (c1 && b.svg) css.push(`${at(b.svg)} .fg{stroke:${c1}!important}`);
      if (bg && b.t) css.push(`${at(b.t)}{background:${bg}!important}`);
      if (bg && b.svg) css.push(`${at(b.svg)} .bg{stroke:${bg}!important}`);
      if (num('barh', 0, 0, 120) > 0 && b.t) css.push(`${at(b.t)}{height:${num('barh', 0, 2, 120)}px!important}`);
      if (g('barr') != null) css.push(`${at([b.t, b.f].filter(Boolean).join(', '))}{border-radius:${num('barr', 0, 0, 60)}px!important}`);
    }
    // ---------- partes quitadas ----------
    if (hide.has('badge')) css.push(`${at('.lt-pf')}{display:none!important}`);
    for (const k of hide) {
      if (k === 'bar' && R.bar) { const b = R.bar;
        if (b.x) css.push(`${at(b.x)}{display:none!important}`);
        if (b.svg) css.push(`${at(b.svg)} svg,${at(b.svg)}:is(svg){display:none!important}`);
        const s = [b.t, b.f].filter(Boolean).join(', '); if (s) css.push(`${at(s)}{background:none!important;box-shadow:none!important;border-color:transparent!important}${at(s, 'html body ', '::after')}{display:none!important}`);
      } else if (R[k] && k !== 'row' && k !== 'list') css.push(`${at(R[k])}{display:none!important}`);
    }
    if (R.fix && hide.size) for (const k of hide) if (R.fix[k]) css.push(R.fix[k].replace(/(^|\})([^{}]+)\{/g, (_, a, s) => a + at(s) + '{'));
    if (g('loop') === '0') css.push('*,*::before,*::after{animation-iteration-count:1!important}');
    // ---------- elementos sueltos (los que se tocan en la vista previa) ----------
    let els = []; try { els = JSON.parse(dec(g('el')) || '[]'); } catch { }
    for (const [sel, e] of Array.isArray(els) ? els : []) {
      if (!sel || !e || /[{}<]/.test(sel)) continue;
      const s = at(sel, 'html body:not(#_) '), deep = s + ',' + at(sel, 'html body:not(#_) ', ' *:not(.lti)'), r = [];
      if (e.h) { css.push(`${s}{display:none!important}`); continue; }
      if (hex(e.c)) css.push(`${deep}{${solid(hex(e.c))}}`);
      if (e.f && FONTS[e.f]) css.push(`${deep}{font-family:${FONTS[e.f]},'Segoe UI',sans-serif!important}`);
      if (e.w) css.push(`${deep}{font-weight:${lim(e.w, 100, 900)}!important}`);
      if (e.z && Number(e.z) !== 100) r.push(zoom(lim(e.z, 10, 600) / 100));
      if (e.x || e.y) r.push(`translate:${lim(e.x, -3000, 3000)}px ${lim(e.y, -3000, 3000)}px`);
      if (e.r) r.push(`rotate:${lim(e.r, -180, 180)}deg`);
      if (e.o != null && Number(e.o) < 100) r.push(`opacity:${lim(e.o, 0, 100) / 100}!important`);
      if (e.b === 'none') r.push('background:none!important;box-shadow:none!important;border-color:transparent!important'); else if (hex(e.b)) r.push(`background:${hex(e.b)}!important`);
      if (r.length) css.push(`${s}{${r.join(';')}}`);
    }
    if (g('css')) css.push(dec(g('css')));
    return css.join('\n');
  }
  const paint = () => { let s = document.getElementById('lt-design'); const t = build(); if (!s) { if (!t) return; s = document.createElement('style'); s.id = 'lt-design'; } s.textContent = t; (document.body || document.head || root).appendChild(s); };
  paint(); if (!document.body) document.addEventListener('DOMContentLoaded', paint);

  // ---------- emojis dentro de los textos (?hide=emo) ----------
  // Se quitan antes de convertirlos en imágenes. Los mensajes de los espectadores no se tocan, ni los iconos sueltos (esos son «iconos»).
  if (String(P.get('hide') || '').split(',').includes('emo') && !R.off) {
    const RE = /\p{Extended_Pictographic}(?:️|‍\p{Extended_Pictographic}️?|\p{Emoji_Modifier})*\s?/gu;
    const own = FILE === 'chat' || FILE === 'feed' || FILE === 'dashboard' ? '.msg span.t, .e.chat .tx span, #chat .tx' : null;
    const MED = { '🥇': '1', '🥈': '2', '🥉': '3' };
    const fix = t => { const s = t.nodeValue; if (s && MED[s.trim()]) { t.nodeValue = MED[s.trim()]; return; } if (!s || !/[\p{L}\p{N}]/u.test(s)) return; const p = t.parentElement; if (!p || p.closest('script,style') || (own && p.closest(own))) return; const n = s.replace(RE, ''); if (n !== s) t.nodeValue = n; };
    const walk = r => { if (r.nodeType === 3) return fix(r); if (r.nodeType !== 1) return; const w = document.createTreeWalker(r, NodeFilter.SHOW_TEXT), l = []; while (w.nextNode()) l.push(w.currentNode); l.forEach(fix); };
    const go = () => { walk(document.body); new MutationObserver(ms => { for (const m of ms) { if (m.type === 'characterData') fix(m.target); else m.addedNodes.forEach(walk); } }).observe(document.body, { childList: true, subtree: true, characterData: true }); };
    if (document.body) go(); else document.addEventListener('DOMContentLoaded', go);
  }

  // ---------- tamaño de la letra (?fs=) ----------
  LT.scaleText = node => {
    if (!node || node.nodeType !== 1 || num('fs', 100, 30, 300) === 100) return;
    for (const e of [node, ...node.querySelectorAll('*')]) {
      if (e.dataset.ltfs || (e.closest('[data-ltfs]') && e.closest('[data-ltfs]') !== e)) continue;
      if (/^(SCRIPT|STYLE|CANVAS|SVG|IMG)$/i.test(e.tagName) || ![...e.childNodes].some(c => c.nodeType === 3 && c.textContent.trim())) continue;
      e.dataset.ltfs = '1'; e.style.zoom = 'calc(var(--lt-fs, 1) * var(--lt-z, 1))';
    }
  };
  /** Cambia el diseño al instante (lo usa el editor del panel con la vista previa). */
  LT.restyle = q => { LT.q = new URLSearchParams(q); LT.applyLook(); paint(); LT.scaleText(document.body); LT.fit(true); };
})();

// =====================================================================
// ANIMACIONES:
//   ?in=auto|none|fade|pop|slide|up|down|zoom|bounce|flip|blur   aparición
//   ?idle=none|float|pulse|glow|breathe|wobble|swing             en espera (mientras está en pantalla)
//   ?aspeed=50-200      velocidad (%)          ?loop=0  detiene las animaciones continuas
//   ?update=bump|entry|none  qué hace un elemento cuando cambia su dato (por defecto: un «bump» suave)
// Los elementos que NO cambian al llegar datos nuevos ya no repiten su animación de entrada.
// =====================================================================
(() => {
  const P = LT.P;
  const num = (k, d, lo, hi) => { const x = Number(P.get(k)); return P.get(k) == null || isNaN(x) ? d : Math.max(lo, Math.min(hi, x)); };
  const scaleText = n => LT.scaleText(n);
  // ---------- animaciones ----------
  const SPEED = num('aspeed', 100, 50, 200) / 100;
  const IN = P.get('in') || 'auto';
  const KF = {
    fade: [{ opacity: 0 }, { opacity: 1 }],
    pop: [{ opacity: 0, scale: '.6' }, { opacity: 1, scale: '1.06', offset: .65 }, { scale: '1' }],
    slide: [{ opacity: 0, translate: '-40px 0' }, { opacity: 1, translate: '0 0' }],
    up: [{ opacity: 0, translate: '0 40px' }, { opacity: 1, translate: '0 0' }],
    down: [{ opacity: 0, translate: '0 -40px' }, { opacity: 1, translate: '0 0' }],
    zoom: [{ opacity: 0, scale: '1.6', filter: 'blur(6px)' }, { opacity: 1, scale: '1', filter: 'blur(0)' }],
    bounce: [{ opacity: 0, translate: '0 -60px' }, { opacity: 1, translate: '0 0', offset: .55 }, { translate: '0 -14px', offset: .75 }, { translate: '0 0' }],
    flip: [{ opacity: 0, transform: 'perspective(600px) rotateX(80deg)' }, { opacity: 1, transform: 'perspective(600px) rotateX(0)' }],
    blur: [{ opacity: 0, filter: 'blur(14px)' }, { opacity: 1, filter: 'blur(0)' }],
  };
  const EASE = 'cubic-bezier(.2,1.1,.3,1)';
  const finite = a => a.effect && a.effect.getComputedTiming().iterations !== Infinity && !(a instanceof CSSTransition);
  /** Termina al instante las animaciones de entrada (deja las continuas: aros, coronas…). */
  const settle = n => { try { n.getAnimations({ subtree: true }).forEach(a => { if (finite(a) && !a.ltOwn) a.finish(); }); } catch { } };
  let seq = 0;
  /** Aparición elegida (?in=) en vez de la propia del overlay. */
  const enter = (n, i = 0) => {
    if (IN === 'auto' || n.nodeType !== 1) return;
    try {
      const own = n.getAnimations().filter(finite);
      if (!own.length && !n.matches('.lt-scale, .lt-glass')) return; // solo lo que ya entraba animado
      own.forEach(a => a.cancel());
      if (IN === 'none' || !KF[IN]) return;
      const a = n.animate(KF[IN], { duration: 620 / SPEED, delay: Math.min(i, 12) * 70 / SPEED, easing: EASE, fill: 'backwards' }); a.ltOwn = true;
    } catch { }
  };
  const UPD = P.get('update') || 'bump';
  const bump = n => {
    if (UPD === 'entry') return;
    settle(n);
    if (UPD === 'none') return;
    try { const a = n.animate([{ scale: '1', filter: 'brightness(1)' }, { scale: '1.06', filter: 'brightness(1.35)', offset: .35 }, { scale: '1', filter: 'brightness(1)' }], { duration: 520 / SPEED, easing: 'ease-out' }); a.ltOwn = true; } catch { }
  };
  const sig = n => n.nodeType === 1 ? n.className + '|' + n.textContent + '|' + ((n.querySelector && n.querySelector('img')) || {}).src : '#' + n.textContent;
  // Al reconstruir una lista: lo que no cambió se queda quieto, lo que cambió hace «bump», lo nuevo entra.
  const RC = Element.prototype.replaceChildren;
  Element.prototype.replaceChildren = function (...nodes) {
    nodes = nodes.filter(x => x != null && x !== false);
    const old = [...this.children], had = old.length > 0 && this.isConnected;
    const pool = new Map(); for (const c of old) { const s = sig(c); pool.set(s, (pool.get(s) || 0) + 1); }
    RC.apply(this, nodes);
    if (!this.isConnected) return;
    let k = 0;
    nodes.forEach((n, i) => {
      if (n.nodeType !== 1) return;
      n.dataset.ltSeen = '1'; scaleText(n);
      if (!had) { enter(n, k++); return; }
      const s = sig(n), c = pool.get(s);
      if (c) { pool.set(s, c - 1); settle(n); }
      else if (i < old.length) bump(n);
      else enter(n, k++);
    });
  };
  // Lo que se añade sin reconstruir (mensajes del chat, alertas, feed…): aparición elegida y tamaño de letra.
  // Solo tarjetas, mensajes y filas; no partículas ni chispas (esas siguen con su animación propia).
  const big = n => { const r = n.getBoundingClientRect(); return r.width >= 80 && r.height >= 24; };
  const start = () => {
    const b = document.body; if (!b) return;
    scaleText(b);
    new MutationObserver(ms => { for (const m of ms) m.addedNodes.forEach(n => { if (n.nodeType === 1 && !n.dataset.ltSeen) { n.dataset.ltSeen = '1'; scaleText(n); if (IN !== 'auto' && big(n)) enter(n); } }); })
      .observe(b, { childList: true, subtree: true });
    b.querySelectorAll('.lt-scale').forEach(e => enter(e));
    // Animación en espera, sobre todo el widget (se suma a las del overlay sin romperlas).
    const IDLE = { float: [{ translate: '0 0' }, { translate: '0 -8px' }, { translate: '0 0' }], pulse: [{ scale: '1' }, { scale: '1.03' }, { scale: '1' }],
      breathe: [{ opacity: 1 }, { opacity: .82 }, { opacity: 1 }], wobble: [{ rotate: '0deg' }, { rotate: '-1.2deg' }, { rotate: '1.2deg' }, { rotate: '0deg' }],
      swing: [{ rotate: '-2deg' }, { rotate: '2deg' }, { rotate: '-2deg' }],
      glow: [{ filter: 'drop-shadow(0 0 0 rgba(168,85,247,0))' }, { filter: 'drop-shadow(0 0 18px var(--lt-accent, rgba(168,85,247,.9)))' }, { filter: 'drop-shadow(0 0 0 rgba(168,85,247,0))' }] };
    const idle = IDLE[P.get('idle')];
    if (idle) setTimeout(() => b.querySelectorAll('.lt-scale').forEach(e => { const a = e.animate(idle, { duration: (P.get('idle') === 'glow' ? 2600 : 3600) / SPEED, iterations: Infinity, easing: 'ease-in-out' }); a.ltOwn = true; }), 700 / SPEED);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start();
  LT.settle = settle; LT.enter = enter;
})();

// Estado en vivo: estadísticas, rankings, extras (victorias, encuesta, sprint…), últimos y mejores.
LT.state = { stats: {}, top: [], topLikes: [], topPoints: [], goals: [], extras: {}, lastx: {}, best: {}, timer: null, followers: 0 };
LT.live = function (cb) {
  LT.on(m => {
    const s = LT.state;
    if (m.kind === 'stats') { s.stats = m.stats || {}; s.top = m.top || []; s.topLikes = m.topLikes || []; s.topPoints = m.topPoints || []; if (m.goals) s.goals = m.goals; }
    else if (m.kind === 'extras') s.extras = m.extras || {};
    else if (m.kind === 'lastx') { s.lastx = m.lastx || {}; s.best = m.best || {}; }
    else if (m.kind === 'goals') { s.goals = m.goals || []; s.followers = m.followers || 0; }
    else if (m.kind === 'timer') s.timer = { remaining: m.remaining, running: m.running };
    cb(s, m);
  });
};
// Avatar del usuario (foto o inicial con color).
/** Insignia de plataforma (Kick, Twitch; TikTok solo con ?pf=all o si el overlay mezcla varias: LT.varias). ?pf=0 la oculta. */
LT.pf = function (u) {
  const p = (u && u.platform) || 'tiktok', mode = LT.param('pf', '1');
  if (mode === '0' || (p === 'tiktok' && mode !== 'all' && !LT.varias)) return document.createTextNode('');
  const s = document.createElement('span'); s.className = 'lt-pf lt-pf-' + p; s.textContent = { kick: 'K', twitch: '◆', tiktok: '♪' }[p] || '?'; s.title = { kick: 'Kick', twitch: 'Twitch', tiktok: 'TikTok' }[p] || p;
  return s;
};
/** ?only=kick|twitch|tiktok: el overlay solo muestra eventos de esa plataforma. */
LT.platformOk = function (e) { const o = LT.param('only', ''); return !o || ((e && e.platform) || 'tiktok') === o; };
/** Marca la fila de un mensaje para poder quitarla si se modera. */
LT.marca = function (fila, e) { if (e.type === 'chat' || e.type === 'resp') { fila.dataset.mid = e.mid || ''; fila.dataset.de = String(e.user?.id || '').toLowerCase(); } return fila; };
LT.face = function (u, cls) {
  u = u || {};
  if (u.avatar) { const i = LT.img(u.avatar, cls); i.referrerPolicy = 'no-referrer'; i.onerror = () => i.replaceWith(LT.face({ nick: u.nick }, cls)); return i; }
  const i = LT.el('i', (cls || '') + ' lt-initial', (u.nick || '?').trim().slice(0, 1).toUpperCase());
  let h = 0; for (const ch of String(u.nick || '')) h = (h * 31 + ch.charCodeAt(0)) % 360;
  i.style.background = `linear-gradient(135deg,hsl(${h} 80% 55%),hsl(${(h + 50) % 360} 85% 45%))`;
  return i;
};
LT.clock = function (sec) { sec = Math.max(0, Math.floor(sec)); const h = Math.floor(sec / 3600), m = Math.floor(sec / 60) % 60, s = sec % 60; return (h ? h + ':' + String(m).padStart(2, '0') : m) + ':' + String(s).padStart(2, '0'); };
LT.short = function (n) { n = Number(n) || 0; return n >= 1e6 ? (n / 1e6).toFixed(1).replace('.0', '') + 'M' : n >= 1e4 ? (n / 1e3).toFixed(1).replace('.0', '') + 'K' : LT.fmt(n); };
// Anima un número de un valor a otro.
LT.count = function (node, to, ms = 700) {
  const from = Number(node.dataset.v || 0); node.dataset.v = to;
  if (from === to) { node.textContent = LT.fmt(to); return; }
  const t0 = performance.now();
  const step = t => { const k = Math.min(1, (t - t0) / ms), e = 1 - (1 - k) ** 3; node.textContent = LT.fmt(Math.round(from + (to - from) * e)); if (k < 1) requestAnimationFrame(step); };
  requestAnimationFrame(step);
};
// Datos de ejemplo para la vista previa del panel.
LT.demoGift = { name: 'Rosa', coins: 1, count: 1, image: 'https://p16-webcast.tiktokcdn.com/img/maliva/webcast-va/eba3a9bb85c33e017f3648eaf88d7189~tplv-obj.webp' };
