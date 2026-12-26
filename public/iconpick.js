// LiveTok 1.7.1 · Cómo se ve cada regla en los overlays (Menú de regalos, Valores del subathon, Interacciones…):
// texto propio y una imagen a cada lado (subida por ti, de la biblioteca de LiveTok o por enlace).
(() => {
  if (!window.LTI) return;
  const CATS = [['mc', '⛏ Minecraft y acciones'], ['ui', '✨ General']];
  const textIn = el('input', { placeholder: 'Automático (p. ej. «Cualquier regalo», «1 Rosa»…)', oninput: e => { draft.overlayText = e.target.value; } });
  const unitIn = el('input', { placeholder: 'Opcional, debajo del texto (p. ej. «por moneda»)', oninput: e => { draft.overlayUnit = e.target.value; } });
  const grid = el('div', { class: 'ico-grid hidden' });
  // Dos imágenes por regla: lo que mandan (izquierda) = lo que pasa (derecha).
  const EMO = { gift: '🎁', like: '❤️', follow: '💜', share: '🔁', subscribe: '⭐', join: '👋', chat: '💬', redeem: '🎟', raid: '🚀' };
  const lados = [];
  function lado(titulo, nota, kImg, kIco, auto) {
    const cur = el('div', { class: 'ico-cur-box' });
    const urlIn = el('input', { placeholder: 'o pega un enlace (https://…)', 'aria-label': titulo + ': enlace de imagen', oninput: e => { const v = e.target.value.trim(); draft[kImg] = v; if (v) draft[kIco] = ''; paint(); } });
    const poner = (img, ico) => { draft[kImg] = img; draft[kIco] = ico; urlIn.value = ''; paint(); };
    const file = el('input', { type: 'file', accept: 'image/*', style: 'display:none', onchange: safe(async e => {
      const f = e.target.files[0]; e.target.value = ''; if (!f) return;
      const r = await fetch('/api/media?name=' + encodeURIComponent(f.name), { method: 'POST', headers: { 'content-type': 'application/octet-stream' }, body: f });
      const j = await r.json(); if (!r.ok) throw new Error(j.error || 'No se pudo subir');
      S.media = j; poner('/media/' + encodeURIComponent(f.name), ''); toast('Imagen subida ✅', 'ok');
    }) });
    const paint = () => {
      if (!draft) return;
      const img = draft[kImg], ic = draft[kIco];
      cur.replaceChildren(img ? el('img', { src: img, alt: '' }) : ic ? LTI.img(ic, '', 'ico-big') : auto(), el('small', {}, img || ic ? 'Elegida por ti' : 'Automática'));
    };
    const L = { titulo, poner, paint, abrir() { urlIn.value = /^https?:/.test(draft[kImg] || '') ? draft[kImg] : ''; paint(); } };
    L.nodo = el('div', { class: 'ico-lado' }, el('b', {}, titulo), el('small', { class: 'muted' }, nota), cur,
      el('div', { class: 'row wrap' },
        el('button', { type: 'button', class: 'btn soft', onclick: () => file.click() }, 'Subir imagen'), file,
        el('button', { type: 'button', class: 'btn soft', onclick: () => biblioteca(L) }, 'Biblioteca'),
        el('button', { type: 'button', class: 'btn ghost', onclick: () => poner('', '') }, 'Automática')), urlIn);
    lados.push(L); return L;
  }
  const izq = lado('Lo que mandan', 'Imagen de la izquierda', 'triggerImage', 'triggerIcon', () => {
    const t = $('#ruleForm').elements.ttype.value || draft.trigger.type, g = t === 'gift' && draft.trigger.gift ? giftByName(draft.trigger.gift, draft.trigger.giftCoins) : null;
    return g?.image ? el('img', { src: g.image, alt: '' }) : el('span', { class: 'ico-emo' }, EMO[t] || '⚡');
  });
  const der = lado('Lo que pasa', 'Imagen de la derecha', 'overlayImage', 'icon', () => el('span', { class: 'ico-emo' }, '✨'));
  let destino = null;
  const gridT = el('div', { class: 'ico-cat' });
  function biblioteca(L) {
    const cerrar = destino === L && !grid.classList.contains('hidden'); destino = L; fillGrid();
    gridT.textContent = 'Elige la imagen de «' + L.titulo + '»'; grid.classList.toggle('hidden', cerrar); if (!cerrar) grid.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  }
  const box = el('details', { class: 'avanzado chico ico-field' },
    el('summary', {}, el('b', {}, 'Cómo se ve en los overlays'), el('small', {}, 'Texto y las dos imágenes de esta regla en el menú de regalos, el subathon y las interacciones.')),
    el('label', { class: 'field' }, 'Texto que se verá', textIn),
    el('label', { class: 'field' }, 'Texto pequeño', unitIn),
    el('div', { class: 'ico-par' }, izq.nodo, el('span', { class: 'ico-igual', 'aria-hidden': 'true' }, '='), der.nodo),
    grid);
  function fillGrid() {
    if (grid.childElementCount) return;
    grid.append(gridT);
    for (const [c, title] of CATS) {
      grid.append(el('div', { class: 'ico-cat' }, title));
      grid.append(...LTI.list.filter(i => i.cat === c).map(i => el('button', { type: 'button', class: 'ico-opt', title: i.label, onclick: () => { destino.poner('', i.name); grid.classList.add('hidden'); } }, LTI.img(i.name, i.label, 'ico-big'), el('small', {}, i.label))));
    }
  }
  // Si cambias el regalo o el tipo de evento, la imagen automática de la izquierda cambia con él.
  const oSel = renderGiftSelect, oTrig = setTrigger;
  window.renderGiftSelect = renderGiftSelect = (...a) => { oSel(...a); izq.paint(); };
  window.setTrigger = setTrigger = (...a) => { oTrig(...a); izq.paint(); };
  $('#ruleMas').after(box);
  const oOpen = openRule, oCollect = collectRule;
  window.openRule = openRule = i => {
    oOpen(i); grid.classList.add('hidden');
    textIn.value = draft.overlayText || ''; unitIn.value = draft.overlayUnit || '';
    lados.forEach(l => l.abrir());
    // Lo opcional se abre solo si ya tiene algo.
    const f = $('#ruleForm').elements; box.open = !!(draft.overlayText || draft.overlayUnit || draft.overlayImage || draft.icon || draft.triggerImage || draft.triggerIcon);
    $('#ruleMas').open = +f.cooldown.value > 0 || +f.userCooldown.value > 0 || +f.chance.value > 0 || f.whoMode.value !== 'all' || +f.cost.value > 0 || f.oncePerUser.checked || !!f.platform?.value;
  };
  window.collectRule = collectRule = () => {
    const r = oCollect();
    for (const k of ['icon', 'overlayText', 'overlayUnit', 'overlayImage', 'triggerIcon', 'triggerImage']) { const v = String(draft?.[k] || '').trim(); if (v) r[k] = v; else delete r[k]; }
    return r;
  };
  // En la lista de reglas se ve la imagen elegida.
  const oRender = renderRules;
  window.renderRules = renderRules = (...a) => {
    oRender(...a);
    for (const r of S.rules) {
      const ic = document.querySelector(`.rule[data-id="${CSS.escape(r.id)}"] .ico`); if (!ic) continue;
      if (r.overlayImage) ic.replaceChildren(el('img', { src: r.overlayImage, class: 'ico-big', alt: '' }));
      else if (r.icon && !ic.querySelector('img')) ic.replaceChildren(LTI.img(r.icon, '', 'ico-big'));
    }
  };
})();
