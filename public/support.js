// LiveTok · "Apoyar LiveTok": donaciones voluntarias. Los enlaces vienen de support.json en GitHub,
// así se pueden cambiar sin sacar otra versión. Si no hay enlaces, no se muestra nada.
(() => {
  let cfg = null;
  const link = (l, big) => el('a', { class: 'sup-link' + (big ? ' big' : ''), href: l.url, target: '_blank', rel: 'noopener' },
    el('span', { class: 'sup-ico' }, l.icon || '💜'),
    el('span', { class: 'sup-txt' }, el('b', {}, l.label), l.note ? el('small', {}, l.note) : null),
    l.affiliate ? el('em', { class: 'sup-aff', title: 'Si compras con este enlace, LiveTok recibe una pequeña comisión sin que pagues más.' }, 'afiliado') : null);
  function dialog() {
    const d = el('dialog', { class: 'modal sup-modal' },
      el('div', { class: 'modal-head' }, el('h2', {}, '💜 ' + cfg.title), el('button', { class: 'x', onclick: () => d.close() }, '✕')),
      el('div', { class: 'modal-body' },
        el('p', {}, cfg.text || 'LiveTok es gratis y lo seguirá siendo. Si te ayuda en tus directos, puedes apoyar su desarrollo con lo que quieras.'),
        el('div', { class: 'sup-list' }, ...cfg.links.map(l => link(l, true))),
        el('p', { class: 'muted small' }, 'Es totalmente voluntario: todas las funciones siguen igual aunque no dones. El pago se hace en la página de cada servicio; LiveTok no ve tus datos.')),
      el('div', { class: 'modal-foot' }, el('span'), el('button', { class: 'btn ghost', onclick: () => d.close() }, 'Cerrar')));
    d.addEventListener('close', () => d.remove());
    document.body.append(d); d.showModal();
  }
  function paint() {
    document.querySelectorAll('.sup-entry').forEach(n => n.remove());
    if (!cfg || !cfg.links.length) return;
    const foot = document.querySelector('.side-foot');
    if (foot) foot.prepend(el('button', { class: 'sup-entry sup-side', onclick: dialog, title: cfg.title }, '💜 ', el('span', {}, 'Apoyar LiveTok')));
    const grid = document.querySelector('#view-account .grid-2');
    if (grid) grid.append(el('div', { class: 'card sup-entry' },
      el('h3', {}, '💜 ' + cfg.title),
      el('p', { class: 'muted' }, cfg.text || 'LiveTok es gratis. Si te ayuda, puedes apoyar su desarrollo.'),
      el('div', { class: 'sup-list' }, ...cfg.links.map(l => link(l)))));
  }
  window.LTSupport = { open: () => cfg && cfg.links.length && dialog() };
  fetch('/api/support').then(r => r.json()).then(j => { cfg = j; paint(); }).catch(() => {});
})();
