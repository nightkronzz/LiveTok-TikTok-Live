// LiveTok · Editor de overlays: menú a la izquierda y el overlay en vivo a la derecha.
// El diseño se guarda en LiveTok (S.overlays, PUT /api/overlays) y llega al momento a las fuentes abiertas en OBS: la URL no cambia.
// En la vista previa va por la URL; common.js (LT.apply) lo aplica al instante.

// ===================================================================== datos
const OV_DESIGN_DEFAULT = { frame: '1', card: 'auto', cardColor: '#140828', cardop: 92, radius: '', bw: 0, bcolor: '#a855f7', font: '', fs: 100, tcolor: '', tshadow: '1', in: 'auto', idle: 'none', aspeed: 100, update: 'bump', loop: '1',
  plain: '0', keepc: '0', flat: '0', hide: [], st: {}, fw: 0, ls: '', up: '0', it: '0', ow: 0, oc: '#000000', tshc: '', pad: '', boxw: 0, rot: 0, op: 100,
  rowbg: 'auto', rowColor: '#000000', rowop: 60, rowr: '', rowbw: 0, rowbc: '#ffffff', rowgap: '', rowpad: '', avsz: 100, avr: '', avring: '1', icsz: 100, barc: '', barc2: '', barbg: '', barh: 0, barr: '' };
const ovClone = x => JSON.parse(JSON.stringify(x));
const ovB64 = s => btoa(unescape(encodeURIComponent(s))).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
// Nombre con el que se guarda cada overlay. La etiqueta de los marcos va en la URL y no forma parte de él (igual que en overlays.rs).
const ovId = path => path.replace(/&text=.*$/, '');
const ovSaved = path => S.overlays?.d?.[ovId(path)];
const ovGlobalDesign = () => S.overlays?.all?.m || {};
// Los cambios se mandan agrupados (unas 8 veces por segundo mientras se arrastra un control) y siempre en orden.
const ovQueue = { all: null, d: {}, timer: 0, busy: false };
function ovSend(id, entry) {
  S.overlays ||= { all: null, d: {} }; S.overlays.d ||= {};
  if (id === '*') S.overlays.all = ovQueue.all = entry; else S.overlays.d[id] = ovQueue.d[id] = entry;
  ovQueue.timer ||= setTimeout(ovFlush, 120);
}
async function ovFlush() {
  clearTimeout(ovQueue.timer); ovQueue.timer = 0;
  if (ovQueue.busy || (!ovQueue.all && !Object.keys(ovQueue.d).length)) return;
  const body = { d: ovQueue.d }; if (ovQueue.all) body.all = ovQueue.all;
  ovQueue.all = null; ovQueue.d = {}; ovQueue.busy = true;
  try { await api('PUT', '/api/overlays', body); }
  catch (e) { ovQueue.all ||= body.all || null; ovQueue.d = { ...body.d, ...ovQueue.d }; ovQueue.busy = false; ovQueue.timer = setTimeout(ovFlush, 3000); if (Date.now() - (ovQueue.warned || 0) > 15000) { ovQueue.warned = Date.now(); toast('El diseño no se pudo guardar: ' + e.message + '. Se vuelve a intentar solo.', 'err'); } return; }
  ovQueue.busy = false;
  if (ovQueue.all || Object.keys(ovQueue.d).length) ovQueue.timer ||= setTimeout(ovFlush, 60);
}
// Otro panel abierto (en otro PC o ventana) cambió un diseño.
LTX.onMsg.push(m => {
  if (m.kind !== 'diseno' || !S.overlays) return;
  if (m.all && !ovQueue.all) S.overlays.all = m.all;
  for (const [k, v] of Object.entries(m.d || {})) if (!ovQueue.d[k]) (S.overlays.d ||= {})[k] = v;
});
// Hasta la 2.0 los diseños vivían en este navegador: se pasan una vez a LiveTok, sin pisar los que ya tenga.
LTX.onState.push(async () => {
  if (localStorage.getItem('lt_disenos') === '1') return;
  const read = k => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } };
  const all = read('ov:design-global'), body = { d: {} };
  if (all && !S.overlays?.all) S.overlays = { ...S.overlays, all: body.all = { m: all, q: designParams({ ...ovClone(OV_DESIGN_DEFAULT), ...all }).join('&'), own: [], mig: true } };
  for (const k of Object.keys(localStorage)) {
    const path = k.slice(3); if (!k.startsWith('ov:') || !/^[a-z]+\.html/.test(path) || ovSaved(path)) continue;
    const saved = read(k); if (!saved || typeof saved !== 'object') continue;
    try { body.d[ovId(path)] = { ...ovModel(path, saved).entry(), mig: true }; } catch { }
  }
  try { if (body.all || Object.keys(body.d).length) { await api('PUT', '/api/overlays', body); S.overlays = { ...S.overlays, d: { ...body.d, ...S.overlays?.d } }; } localStorage.setItem('lt_disenos', '1'); } catch (e) { console.error(e); }
});
const OV_FONTS = [['', 'Outfit (la de LiveTok)'], ['rounded', 'Redondeada'], ['impact', 'Impact (gruesa)'], ['black', 'Arial Black'], ['arial', 'Arial'], ['narrow', 'Arial Narrow (estrecha)'], ['bahn', 'Bahnschrift'], ['calibri', 'Calibri'], ['verdana', 'Verdana'], ['trebuchet', 'Trebuchet'], ['segoe', 'Segoe UI'],
  ['gothic', 'Century Gothic'], ['georgia', 'Georgia (clásica)'], ['times', 'Times New Roman'], ['palatino', 'Palatino'], ['comic', 'Comic'], ['print', 'Manuscrita'], ['script', 'Cursiva'], ['ink', 'Tinta'], ['mono', 'Monoespaciada'], ['courier', 'Courier (máquina de escribir)']];
const OV_WEIGHTS = [['0', 'La del overlay'], ['300', 'Fina'], ['400', 'Normal'], ['600', 'Seminegrita'], ['700', 'Negrita'], ['900', 'Muy gruesa']];
const OV_PART = { title: 'Título', name: 'Nombres', text: 'Mensajes', val: 'Números y cantidades', sub: 'Textos pequeños', num: 'Puesto o número', badge: 'Insignias', av: 'Fotos', ico: 'Iconos', gift: 'Imágenes de regalos', emo: 'Emojis de adorno', bar: 'Barras de progreso', deco: 'Adornos (coronas, rayos, brillos)', fx: 'Confeti y partículas' };
const OV_TEXT_PARTS = ['title', 'name', 'text', 'val', 'sub', 'num', 'badge'];
// Estilos de un clic. Parten del diseño original, conservando los textos y lo que se movió a mano.
const OV_PRESETS = [
  ['orig', 'Original', 'Como viene', {}],
  ['simple', 'Simple', 'Sin marcos, fondos ni colores', { plain: '1', hide: ['deco'] }],
  ['texto', 'Solo texto', 'Nada más que las letras', { plain: '1', hide: ['deco', 'fx', 'av', 'ico', 'gift', 'emo', 'bar', 'badge'] }],
  ['borde', 'Texto con borde', 'Letra gruesa con contorno', { plain: '1', hide: ['deco', 'fx', 'av', 'ico', 'gift', 'emo', 'bar', 'badge'], fw: 900, ow: 5, oc: '#000000', tshadow: '0' }],
  ['fotos', 'Texto y fotos', 'Letras y fotos sin aro', { plain: '1', hide: ['deco', 'fx', 'ico', 'emo', 'bar', 'badge'], avring: '0' }],
  ['color', 'Texto a color', 'Sin fondos, con sus colores', { plain: '1', keepc: '1', hide: ['deco'] }],
  ['liso', 'Fondo liso', 'Un cuadro oscuro y texto', { plain: '1', hide: ['deco'], card: 'color', cardColor: '#000000', cardop: 55, radius: 14 }],
  ['neon', 'Letra neón', 'Solo texto que brilla', { plain: '1', hide: ['deco', 'emo'], tshadow: '3', tshc: '#a855f7' }]];

