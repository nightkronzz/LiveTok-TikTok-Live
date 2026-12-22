// LiveTok · cambia los emojis por las imágenes animadas de /icons (panel y overlays).
// Se salta campos de texto, menús desplegables y lo marcado con .no-ico. En los overlays, ?icons=0 lo desactiva.
(() => {
  if (window.LTI) return;
  const D = window.LT_ICONS || { map: {}, list: [] };
  const RE = /\p{Extended_Pictographic}(?:\uFE0F|\u200D\p{Extended_Pictographic}\uFE0F?|\p{Emoji_Modifier})*/gu;
  const SKIP = 'input,textarea,select,option,script,style,code,pre,[contenteditable],.no-ico,svg,title';
  const url = n => '/icons/' + n + '.svg';
  const find = e => D.map[e] || D.map[e.replace(/\uFE0F/g, '')] || D.map[e + '\uFE0F'];
  /** <img> de un icono por nombre (para usar desde el código). */
  const img = (name, alt = '', cls = 'lti') => { const i = document.createElement('img'); i.className = cls; i.src = url(name); i.alt = alt; i.draggable = false; i.decoding = 'async'; return i; };
  function swapText(t) {
    const s = t.nodeValue; if (!s || s.length > 4000) return;
    RE.lastIndex = 0; if (!RE.test(s) && !(window.LT_LIMPIO && /^\s*[■●↺]/.test(s))) return;
    const p = t.parentElement; if (!p || p.closest(SKIP)) return;
    // En el panel, los títulos y botones van solo con texto; si el botón es solo una imagen, se queda.
    if (window.LT_LIMPIO && p.closest('h1,h2,h3,h4,button,.btn,.tag,.badge,summary,.chip,label') && /[\p{L}\p{N}]/u.test(p.closest('h1,h2,h3,h4,button,.btn,.tag,.badge,summary,.chip,label').textContent)) {
      const limpio = s.replace(RE, '').replace(/^\s*[■●↺]\s*/, '').replace(/ {2,}/g, ' ').replace(/^ /, ''); if (limpio !== s && limpio.trim()) t.nodeValue = limpio; if (limpio.trim()) return; RE.lastIndex = 0;
    }
    RE.lastIndex = 0;
    let m, last = 0, hit = false; const frag = document.createDocumentFragment();
    while ((m = RE.exec(s))) {
      const n = find(m[0]); if (!n) continue;
      hit = true;
      if (m.index > last) frag.append(s.slice(last, m.index));
      frag.append(img(n, m[0]));
      last = m.index + m[0].length;
    }
    if (!hit) return;
    if (last < s.length) frag.append(s.slice(last));
    t.replaceWith(frag);
  }
  function apply(root) {
    if (!root) return;
    if (root.nodeType === 3) return swapText(root);
    if (root.nodeType !== 1 || root.closest?.(SKIP)) return;
    const w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    const list = []; while (w.nextNode()) list.push(w.currentNode);
    list.forEach(swapText);
  }
  function watch(root = document.body) {
    apply(root);
    new MutationObserver(ms => { for (const m of ms) { if (m.type === 'characterData') swapText(m.target); else m.addedNodes.forEach(apply); } })
      .observe(root, { childList: true, subtree: true, characterData: true });
  }
  window.LTI = { apply, watch, img, url, list: D.list, has: n => D.list.some(x => x.name === n), forEmoji: find };
  const css = document.createElement('style');
  css.textContent = 'img.lti{height:1.18em!important;width:auto!important;max-width:none!important;min-width:0!important;vertical-align:-.22em;display:inline-block!important;margin:0 .04em!important;padding:0!important;border:0!important;border-radius:0!important;box-shadow:none!important;background:none!important;object-fit:contain!important;pointer-events:none;-webkit-user-drag:none}';
  (document.head || document.documentElement).append(css);
})();
