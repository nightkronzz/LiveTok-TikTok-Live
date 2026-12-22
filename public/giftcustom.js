// LiveTok 1.7 · Nombre e imagen propios de cada regalo (se ven en alertas, overlays, menús y textos {gift}).
(() => {
  const C = () => (S.settings.giftCustom ||= {});
  const save = async () => { await api('PUT', '/api/settings', { giftCustom: S.settings.giftCustom }); };
  function dialog(g) {
    const cur = C()[g.ids[0]] || {};
    const st = { name: cur.name || '', image: cur.image || '' };
    const orig = { name: g.origName || g.name, image: g.origImage || g.image };
    const prev = el('div', { class: 'gc-prev' });
    const paintPrev = () => prev.replaceChildren(el('img', { src: st.image || orig.image, alt: '', onerror: e => { e.target.replaceWith(el('span', { class: 'gi' }, '🎁')); } }), el('b', {}, st.name || orig.name), el('span', { class: 'muted' }, ' · 💰 ' + fmt(g.coins)));
    const nameIn = el('input', { value: st.name, placeholder: orig.name, oninput: e => { st.name = e.target.value; paintPrev(); } });
    const urlIn = el('input', { value: /^https?:/.test(st.image) ? st.image : '', placeholder: 'https://… (imagen o GIF)', oninput: e => { st.image = e.target.value.trim(); paintPrev(); } });
    const file = el('input', { type: 'file', accept: 'image/*', style: 'display:none', onchange: safe(async e => {
      const f = e.target.files[0]; if (!f) return;
      const r = await fetch('/api/media?name=' + encodeURIComponent(f.name), { method: 'POST', headers: { 'content-type': 'application/octet-stream' }, body: f });
      const j = await r.json(); if (!r.ok) throw new Error(j.error || 'No se pudo subir');
      S.media = j; st.image = '/media/' + encodeURIComponent(f.name); urlIn.value = ''; paintPrev(); toast('Imagen subida ✅', 'ok');
    }) });
    const lib = el('div', { class: 'ico-grid hidden' }, ...(window.LTI ? LTI.list.map(i => el('button', { type: 'button', class: 'ico-opt', title: i.label, onclick: () => { st.image = LTI.url(i.name); urlIn.value = ''; paintPrev(); lib.classList.add('hidden'); } }, LTI.img(i.name, i.label, 'ico-big'), el('small', {}, i.label))) : []));
    const media = (S.media || []).filter(m => /\.(png|jpe?g|gif|webp|svg)$/i.test(m));
    const mediaSel = media.length ? el('select', { onchange: e => { if (e.target.value) { st.image = '/media/' + encodeURIComponent(e.target.value); urlIn.value = ''; paintPrev(); } } }, el('option', { value: '' }, 'De tus archivos…'), ...media.map(m => el('option', { value: m }, m))) : null;
    const d = el('dialog', { class: 'modal' },
      el('div', { class: 'modal-head' }, el('h2', {}, '✏️ Personalizar regalo'), el('button', { class: 'x', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body' },
        prev,
        el('label', { class: 'field' }, 'Nombre que se verá', nameIn, el('small', { class: 'muted' }, `Original: ${orig.name}. Vacío = el original. Tus reglas siguen funcionando igual.`)),
        el('div', { class: 'field' }, el('span', {}, 'Imagen'),
          el('div', { class: 'row wrap', style: 'margin:4px 0' },
            el('button', { type: 'button', class: 'btn soft', onclick: () => file.click() }, '📁 Subir imagen'), file,
            el('button', { type: 'button', class: 'btn soft', onclick: () => lib.classList.toggle('hidden') }, '🎨 De la biblioteca de LiveTok'),
            mediaSel,
            el('button', { type: 'button', class: 'btn ghost', onclick: () => { st.image = ''; urlIn.value = ''; paintPrev(); } }, 'La original')),
          urlIn, lib)),
      el('div', { class: 'modal-foot' },
        el('button', { class: 'btn danger', onclick: safe(async () => { for (const id of g.ids) delete C()[id]; await save(); d.close(); toast('Regalo restablecido'); }) }, 'Restablecer'),
        el('div', { class: 'row' }, el('button', { class: 'btn ghost', onclick: () => d.close() }, 'Cancelar'),
          el('button', { class: 'btn primary', onclick: safe(async () => {
            const v = { name: st.name.trim(), image: st.image };
            for (const id of g.ids) { if (v.name || v.image) C()[id] = v; else delete C()[id]; }
            await save(); d.close(); toast('Regalo personalizado ✅', 'ok');
          }) }, 'Guardar'))));
    d.addEventListener('close', () => d.remove());
    document.body.append(d); paintPrev(); d.showModal();
  }
  window.customizeGift = dialog;
  // Botón en la ventanita de cada regalo (Regalos → toca uno).
  const old = giftPop;
  window.giftPop = giftPop = (g, anchor) => {
    old(g, anchor);
    const pop = document.querySelector('.gift-pop'); if (!pop) return;
    pop.append(el('button', { class: 'btn soft', onclick: () => { closeGiftPop(); dialog(g); } }, '✏️ Personalizar nombre e imagen'));
    if (g.custom) pop.append(el('div', { class: 'muted small' }, 'Personalizado (original: ' + (g.origName || g.name) + ')'));
  };
})();