function designParams(d) {
  if (!d) return [];
  const q = [], c = v => encodeURIComponent(String(v).replace('#', '')), has = v => v !== '' && v != null;
  if (d.plain === '1') { q.push('plain=1'); if (d.keepc === '1') q.push('keepc=1'); } else if (d.flat === '1') q.push('flat=1');
  if (d.hide?.length) q.push('hide=' + d.hide.join(','));
  const st = Object.entries(d.st || {}).flatMap(([p, o]) => Object.entries(o || {}).filter(([k, v]) => has(v) && !(k === 'z' && Number(v) === 100) && !(k === 'w' && v === '0')).map(([k, v]) => `${p}.${k}.${String(v).replace('#', '')}`));
  if (st.length) q.push('st=' + st.join(','));
  if (d.frame === '0') q.push('frame=0');
  if (d.card === 'none') q.push('card=none');
  else if (d.card === 'color') q.push('card=' + c(d.cardColor), 'cardop=' + d.cardop);
  else if (d.card === 'auto' && Number(d.cardop) !== 92 && Number(d.cardop) < 100) q.push('cardop=' + d.cardop);
  if (has(d.radius)) q.push('radius=' + d.radius);
  if (Number(d.bw) > 0) q.push('bw=' + d.bw, 'bcolor=' + c(d.bcolor));
  if (has(d.pad)) q.push('pad=' + d.pad);
  if (Number(d.boxw) > 0) q.push('boxw=' + d.boxw);
  if (Number(d.rot)) q.push('rot=' + d.rot);
  if (Number(d.op) < 100) q.push('op=' + d.op);
  if (d.font) q.push('font=' + d.font);
  if (Number(d.fs) !== 100) q.push('fs=' + d.fs);
  if (Number(d.fw) > 0) q.push('fw=' + d.fw);
  if (has(d.ls)) q.push('ls=' + d.ls);
  if (d.up === '1') q.push('up=1');
  if (d.it === '1') q.push('it=1');
  if (Number(d.ow) > 0) q.push('ow=' + d.ow, 'oc=' + c(d.oc));
  if (d.tcolor) q.push('tcolor=' + c(d.tcolor));
  if (d.tshadow !== '1') q.push('tshadow=' + d.tshadow);
  if (d.tshc && d.tshadow !== '0') q.push('tshc=' + c(d.tshc));
  if (d.rowbg === 'none') q.push('rowbg=none'); else if (d.rowbg === 'color') q.push('rowbg=' + c(d.rowColor), 'rowop=' + d.rowop);
  if (Number(d.rowbw) > 0) q.push('rowbw=' + d.rowbw, 'rowbc=' + c(d.rowbc));
  for (const k of ['rowr', 'rowgap', 'rowpad', 'avr', 'barr']) if (has(d[k])) q.push(k + '=' + d[k]);
  for (const k of ['avsz', 'icsz']) if (has(d[k]) && Number(d[k]) !== 100) q.push(k + '=' + d[k]);
  if (d.avring === '0') q.push('avring=0');
  for (const k of ['barc', 'barc2', 'barbg']) if (d[k]) q.push(k + '=' + c(d[k]));
  if (Number(d.barh) > 0) q.push('barh=' + d.barh);
  if (d.in !== 'auto') q.push('in=' + d.in);
  if (d.idle !== 'none') q.push('idle=' + d.idle);
  if (Number(d.aspeed) !== 100) q.push('aspeed=' + d.aspeed);
  if (d.update !== 'bump') q.push('update=' + d.update);
  if (d.loop === '0') q.push('loop=0');
  const els = (d.el || []).filter(x => x && x[0] && Object.keys(x[1] || {}).length).map(x => [x[0], x[1]]);
  if (els.length) q.push('el=' + ovB64(JSON.stringify(els)));
  if ((d.css || '').trim()) q.push('css=' + ovB64(d.css));
  const tx = (d.tx || []).filter(x => x && x[0] && x[1] != null && x[0] !== x[1]);
  if (tx.length) q.push('tx=' + ovB64(JSON.stringify(tx.map(x => x.slice(0, 3)))));
  return q;
}
// Todo lo que se sabe de un overlay: sus ajustes guardados, su tamaño y su URL.
function ovModel(path, saved = ovSaved(path)?.m) {
  const file = path.split('?')[0], own = (OV_OPTS[file] || []).filter(([k]) => !path.includes(k + '=')), tt = OV_TITLE[file];
  const m = { path, file, own, tt, o: null };
  m.fresh = (saved = {}) => {
    const o = { fmt: 'auto', scale: 100, bg: 'none', color: '#222222', skin: 'glass', align: '', accent: '', theme: '', w: OV_SIZE[file]?.[0] || 800, h: OV_SIZE[file]?.[1] || 600, ...ovClone(saved) };
    o.opt = o.opt || {}; o.ttl = o.ttl || { text: '', hide: false };
    o.d = { ...ovClone(OV_DESIGN_DEFAULT), ...ovGlobalDesign(), ...(o.d || {}) };
    delete o.d.tcolorMode; o.d.tx = o.d.tx || []; o.d.el = o.d.el || []; o.d.hide = o.d.hide || []; o.d.st = o.d.st || {};
    for (const [k, , list, def] of own) if (o.opt[k] == null) o.opt[k] = def ?? list[0][0];
    return o;
  };
  m.o = m.fresh(saved || {});
  m.size = () => m.o.fmt === 'custom' ? [Number(m.o.w) || 800, Number(m.o.h) || 600] : FMT_SIZE[m.o.fmt] || OV_SIZE[file + '#' + m.o.opt.style] || OV_SIZE[file] || [800, 600];
  m.params = () => {
    const o = m.o, q = [];
    if (Number(o.scale) !== 100) q.push('scale=' + (Number(o.scale) / 100).toFixed(2));
    if (o.bg === 'custom') q.push('bg=' + encodeURIComponent(o.color.replace('#', ''))); else if (o.bg !== 'none') q.push('bg=' + o.bg);
    if (o.skin !== 'glass') q.push('skin=' + o.skin);
    if (o.align) q.push('align=' + o.align);
    if (o.accent) q.push('accent=' + o.accent.replace('#', ''));
    if (o.theme) q.push('theme=' + o.theme);
    for (const [k] of own) if (o.opt[k] != null && o.opt[k] !== '') q.push(k + '=' + encodeURIComponent(o.opt[k]));
    if (tt && o.ttl) { if (o.ttl.hide) q.push(tt[0] + '=', ...(file === 'top.html' ? ['notitle=1'] : [])); else if (o.ttl.text) q.push(tt[0] + '=' + encodeURIComponent(o.ttl.text)); }
    q.push(...designParams(o.d));
    return q.join('&');
  };
  m.join = (p, q) => q ? p + (p.includes('?') ? '&' : '?') + q : p;
  // La URL solo dice qué overlay es: el diseño lo pone LiveTok. La pantalla de la ruleta sí va en ella (puede haber una por pantalla).
  m.url = () => withKey(m.join(overlayBase() + '/overlay/' + path, Number(m.o.opt.screen) > 1 ? 'screen=' + m.o.opt.screen : ''));
  /** Con el diseño de ahora dentro: no cambia aunque se edite después. */
  m.fixedUrl = () => withKey(m.join(overlayBase() + '/overlay/' + path, [m.params(), 'fijo=1'].filter(Boolean).join('&')));
  m.src = (q = m.params()) => m.join(m.join('/overlay/' + path, 'preview=1'), q);
  m.snap = () => { const o = ovClone(m.o); o.d.el = o.d.el.filter(x => Object.keys(x[1]).length); for (const k of Object.keys(o.d.st)) if (!Object.keys(o.d.st[k]).length) delete o.d.st[k]; return JSON.stringify(o); };
  m.entry = () => ({ m: JSON.parse(m.snap()), q: m.params(), own: [...own.map(([k]) => k), ...(tt ? [tt[0]] : [])] });
  let last = m.snap();
  /** Guarda en LiveTok si cambió algo desde la última vez. */
  m.save = () => { const s = m.snap(); if (s === last) return; last = s; ovSend(ovId(path), m.entry()); };
  return m;
}
/** Pone un diseño en todos los overlays. Los textos cambiados y lo movido a mano en cada uno se conservan. */
function ovApplyAll(design) {
  const g = { ...ovClone(design) }; for (const k of ['tx', 'el', 'css', 'tcolorMode']) delete g[k];
  ovSend('*', { m: g, q: designParams({ ...ovClone(OV_DESIGN_DEFAULT), ...g }).join('&'), own: [] });
  for (const [id, e] of Object.entries(S.overlays.d)) {
    const v = ovClone(e.m), keep = {}; for (const x of ['tx', 'el', 'css']) if (v.d?.[x]?.length) keep[x] = v.d[x]; v.d = keep;
    ovSend(id, ovModel(id, v).entry());
  }
}

// ===================================================================== tarjeta de la lista
function ovAllBar() {
  return el('div', { class: 'ov-all' }, el('span', {}, 'Poner todos los overlays en:'),
    ['orig', 'simple', 'texto', 'borde', 'liso'].map(id => { const p = OV_PRESETS.find(x => x[0] === id); return el('button', { class: 'btn tiny soft', title: p[2], onclick: safe(async () => {
      if (!await confirmBox(`¿Poner todos en «${p[1]}»?`, 'Cambia el diseño de todos los overlays, también de los que ya tienes puestos en OBS o LIVE Studio. Los textos que hayas cambiado se conservan.', 'Cambiar todos')) return;
      ovApplyAll({ ...ovClone(OV_DESIGN_DEFAULT), ...ovClone(p[3]) }); renderOverlays(); toast(`Todos los overlays en «${p[1]}»`, 'ok'); }) }, p[1]); }));
}
function overlayCard(name, desc, path, base, idx, deco) {
  const m = ovModel(path), file = m.file;
  const frame = el('iframe', { loading: 'lazy', tabindex: '-1' });
  const open = () => openOverlayEditor(name, path, () => card.replaceWith(overlayCard(name, desc, path, base, 0, deco)));
  const prev = el('div', { class: 'prev', title: 'Abrir el editor', onclick: open }, frame, el('span', { class: 'ov-edit' }, 'Editar'));
  const [w, h] = m.size();
  const fitPrev = () => {
    const box = prev.clientWidth || 300, s = Math.min(box / w, 360 / h);
    prev.style.height = Math.round(h * s) + 'px';
    Object.assign(frame.style, { width: w + 'px', height: h + 'px', left: Math.round((box - w * s) / 2) + 'px', transform: `scale(${s})` });
  };
  const url = m.url();
  const card = el('div', { class: 'ov', 'data-ruta': path, style: `animation-delay:${(idx % 12) * 40}ms` }, prev,
    el('div', { class: 'body' }, el('div', { class: 'row', style: 'justify-content:space-between;margin:0' }, el('h3', {}, name), el('span', { class: 'tag' }, `OBS: ${w} × ${h}`)), el('p', {}, desc),
      el('input', { class: 'ov-url', readonly: true, value: url, 'aria-label': 'URL del overlay' }),
      el('div', { class: 'row ov-btns' }, botonesUrl(url, { studio: file !== 'dock.html' }),
        el('button', { class: 'btn tiny ghost', onclick: () => window.open(url, '_blank') }, 'Abrir'),
        el('button', { class: 'btn tiny ghost', title: 'Reinicia solo este overlay, sin tocar los demás', onclick: safe(ev => ovReload(ev.currentTarget, ovId(path))) }, 'Recargar'),
        OV_TEST[file] === null ? null : el('button', { class: 'btn tiny soft', title: 'Manda un evento de prueba', onclick: safe(async () => { await (OV_TEST[file] || OV_TEST_DEFAULT)(); toast('Prueba enviada', 'ok'); }) }, 'Probar'),
        el('button', { class: 'btn tiny primary', onclick: open }, 'Editar'))));
  new ResizeObserver(fitPrev).observe(prev);
  frame.src = m.src(); fitPrev(); deco?.(card);
  return card;
}

// ===================================================================== editor
// Espectadores de ejemplo: en el live salen los nombres reales, así que no se pueden reescribir.
const OV_DEMO = new Set(['Valentina', 'Mateo_gg', 'Sofi✨', 'Sofi', 'CarlosMC', 'Lu', 'Dani', 'Wolfich', 'Omodox', 'Gonta', 'Stasie', 'Sahavovo', 'Scale', 'jendeRENO', 'nightowl_77']);
let ovEd = null, ovEdUi = { open: new Set(['own', 'see']), stage: 'game', touch: true };
function openOverlayEditor(name, path, onClose) {
  ovEd?.close();
  const m = ovModel(path);
  let partsKey = '', frame = null, ready = false, lastQ = '', sel = null, parts = {}, timer = 0, histT = 0, dead = false;
  const snap = m.snap;
  const hist = [snap()]; let hi = 0;
  const D = () => m.o.d;

  // ---------- vista previa ----------
  const stage = el('div', { class: 'oe-stage bg-' + ovEdUi.stage }), wrap = el('div', { class: 'oe-wrap' });
  stage.append(wrap);
  const urlIn = el('input', { readonly: true, 'aria-label': 'URL del overlay' }), sizeTag = el('span', { class: 'tag' });
  const fit = () => {
    const [w, h] = m.size(), W = stage.clientWidth - 24, H = stage.clientHeight - 24; if (W <= 0 || H <= 0) return;
    const s = Math.min(W / w, H / h, 2);
    Object.assign(wrap.style, { width: Math.round(w * s) + 'px', height: Math.round(h * s) + 'px' });
    wrap.querySelectorAll('iframe').forEach(f => Object.assign(f.style, { width: w + 'px', height: h + 'px', transform: `scale(${s})` }));
    sizeTag.textContent = `OBS: ${w} × ${h}`;
  };
  const query = () => m.join(m.path, m.params()).split('?').slice(1).join('?');
  const load = () => {
    clearTimeout(timer); timer = 0;
    const f = el('iframe', { class: 'loading', title: 'Vista previa del overlay' }), old = frame; frame = f; ready = false; lastQ = query();
    f.src = m.src();
    f.addEventListener('load', () => {
      if (dead || frame !== f) return f.remove();
      ready = true; pause(false);
      try { wire(f); parts = f.contentWindow.LT?.parts || {}; } catch { parts = {}; }
      if (query() !== lastQ) refresh();
      f.classList.remove('loading'); setTimeout(() => wrap.querySelectorAll('iframe').forEach(x => x !== frame && x.remove()), 220);
      if (sel) sel.node = live() || sel.node;
      const k = JSON.stringify(parts); if (k !== partsKey) { partsKey = k; menu(); }
      mark();
    });
    wrap.append(f); if (!old) f.classList.remove('loading'); fit();
  };
  const refresh = (wait = 220) => {
    m.save(); urlIn.value = m.url(); fit();
    const q = query(); if (q === lastQ && ready) return;
    if (ready && frame.contentWindow?.LT?.apply?.(q)) { lastQ = q; return mark(); }
    clearTimeout(timer); timer = setTimeout(load, wait);
  };
  // ---------- historial ----------
  const push = () => { clearTimeout(histT); histT = setTimeout(() => { const s = snap(); if (s === hist[hi]) return; hist.splice(hi + 1); hist.push(s); if (hist.length > 80) hist.shift(); hi = hist.length - 1; tools(); }, 350); };
  const flush = () => { const s = snap(); if (s !== hist[hi]) { clearTimeout(histT); hist.splice(hi + 1); hist.push(s); hi = hist.length - 1; } };
  const travel = n => { flush(); if (hi + n < 0 || hi + n >= hist.length) return; hi += n; m.o = JSON.parse(hist[hi]); refresh(60); menu(); tools(); };
  /** Tras cada cambio: guarda, actualiza la vista y, si hace falta, redibuja el menú. */
  const changed = (redraw = false) => { refresh(); push(); if (redraw) menu(); };
  const undoB = el('button', { class: 'btn tiny ghost', title: 'Deshacer (Ctrl + Z)', onclick: () => travel(-1) }, '↶ Deshacer'), redoB = el('button', { class: 'btn tiny ghost', title: 'Rehacer (Ctrl + Y)', onclick: () => travel(1) }, '↷ Rehacer');
  const tools = () => { undoB.disabled = hi <= 0; redoB.disabled = hi >= hist.length - 1; };

  // ---------- controles ----------
  const row = (label, ...c) => el('div', { class: 'oe-row', 'data-t': label.toLowerCase() }, el('span', { class: 'oe-l' }, label), el('div', { class: 'oe-c' }, ...c));
  const choose = (list, val, set, extra = {}) => el('select', { ...extra, onchange: e => set(e.target.value) }, list.map(([v, t]) => el('option', { value: v, selected: String(val ?? '') === String(v) }, t)));
  const pick = (label, k, list, obj = D()) => row(label, choose(list, obj[k], v => { obj[k] = v; changed(true); }, { 'aria-label': label }));
  const flip = (label, on, set, hint) => el('label', { class: 'oe-row oe-flip', 'data-t': label.toLowerCase(), title: hint || null }, el('span', { class: 'oe-l' }, label), el('span', { class: 'switch' }, el('input', { type: 'checkbox', checked: on, onchange: e => { set(e.target.checked); changed(true); } }), el('i')));
  // Deslizador con número: se puede arrastrar o escribir el valor exacto; ⟲ vuelve al original.
  const slide = (label, k, { min, max, step = 1, unit = '', def, start, obj = D() }) => {
    const isDef = () => obj[k] === def || obj[k] == null || String(obj[k]) === String(def);
    const shown = () => isDef() && (def === '' || start != null) ? start ?? min : Number(obj[k]);
    const r = el('input', { type: 'range', min, max, step, value: shown(), 'aria-label': label }), n = el('input', { type: 'number', min, max, step, class: 'oe-n', value: isDef() && start != null ? '' : shown(), placeholder: 'auto', 'aria-label': label + ' (número)' });
    const back = el('button', { type: 'button', class: 'oe-x', title: 'Volver al original', onclick: () => { if (def == null) delete obj[k]; else obj[k] = def; paint(); changed(); } }, '⟲');
    const paint = () => { r.value = shown(); n.value = isDef() && start != null ? '' : shown(); back.classList.toggle('off', isDef()); };
    r.oninput = () => { obj[k] = Number(r.value); n.value = r.value; back.classList.remove('off'); changed(); };
    n.onchange = () => { if (n.value === '') { if (def == null) delete obj[k]; else obj[k] = def; } else obj[k] = Math.max(min, Math.min(max, Number(n.value))); paint(); changed(); };
    back.classList.toggle('off', isDef());
    return row(label, r, el('span', { class: 'oe-u', 'data-u': unit }, n), back);
  };
  const color = (label, k, { none = true, obj = D(), start = '#ffffff', redraw = false } = {}) => {
    const c = el('input', { type: 'color', value: /^#[0-9a-f]{6}$/i.test(obj[k] || '') ? obj[k] : start, class: obj[k] ? '' : 'unset', 'aria-label': label }), t = el('input', { class: 'oe-hex', value: obj[k] || '', placeholder: 'original', maxlength: 7, 'aria-label': label + ' (código)' });
    const x = el('button', { type: 'button', class: 'oe-x' + (obj[k] && none ? '' : ' off'), title: 'Volver al original', onclick: () => { if (obj === D()) obj[k] = ''; else delete obj[k]; c.classList.add('unset'); t.value = ''; x.classList.add('off'); changed(redraw); } }, '⟲');
    const set = v => { obj[k] = v; c.value = v; t.value = v; c.classList.remove('unset'); if (none) x.classList.remove('off'); changed(); };
    c.oninput = () => set(c.value); if (redraw) c.onchange = () => menu();
    t.onchange = () => { let v = t.value.trim().replace(/^#?/, '#'); if (/^#[0-9a-f]{3}$/i.test(v)) v = '#' + [...v.slice(1)].map(q => q + q).join(''); if (/^#[0-9a-f]{6}$/i.test(v)) set(v.toLowerCase()); else t.value = obj[k] || ''; };
    return row(label, c, t, x);
  };
  const group = (id, title, ...kids) => {
    kids = kids.flat(Infinity).filter(Boolean); if (!kids.length) return null;
    const g = el('details', { class: 'oe-g', open: ovEdUi.open.has(id), 'data-g': id }, el('summary', {}, title), el('div', { class: 'oe-gb' }, ...kids));
    g.addEventListener('toggle', () => { if (!search.value) g.open ? ovEdUi.open.add(id) : ovEdUi.open.delete(id); });
    return g;
  };
  const hidden = k => D().hide.includes(k), setHidden = (k, on) => { D().hide = D().hide.filter(x => x !== k); if (on) D().hide.push(k); };

  // ---------- elemento tocado ----------
  const elData = (s, make) => { let x = D().el.find(e => e[0] === s); if (!x && make) { x = [s, {}, sel?.label || s]; D().el.push(x); } return x; };
  const tidy = () => { D().el = D().el.filter(x => Object.keys(x[1]).length); };
  const DYN = /^(show|hide|go|on|hit|flash|bump|out|in|up|new|low|done|gain|paused|idle|empty|ph|wait|won|warn|run|left|stop|taken|lt-.*|s\d|t\d|p\d|k\d)$/;
  const token = e => { if (e.id && !/^lt-/.test(e.id)) return '#' + CSS.escape(e.id); const c = [...e.classList]; const x = c.find(k => !DYN.test(k)) || c.find(k => !/^(lt-ring|lt-scale|lt-sweep)$/.test(k)); return x ? '.' + CSS.escape(x) : ''; };
  const pathOf = (e, one) => {
    const body = e.ownerDocument.body, out = [];
    if (one) { for (let p = e; p && p !== body; p = p.parentElement) { if (p !== e && p.id) { out.unshift('#' + CSS.escape(p.id)); break; } out.unshift(`${p.tagName.toLowerCase()}:nth-child(${[...p.parentElement.children].indexOf(p) + 1})`); } return out.join(' > '); }
    let t = token(e), need = !t; if (!t) t = /^(IMG|I)$/.test(e.tagName) ? ':is(img:not(.lti),i)' : e.tagName.toLowerCase();
    let s = t; if (t[0] === '#') return s;
    for (let p = e.parentElement, n = 0; p && p !== body && n < 2; p = p.parentElement) { const k = token(p); if (!k) { if (need) { s = p.tagName.toLowerCase() + ' > ' + s; } continue; } s = k + (need && p === e.parentElement ? ' > ' : ' ') + s; need = false; n++; if (k[0] === '#') break; }
    return s;
  };
  const labelOf = e => {
    const own = [...e.childNodes].filter(n => n.nodeType === 3).map(n => n.nodeValue.trim()).join(' ').trim();
    for (const [k, s] of Object.entries(parts)) { if (k === 'list' || k === 'off') continue; try { if (e.matches(s)) return (OV_PART[k] || (k === 'row' ? 'Fila' : k)) + (own ? ` · «${own.slice(0, 22)}»` : ''); } catch { } }
    if (own) return `Texto «${own.slice(0, 26)}»`;
    return e.tagName === 'IMG' ? 'Imagen' : e.matches('.lt-glass, .lt-scale') ? 'Tarjeta' : 'Bloque';
  };
  const choice = (doc, x, y) => {
    const l = doc.elementsFromPoint(x, y).filter(e => doc.body.contains(e) && e !== doc.body && !/^(CANVAS|SCRIPT|STYLE)$/.test(e.tagName));
    const good = e => e.tagName === 'IMG' || [...e.childNodes].some(n => n.nodeType === 3 && n.nodeValue.trim()) || ['av', 'ico', 'gift', 'bar', 'badge'].some(k => { try { return parts[k] && e.matches(parts[k]); } catch { return false; } });
    return l.find(good) || l[0] || null;
  };
  // Al tocar algo se pausa la vista previa, para que las alertas no desaparezcan mientras se editan.
  let paused = false;
  const pauseB = el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => pause(!paused) });
  const pause = on => { paused = on; try { frame.contentWindow.LT.pause(on); } catch { } pauseB.textContent = on ? '▶ Seguir' : '⏸ Pausar'; pauseB.title = on ? 'La vista previa está quieta' : 'Deja quieta la vista previa'; };
  const select = (e, one = false) => { if (!!e !== !!sel) pause(!!e); sel = e ? { s: pathOf(e, one), one, label: labelOf(e), node: e, text: [...e.childNodes].filter(n => n.nodeType === 3 && n.nodeValue.trim()).length === 1 ? [...e.childNodes].find(n => n.nodeType === 3 && n.nodeValue.trim()).nodeValue.trim() : '' } : null; mark(); menu(); if (e) side.scrollTop = 0; };
  const mark = () => {
    const doc = frame?.contentDocument; if (!doc?.documentElement) return;
    let s = doc.getElementById('lt-ed'); if (!s) { s = doc.createElement('style'); s.id = 'lt-ed'; doc.documentElement.append(s); }
    s.textContent = !ovEdUi.touch || parts.off ? '' : '*{pointer-events:auto!important;user-select:none!important}canvas,.lti,.lt-shine,#lt-snow{pointer-events:none!important}body{cursor:default}[data-lt-hov]{outline:2px dashed rgba(34,211,238,.95)!important;outline-offset:-1px!important;cursor:move!important}'
      + (sel ? `html body ${sel.s}{outline:2px solid #f0abfc!important;outline-offset:-1px!important}` : '');
  };
  const wire = f => {
    const doc = f.contentDocument; let hov = null, down = null;
    const active = () => ovEdUi.touch && !parts.off;
    const setHov = e => { if (hov === e) return; hov?.removeAttribute('data-lt-hov'); hov = e; e?.setAttribute('data-lt-hov', ''); };
    doc.addEventListener('pointermove', ev => {
      if (!active()) return;
      if (!down) return setHov(choice(doc, ev.clientX, ev.clientY));
      const dx = ev.clientX - down.x, dy = ev.clientY - down.y;
      if (!down.go) { if (Math.hypot(dx, dy) < 5) return; down.go = true; if (!down.e) return; if (!sel || !doc.contains(sel.node) || (sel.node !== down.e && !down.e.matches(sel.s))) select(down.e); const x = elData(sel.s)?.[1] || {}; down.ox = x.x || 0; down.oy = x.y || 0; down.k = down.e.currentCSSZoom || f.contentWindow.LT?.scale || 1; }
      if (!sel) return;
      const p = elData(sel.s, true)[1]; p.x = Math.round(down.ox + dx / down.k); p.y = Math.round(down.oy + dy / down.k); if (!p.x) delete p.x; if (!p.y) delete p.y;
      refresh();
    });
    doc.addEventListener('pointerdown', ev => { if (!active() || ev.button) return; ev.preventDefault(); down = { x: ev.clientX, y: ev.clientY, e: choice(doc, ev.clientX, ev.clientY) }; try { doc.documentElement.setPointerCapture(ev.pointerId); } catch { } });
    doc.addEventListener('pointerup', () => { if (!down) return; const w = down; down = null; if (w.go) { tidy(); push(); menu(); } else select(w.e); });
    doc.documentElement.addEventListener('pointerleave', () => { if (!down) setHov(null); });
    for (const t of ['click', 'dragstart', 'mousedown']) doc.addEventListener(t, ev => { if (active()) { ev.preventDefault(); ev.stopPropagation(); } }, true);
    doc.addEventListener('keydown', keys);
  };
  // El overlay redibuja sus filas a menudo: si el elemento tocado ya no está, se busca su sustituto.
  const live = () => { if (!sel) return null; if (sel.node?.isConnected && sel.node.ownerDocument === frame?.contentDocument) return sel.node; try { return frame.contentDocument.querySelector('body ' + sel.s); } catch { return null; } };
  const elementPanel = () => {
    if (!sel) return null;
    const p = elData(sel.s, true)[1];
    const tx = D().tx.find(x => x[0] === sel.text || x[1] === sel.text);
    const scope = one => { const node = live(); if (!node) return toast('Vuelve a tocarlo en la vista previa'); const old = elData(sel.s), s = pathOf(node, one); if (old && s !== sel.s) { D().el = D().el.filter(x => x !== old && x[0] !== s); D().el.push([s, old[1], sel.label]); } sel.s = s; sel.one = one; mark(); changed(true); };
    return el('div', { class: 'oe-sel' },
      el('div', { class: 'oe-selh' }, el('b', {}, sel.label), el('button', { type: 'button', class: 'oe-x', title: 'Dejar de editarlo', onclick: () => select(null) }, '✕')),
      el('div', { class: 'seg oe-seg' }, el('button', { type: 'button', class: sel.one ? '' : 'on', onclick: () => scope(false) }, 'Todos los iguales'), el('button', { type: 'button', class: sel.one ? 'on' : '', onclick: () => scope(true) }, 'Solo este')),
      sel.text && !OV_DEMO.has(sel.text) && !/^[\d\s.,:×x%+\-–/#$]+$/u.test(sel.text) ? row('Texto', el('input', { value: tx ? tx[1] : sel.text, onchange: e => { const v = e.target.value; if (tx) tx[1] = v; else D().tx.push([sel.text, v, 0]); changed(true); } })) : null,
      flip('Mostrar', !p.h, v => { if (v) delete p.h; else p.h = 1; }),
      color('Color', 'c', { obj: p }),
      slide('Tamaño', 'z', { min: 20, max: 400, step: 5, unit: '%', start: 100, obj: p }),
      row('Letra', choose([['', 'La del overlay'], ...OV_FONTS.slice(1)], p.f || '', v => { if (v) p.f = v; else delete p.f; changed(); }, { 'aria-label': 'Letra del elemento' })),
      row('Grosor', choose(OV_WEIGHTS, p.w || '0', v => { if (v !== '0') p.w = Number(v); else delete p.w; changed(); }, { 'aria-label': 'Grosor del elemento' })),
      row('Fondo', choose([['', 'El del overlay'], ['none', 'Sin fondo'], ['c', 'Un color…']], !p.b ? '' : p.b === 'none' ? 'none' : 'c', v => { if (!v) delete p.b; else p.b = v === 'c' ? '#000000' : 'none'; changed(true); }, { 'aria-label': 'Fondo del elemento' })),
      p.b && p.b !== 'none' ? color('Color del fondo', 'b', { obj: p, none: false }) : null,
      slide('Opacidad', 'o', { min: 0, max: 100, step: 5, unit: '%', start: 100, obj: p }),
      slide('Mover a los lados', 'x', { min: -800, max: 800, unit: 'px', start: 0, obj: p }),
      slide('Mover arriba o abajo', 'y', { min: -800, max: 800, unit: 'px', start: 0, obj: p }),
      slide('Girar', 'r', { min: -180, max: 180, unit: '°', start: 0, obj: p }),
      el('div', { class: 'row' },
        el('button', { type: 'button', class: 'btn tiny soft', onclick: () => { const u = live()?.parentElement; if (!u || u === u.ownerDocument.body) return toast('No hay nada por encima'); select(u); } }, '⬆ Lo que lo contiene'),
        el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => { D().el = D().el.filter(x => x[0] !== sel.s); changed(true); } }, '⟲ Quitar cambios')));
  };

  // ---------- menú ----------
  const search = el('input', { type: 'search', placeholder: 'Buscar una opción (color, borde, fotos…)', 'aria-label': 'Buscar una opción', oninput: () => filter() });
  const side = el('div', { class: 'oe-menu' });
  const filter = () => {
    const q = search.value.trim().toLowerCase(); side.classList.toggle('searching', !!q);
    side.querySelectorAll('.oe-g').forEach(g => {
      const rows = [...g.querySelectorAll('[data-t]')]; if (!q) { rows.forEach(r => r.classList.remove('hidden')); g.classList.remove('hidden'); g.open = ovEdUi.open.has(g.dataset.g); return; }
      const all = g.querySelector('summary').textContent.toLowerCase().includes(q); let n = 0;
      rows.forEach(r => { const ok = all || r.dataset.t.includes(q); r.classList.toggle('hidden', !ok); if (ok) n++; });
      g.classList.toggle('hidden', !n && !all); g.open = !!(n || all);
    });
    side.classList.toggle('nothing', !!q && !side.querySelector('.oe-g:not(.hidden)'));
  };
  const preset = p => { const keep = { tx: D().tx, el: D().el, css: D().css }; m.o.d = { ...ovClone(OV_DESIGN_DEFAULT), ...ovClone(p[3]), ...keep }; if (p[0] === 'orig') { m.o.skin = 'glass'; m.o.accent = ''; m.o.theme = ''; } changed(true); };
  const sig = d => designParams({ ...d, hide: [...(d.hide || [])].sort(), tx: [], el: [], css: '' }).join('&');
  const isPreset = p => sig(D()) === sig({ ...OV_DESIGN_DEFAULT, ...p[3] });
  const menu = () => {
    if (dead) return;
    const top = side.scrollTop, d = D(), o = m.o, has = k => !!parts[k], plain = d.plain === '1', textParts = OV_TEXT_PARTS.filter(has);
    if (sel) tidy();
    const byHand = [...D().el];
    const accents = el('div', { class: 'accent-row' }, OV_ACCENTS.map(c => el('button', { type: 'button', title: c || 'Por defecto', class: 'acc' + (o.accent === c ? ' on' : ''), style: c ? `background:${c}` : 'background:conic-gradient(#a855f7,#ec4899,#22d3ee,#a855f7)', onclick: () => { o.accent = c; changed(true); } })),
      el('input', { type: 'color', value: o.accent || '#a855f7', title: 'Otro color', oninput: e => { o.accent = e.target.value; changed(); } }));
    const off = parts.off;
    side.replaceChildren(
      elementPanel(),
      off ? null : el('div', { class: 'oe-presets' }, OV_PRESETS.map(p => el('button', { type: 'button', class: 'oe-p oe-p-' + p[0] + (isPreset(p) ? ' on' : ''), onclick: () => preset(p) }, el('b', {}, p[1]), el('small', {}, p[2])))),
      group('own', '⚙ Opciones de este overlay',
        OV_PANEL[m.file] ? el('div', { class: 'oe-panel', 'data-t': 'día empezar total contar' }, OV_PANEL[m.file]()) : null,
        m.tt ? row(m.tt[2] || 'Título de arriba', el('input', { value: o.ttl.text, placeholder: m.tt[1], disabled: o.ttl.hide || hidden('title'), onchange: e => { o.ttl.text = e.target.value; changed(); } })) : null,
        m.own.filter(([k]) => k !== 'notitle').map(([k, label, list, , ph]) => list === 'text' ? row(label, el('input', { value: o.opt[k] || '', placeholder: ph || '', 'aria-label': label, onchange: e => { o.opt[k] = e.target.value; changed(); } })) : pick(label, k, list, o.opt))),
      off ? null : group('see', '👁 Qué se ve',
        flip('Modo simple (sin fondos ni colores)', plain, v => { d.plain = v ? '1' : '0'; }),
        plain ? flip('Conservar los colores del texto', d.keepc === '1', v => { d.keepc = v ? '1' : '0'; }) : flip('Marco animado', d.frame !== '0', v => { d.frame = v ? '1' : '0'; }),
        plain && d.card !== 'color' ? null : flip('Fondo de la tarjeta', d.card !== 'none', v => { d.card = v ? 'auto' : 'none'; }),
        !plain && has('row') ? flip('Fondo de las filas', d.rowbg !== 'none', v => { d.rowbg = v ? 'auto' : 'none'; }) : null,
        ['title', 'name', 'text', 'val', 'sub', 'num', 'badge', 'av', 'ico', 'gift', 'emo', 'bar', 'deco', 'fx'].filter(k => k === 'emo' || has(k)).map(k => flip(OV_PART[k], !(hidden(k) || (k === 'title' && ((m.tt && o.ttl.hide) || o.opt.notitle === '1'))), v => { setHidden(k, !v); if (k === 'title') { o.ttl.hide = false; if (o.opt.notitle) o.opt.notitle = '0'; } }))),
      off ? null : group('font', '🔤 Letra',
        pick('Tipo de letra', 'font', OV_FONTS),
        slide('Tamaño', 'fs', { min: 30, max: 300, step: 5, unit: '%', def: 100 }),
        pick('Grosor', 'fw', OV_WEIGHTS),
        color('Color', 'tcolor'),
        plain ? null : flip('Quitar los degradados del texto', d.flat === '1', v => { d.flat = v ? '1' : '0'; }),
        slide('Contorno', 'ow', { min: 0, max: 14, unit: 'px', def: 0 }), color('Color del contorno', 'oc', { none: false }),
        pick('Sombra', 'tshadow', [['0', 'Sin sombra'], ['1', 'Normal'], ['2', 'Fuerte'], ['3', 'Brillo neón']]),
        d.tshadow === '0' ? null : color('Color de la sombra', 'tshc', { start: d.tshadow === '3' ? '#a855f7' : '#000000' }),
        slide('Espacio entre letras', 'ls', { min: -5, max: 30, step: .5, unit: 'px', def: '', start: 0 }),
        flip('Todo en mayúsculas', d.up === '1', v => { d.up = v ? '1' : '0'; }), flip('Cursiva', d.it === '1', v => { d.it = v ? '1' : '0'; })),
      off ? null : group('st', '🎯 Cada texto por separado', textParts.map(k => { const s = d.st[k] = d.st[k] || {};
        return el('div', { class: 'oe-sub', 'data-t': OV_PART[k].toLowerCase() + ' color tamaño letra grosor' }, el('h4', {}, OV_PART[k]), color('Color', 'c', { obj: s }), slide('Tamaño', 'z', { min: 20, max: 400, step: 5, unit: '%', start: 100, obj: s }),
          row('Letra', choose([['', 'La general'], ...OV_FONTS.slice(1)], s.f || '', v => { if (v) s.f = v; else delete s.f; changed(); }, { 'aria-label': 'Letra' })), row('Grosor', choose(OV_WEIGHTS, s.w || '0', v => { if (v !== '0') s.w = v; else delete s.w; changed(); }, { 'aria-label': 'Grosor' }))); })),
      off ? null : group('tx', '✏️ Cambiar las palabras', textsPanel(m, () => changed(), () => push())),
      group('card', '🖼 Fondo y marco',
        off || plain ? null : [pick('Estilo', 'skin', OV_SKIN, o), row('Color de acento', accents)],
        off ? null : [pick('Fondo de la tarjeta', 'card', [['auto', plain ? 'Sin fondo' : 'El del estilo'], ...(plain ? [] : [['none', 'Sin fondo']]), ['color', 'Un color…']]),
          d.card === 'color' ? color('Color del fondo', 'cardColor', { none: false }) : null, d.card === 'color' || (!plain && d.card === 'auto') ? slide('Opacidad del fondo', 'cardop', { min: 0, max: 100, unit: '%', def: 92 }) : null,
          slide('Esquinas', 'radius', { min: 0, max: 60, unit: 'px', def: '', start: 24 }), slide('Borde', 'bw', { min: 0, max: 12, unit: 'px', def: 0 }), color('Color del borde', 'bcolor', { none: false }),
          slide('Espacio interior', 'pad', { min: 0, max: 80, unit: 'px', def: '', start: 16 }), slide('Ancho de la tarjeta', 'boxw', { min: 0, max: 1900, step: 10, unit: 'px', def: 0, start: 0 }),
          slide('Inclinar', 'rot', { min: -45, max: 45, unit: '°', def: 0 }), slide('Opacidad de todo', 'op', { min: 5, max: 100, step: 5, unit: '%', def: 100 })],
        row('Fondo de la pantalla', choose(OV_BG, o.bg, v => { o.bg = v; changed(true); }, { 'aria-label': 'Fondo de la pantalla' })), o.bg === 'custom' ? color('Color de la pantalla', 'color', { obj: o, none: false }) : null,
        pick('Tema', 'theme', [['', 'Normal'], ['winter', 'Invierno (nieve)']], o)),
      has('row') ? group('row', '☰ Filas', pick('Fondo', 'rowbg', [['auto', plain ? 'Sin fondo' : 'El del overlay'], ...(plain ? [] : [['none', 'Sin fondo']]), ['color', 'Un color…']]),
        d.rowbg === 'color' ? [color('Color del fondo', 'rowColor', { none: false }), slide('Opacidad', 'rowop', { min: 0, max: 100, step: 5, unit: '%', def: 60 })] : null,
        slide('Separación', 'rowgap', { min: 0, max: 60, unit: 'px', def: '', start: 6 }), slide('Espacio interior', 'rowpad', { min: 0, max: 40, unit: 'px', def: '', start: 8 }),
        slide('Esquinas', 'rowr', { min: 0, max: 60, unit: 'px', def: '', start: 14 }), slide('Borde', 'rowbw', { min: 0, max: 10, unit: 'px', def: 0 }), color('Color del borde', 'rowbc', { none: false })) : null,
      has('av') || has('ico') || has('gift') ? group('av', '📷 Fotos e iconos',
        has('av') ? [slide('Tamaño de las fotos', 'avsz', { min: 20, max: 400, step: 5, unit: '%', def: 100 }), pick('Forma de las fotos', 'avr', [['', 'La del overlay'], ['50', 'Redonda'], ['22', 'Esquinas suaves'], ['0', 'Cuadrada']]), plain ? null : flip('Aro de color', d.avring !== '0', v => { d.avring = v ? '1' : '0'; })] : null,
        has('ico') || has('gift') ? slide('Tamaño de iconos y regalos', 'icsz', { min: 20, max: 400, step: 5, unit: '%', def: 100 }) : null) : null,
      has('bar') ? group('bar', '▰ Barras', color('Color', 'barc'), color('Segundo color', 'barc2'), color('Color del fondo', 'barbg'), slide('Alto', 'barh', { min: 0, max: 120, unit: 'px', def: 0, start: 0 }), slide('Esquinas', 'barr', { min: 0, max: 60, unit: 'px', def: '', start: 16 })) : null,
      off ? null : group('anim', '🎬 Animaciones',
        pick('Al aparecer', 'in', [['auto', 'La del overlay'], ['none', 'Ninguna'], ['pop', 'Rebote'], ['fade', 'Fundido'], ['slide', 'Desde un lado'], ['up', 'Desde abajo'], ['down', 'Desde arriba'], ['zoom', 'Zoom'], ['bounce', 'Caída con rebote'], ['flip', 'Giro'], ['blur', 'Desenfoque']]),
        pick('Mientras espera', 'idle', [['none', 'Quieto'], ['float', 'Flotar'], ['pulse', 'Latido suave'], ['glow', 'Brillo'], ['breathe', 'Respirar'], ['wobble', 'Balanceo'], ['swing', 'Péndulo']]),
        pick('Cuando cambia un dato', 'update', [['bump', 'Destello suave'], ['entry', 'Repetir la aparición'], ['none', 'Nada']]),
        slide('Velocidad', 'aspeed', { min: 50, max: 200, step: 10, unit: '%', def: 100 }),
        flip('Animaciones continuas', d.loop !== '0', v => { d.loop = v ? '1' : '0'; })),
      group('obs', '📐 Tamaño y posición',
        pick('Formato', 'fmt', OV_FORMATS, o),
        o.fmt === 'custom' ? [row('Ancho', el('input', { type: 'number', value: o.w, min: 100, max: 3840, 'aria-label': 'Ancho', onchange: e => { o.w = Number(e.target.value); changed(); } })), row('Alto', el('input', { type: 'number', value: o.h, min: 100, max: 3840, 'aria-label': 'Alto', onchange: e => { o.h = Number(e.target.value); changed(); } }))] : null,
        slide('Tamaño del overlay', 'scale', { min: 40, max: 300, step: 5, unit: '%', def: 100, obj: o }),
        pick('Posición', 'align', OV_ALIGN, o)),
      byHand.length ? group('els', `👆 Cambiado a mano (${byHand.length})`, byHand.map(x => el('div', { class: 'oe-row', 'data-t': 'cambiado a mano' }, el('span', { class: 'oe-l' }, (x[1].h ? '🚫 ' : '') + (x[2] || x[0])), el('div', { class: 'oe-c' },
        el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => { D().el = D().el.filter(y => y !== x); if (sel?.s === x[0]) { sel = null; pause(false); } mark(); changed(true); } }, '⟲ Quitar'))))) : null,
      group('adv', '🧪 Más',
        el('div', { class: 'row', 'data-t': 'copiar pegar diseño todos url fijo' },
          el('button', { type: 'button', class: 'btn tiny soft', onclick: () => { const c = ovClone(D()); delete c.tx; delete c.el; navigator.clipboard.writeText('LT-DISEÑO:' + ovB64(JSON.stringify(c))).then(() => toast('Diseño copiado: ábrelo en otro overlay y pulsa «Pegar diseño»', 'ok')); } }, 'Copiar diseño'),
          el('button', { type: 'button', class: 'btn tiny soft', onclick: safe(async () => {
            const t = await ask('Pegar un diseño', 'Pega aquí el código que copiaste con «Copiar diseño».', ''); if (!t) return;
            let c; try { c = JSON.parse(decodeURIComponent(escape(atob(t.replace(/^LT-DISEÑO:/, '').replace(/-/g, '+').replace(/_/g, '/'))))); } catch { throw new Error('Ese código no es de un diseño'); }
            const ok = {}; for (const k of [...Object.keys(OV_DESIGN_DEFAULT), 'css']) if (c[k] !== undefined && (k === 'css' || typeof c[k] === typeof OV_DESIGN_DEFAULT[k] || typeof c[k] !== 'object')) ok[k] = c[k];
            m.o.d = { ...ovClone(OV_DESIGN_DEFAULT), ...ok, tx: D().tx, el: D().el }; if (!Array.isArray(m.o.d.hide)) m.o.d.hide = []; changed(true); }) }, 'Pegar diseño'),
          el('button', { type: 'button', class: 'btn tiny soft', onclick: safe(async () => { if (!await confirmBox('¿Usar este diseño en todos los overlays?', 'Reemplaza el diseño de los demás. Los textos que hayas cambiado en cada uno se conservan.', 'Usar en todos')) return; ovApplyAll(D()); ovSend(ovId(path), m.entry()); toast('Diseño aplicado a todos los overlays', 'ok'); all = true; }) }, 'Usar en todos'),
          el('button', { type: 'button', class: 'btn tiny soft', title: 'Esta URL se queda con el diseño de ahora aunque lo cambies después. Sirve para tener este overlay dos veces con distinto diseño.', onclick: () => navigator.clipboard.writeText(m.fixedUrl()).then(() => toast('URL copiada: guarda este diseño y no cambia aunque lo edites', 'ok')) }, 'Copiar URL con el diseño fijo')),
        off ? null : el('div', { 'data-t': 'css propio' }, el('div', { class: 'muted small' }, 'CSS propio, para quien sepa usarlo. Se aplica al final de todo.'), el('textarea', { class: 'oe-css', spellcheck: 'false', 'aria-label': 'CSS propio', placeholder: '.name { color: gold !important; }', oninput: e => { D().css = e.target.value; changed(); } }, D().css || ''))));
    side.append(el('p', { class: 'muted small oe-none' }, 'No hay ninguna opción con ese nombre.'));
    side.scrollTop = top; if (search.value) filter();
  };
  let all = false;

  // ---------- ventana ----------
  const bgs = el('div', { class: 'seg oe-bgs' }, [['game', 'Juego'], ['check', 'Cuadros'], ['dark', 'Negro'], ['light', 'Blanco'], ['green', 'Verde']].map(([k, t]) => el('button', { type: 'button', class: ovEdUi.stage === k ? 'on' : '', onclick: e => { ovEdUi.stage = k; stage.className = 'oe-stage bg-' + k; bgs.querySelectorAll('button').forEach(b => b.classList.toggle('on', b === e.currentTarget)); } }, t)));
  const root = el('div', { class: 'oe', role: 'dialog', 'aria-label': 'Editor de ' + name },
    el('header', { class: 'oe-top' }, el('button', { class: 'btn tiny ghost', onclick: () => close() }, '← Volver'), el('h2', { title: name }, name), sizeTag, el('div', { class: 'oe-acc' }, undoB, redoB,
      el('button', { class: 'btn tiny ghost', title: 'Quita todos los cambios de este overlay', onclick: safe(async () => { if (!await confirmBox('¿Restablecer este overlay?', 'Se quitan todos sus cambios: diseño, textos y lo que moviste. Puedes deshacerlo.', 'Restablecer')) return; sel = null; pause(false); const g = { ...ovClone(OV_DESIGN_DEFAULT) }; m.o = m.fresh({ d: g }); changed(true); }) }, '⟲ Restablecer'),
      OV_TEST[m.file] === null ? null : el('button', { class: 'btn tiny soft', title: 'Manda un evento de prueba a los overlays abiertos', onclick: safe(async () => { await (OV_TEST[m.file] || OV_TEST_DEFAULT)(); toast('Prueba enviada', 'ok'); }) }, '▶ Probar en OBS'),
      botonesUrl(m.url(), { studio: m.file !== 'dock.html' }))),
    el('div', { class: 'oe-body' },
      el('aside', { class: 'oe-side' }, el('div', { class: 'oe-search' }, search), side),
      el('section', { class: 'oe-main' },
        el('div', { class: 'oe-bar' }, el('span', { class: 'muted small oe-ver' }, 'Ver sobre'), bgs, el('span', { class: 'grow' }), pauseB,
          el('label', { class: 'switch' }, el('input', { type: 'checkbox', checked: ovEdUi.touch, onchange: e => { ovEdUi.touch = e.target.checked; if (!ovEdUi.touch) { sel = null; pause(false); menu(); } mark(); } }), el('i'), 'Tocar para editar')),
        stage,
        el('div', { class: 'oe-foot' }, el('p', { class: 'muted small' }, 'Toca cualquier parte del overlay para cambiarla, o arrástrala para moverla. Si ya lo tienes en OBS o LIVE Studio, se actualiza solo: la URL es siempre la misma.'), el('div', { class: 'row', style: 'margin:0' }, urlIn)))));
  function keys(e) {
    if (dead || document.querySelector('dialog[open]')) return;
    const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(e.target?.tagName || '') && e.target.type !== 'range' && e.target.type !== 'checkbox';
    if ((e.ctrlKey || e.metaKey) && !typing && /^[zy]$/i.test(e.key)) { e.preventDefault(); return travel(/y/i.test(e.key) || e.shiftKey ? 1 : -1); }
    if (e.key === 'Escape') { e.preventDefault(); if (typing) return e.target.blur(); return sel ? select(null) : close(); }
    if (typing || !sel || e.target?.type === 'range') return;
    const mv = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (mv) { e.preventDefault(); const p = elData(sel.s, true)[1], k = e.shiftKey ? 10 : 1; p.x = (p.x || 0) + mv[0] * k; p.y = (p.y || 0) + mv[1] * k; changed(true); }
    if (e.key === 'Delete') { e.preventDefault(); elData(sel.s, true)[1].h = 1; changed(true); }
  }
  const close = () => {
    if (dead) return; dead = true; ovEd = null; clearTimeout(timer); clearTimeout(histT); tidy(); m.save();
    document.removeEventListener('keydown', keys); ro.disconnect(); root.remove(); document.body.classList.remove('oe-on');
    if (all) renderOverlays(); else onClose?.();
  };
  const ro = new ResizeObserver(fit);
  document.addEventListener('keydown', keys);
  document.body.append(root); document.body.classList.add('oe-on'); ro.observe(stage);
  ovEd = { close, model: m };
  urlIn.value = m.url(); tools(); menu(); load();
  return ovEd;
}

// ===================================================================== palabras propias de cada overlay
function textsPanel(m, update) {
  const d = m.o.d, list = el('div', { class: 'tx-list' });
  const draw = () => list.replaceChildren(...(d.tx.length ? d.tx.map((x, i) => el('div', { class: 'oe-tx' },
    el('input', { value: x[0], placeholder: 'Texto original', title: 'Texto que sale ahora', onchange: e => { x[0] = e.target.value; update(); } }),
    el('input', { value: x[1] ?? '', placeholder: 'Vacío = ocultarlo', title: 'Tu texto', onchange: e => { x[1] = e.target.value; update(); } }),
    el('label', { class: 'switch', title: 'Cambiarlo también dentro de frases más largas (por ejemplo «envió» en «Ana envió 5 rosas»)' }, el('input', { type: 'checkbox', checked: !!x[2], onchange: e => { x[2] = e.target.checked ? 1 : 0; update(); } }), el('i'), 'También dentro de frases'),
    el('button', { type: 'button', class: 'oe-x', title: 'Quitar', onclick: () => { d.tx.splice(i, 1); draw(); update(); } }, '✕')))
    : [el('div', { class: 'muted small' }, 'Pulsa «Detectar textos» para ver las palabras de este overlay y cambiarlas.')]));
  // Abre el overlay en segundo plano (sin imágenes, para leer el texto tal cual) y recoge sus textos.
  const detect = safe(async () => {
    const f = el('iframe', { style: 'position:fixed;left:-3000px;top:0;width:1280px;height:900px;opacity:0;pointer-events:none' });
    f.src = m.join(m.src(m.params().split('&').filter(p => !/^(tx|hide|el)=/.test(p)).join('&')), 'icons=0');
    document.body.append(f);
    await new Promise(r => setTimeout(r, 2600));
    const seen = new Set(d.tx.map(x => x[0])), found = [];
    // Los nombres de los espectadores de ejemplo no son textos del overlay.
    try { for (const u of f.contentWindow.LT?.demoUsers || []) seen.add(u.nick); OV_DEMO.forEach(n => seen.add(n)); } catch { }
    try {
      const w = f.contentDocument.createTreeWalker(f.contentDocument.body, NodeFilter.SHOW_TEXT);
      while (w.nextNode()) {
        const t = w.currentNode.nodeValue.trim(), p = w.currentNode.parentElement;
        if (!t || t.length < 2 || t.length > 60 || /^[\d\s.,:×x%+\-–/#$💰⭐❤]+$/u.test(t) || p.closest('script,style')) continue;
        if (!seen.has(t)) { seen.add(t); found.push(t); }
      }
    } finally { f.remove(); }
    if (!found.length) { toast('No encontré textos nuevos en este overlay'); return; }
    d.tx.push(...found.slice(0, 30).map(t => [t, t, 0])); draw(); toast(`${Math.min(found.length, 30)} textos encontrados: cambia los que quieras`, 'ok');
  });
  draw();
  return el('div', { 'data-t': 'cambiar palabras textos título' }, list,
    el('div', { class: 'row' }, el('button', { type: 'button', class: 'btn tiny soft', onclick: detect }, '🔍 Detectar textos'),
      el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => { d.tx.push(['', '', 1]); draw(); } }, '＋ Añadir a mano'),
      el('button', { type: 'button', class: 'btn tiny ghost', onclick: () => { d.tx = m.o.d.tx = d.tx.filter(x => x[0] && x[0] !== x[1]); draw(); update(); } }, 'Quitar los que no cambian')));
}
