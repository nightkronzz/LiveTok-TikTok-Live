window.LT_LIMPIO = true; // icons/use.js: títulos y botones sin imágenes
// LiveTok 1.9 · Menú corto con pestañas y temas de la app.
'use strict';
// Iconos de línea propios (mismo trazo que el menú).
const ICO = {
  inicio: '<path d="M3 11l9-7 9 7v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"/>',
  directo: '<circle cx="12" cy="12" r="3"/><path d="M7.8 16.2a6 6 0 0 1 0-8.4M16.2 7.8a6 6 0 0 1 0 8.4M4.9 19.1a10 10 0 0 1 0-14.2M19.1 4.9a10 10 0 0 1 0 14.2"/>',
  lives: '<rect x="2" y="5" width="20" height="14" rx="3"/><path d="M10 9.2v5.6l5-2.8z"/>',
  acciones: '<path d="M13 2L4 14h7l-1 8 9-12h-7z"/>',
  juegos: '<path d="M6 11h4M8 9v4M15 12h.01M18 10h.01"/><rect x="2" y="6" width="20" height="12" rx="6"/>',
  cubo: '<path d="M12 3l8 4.500v9L12 21l-8-4.500v-9zM4 7.500l8 4.500 8-4.500M12 12v9"/>',
  overlays: '<rect x="2" y="4" width="20" height="14" rx="2"/><path d="M8 21h8M12 18v3"/>',
  sonido: '<path d="M11 5L6 9H2v6h4l5 4zM15.5 8.5a5 5 0 0 1 0 7M19 5a10 10 0 0 1 0 14"/>',
  gente: '<circle cx="9" cy="8" r="4"/><path d="M2 21a7 7 0 0 1 14 0M16 3.5a4 4 0 0 1 0 8M22 21a7 7 0 0 0-4-6.3"/>',
  ayuda: '<circle cx="12" cy="12" r="9"/><path d="M9.2 9.2a2.8 2.8 0 1 1 4.2 2.4c-.9.5-1.4 1-1.4 2M12 17h.01"/>',
  ajustes: '<path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/>',
  panel: '<path d="M4 20V10M10 20V4M16 20v-7M22 20H2"/>',
  corazon: '<path d="M12 20s-7.5-4.6-9.3-9.2C1.4 7.300 3.600 4 7 4c2.100 0 3.800 1.200 5 3 1.200-1.800 2.900-3 5-3 3.400 0 5.600 3.300 4.300 6.800C19.500 15.400 12 20 12 20z"/>',
  moneda: '<circle cx="12" cy="12" r="9"/><path d="M14.800 9.200c-.6-.8-1.600-1.200-2.800-1.200-1.600 0-2.800.8-2.800 2s1.100 1.700 2.800 2 2.800.9 2.800 2-1.200 2-2.800 2c-1.300 0-2.300-.5-2.900-1.300M12 6.500v11"/>',
  regalo: '<rect x="3" y="8" width="18" height="4" rx="1"/><path d="M12 8v13M19 12v8a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1v-8M7.500 8a2.500 2.500 0 0 1 0-5C11 3 12 8 12 8s1-5 4.500-5a2.500 2.500 0 0 1 0 5"/>',
  seguir: '<circle cx="10" cy="8" r="4"/><path d="M3 21a7 7 0 0 1 11.500-5.400M19 14v6M16 17h6"/>',
  compartir: '<circle cx="18" cy="5" r="3"/><circle cx="6" cy="12" r="3"/><circle cx="18" cy="19" r="3"/><path d="M8.600 10.500l6.800-4M8.600 13.500l6.800 4"/>',
  entrar: '<path d="M14 4h5a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-5M10 16l4-4-4-4M14 12H3"/>',
  ojo: '<path d="M2 12s3.600-7 10-7 10 7 10 7-3.600 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
  chat: '<path d="M21 12a8 8 0 0 1-11.800 7L3 21l2-6A8 8 0 1 1 21 12z"/>',
  estrella: '<path d="M12 3l2.700 5.700 6.300.8-4.600 4.300 1.200 6.200L12 17l-5.600 3 1.200-6.200L3 9.500l6.300-.8z"/>',
  reloj: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3.500 2"/>',
  subir: '<path d="M4 16l5-6 4 4 7-8M15 6h5v5"/>',
  fuera: '<path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  pausa: '<path d="M8 5v14M16 5v14"/>', bajar: '<path d="M3 7l6 6 4-4 8 8M21 11v6h-6"/>', movil: '<rect x="6" y="2" width="12" height="20" rx="3"/><path d="M11 18h2"/>', pulgar: '<path d="M7 11v9H4a1 1 0 0 1-1-1v-7a1 1 0 0 1 1-1zM7 11l4-8a2.500 2.500 0 0 1 2.500 2.500V9H19a2 2 0 0 1 2 2.300l-1.200 7A2 2 0 0 1 17.800 20H7"/>',
  jugar: '<path d="M7 4.500v15l12-7.500z"/>', buscar: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>', bien: '<path d="M4 12.500l5 5L20 6.500"/>',
  libro: '<path d="M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2zM4 19V5M8 7h7M8 11h5"/>', video: '<rect x="3" y="5" width="13" height="14" rx="2"/><path d="M16 10l5-3v10l-5-3z"/>', escudo: '<path d="M12 3l8 3v6c0 5-3.500 8-8 9-4.500-1-8-4-8-9V6z"/>', gorra: '<path d="M2 9l10-5 10 5-10 5zM6 11v5c0 1.500 3 3 6 3s6-1.500 6-3v-5M22 9v5"/>',
};
function ico(name, cls = '') { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('class', 'li ' + cls); s.innerHTML = ICO[name] || ''; return s; }

/** Quita los emojis de un texto (títulos del panel). */
const sinEmoji = t => String(t).replace(/[\p{Extended_Pictographic}\uFE0F\u200D]/gu, '').replace(/\s+/g, ' ').trim();
(() => {
  // [vista principal, icono, nombre, pestañas]
  const G = [
    ['home', 'inicio', 'Inicio'],
    ['directo', 'directo', 'En directo', [['directo', 'Ahora'], ['historial', 'Mis lives']]],
    ['lives', 'lives', 'LIVES'],
    ['rules', 'acciones', 'Acciones', [['rules', 'Reglas'], ['gifts', 'Regalos']]],
    ['presets', 'juegos', 'Juegos', [['presets', 'Listos para usar'], ['galeria', 'De la comunidad'], ['duelo', 'Chicas contra chicos'], ['roblox', 'Roblox'], ['minecraft', 'Minecraft']]],
    ['roblox', 'cubo', 'Roblox'], // atajo directo; también es una pestaña de Juegos
    ['overlays', 'overlays', 'Overlays', [['overlays', 'Overlays'], ['community', 'Metas'], ['wheel', 'Ruletas'], ['media', 'Mis archivos']]],
    ['voz', 'sonido', 'Sonido y chat', [['voz', 'Voz del chat'], ['audio', 'Sonidos'], ['chat', 'Comandos'], ['songs', 'Canciones']]],
    ['users', 'gente', 'Comunidad', [['users', 'Usuarios y puntos'], ['fidelidad', 'Fidelidad'], ['tools', 'Dinámicas']]],
    ['ayuda', 'ayuda', 'Ayuda', [['ayuda', 'Aprender'], ['faq', 'Preguntas'], ['legal', 'Condiciones y privacidad']]],
    ['settings', 'ajustes', 'Ajustes', [['settings', 'General'], ['temas', 'Apariencia'], ['account', 'Mi cuenta']]],
    ['panel', 'panel', 'Panel'],
  ];
  window.LT_MENU = G;
  const groupOf = v => G.find(g => g[0] === v) || G.find(g => g[3]?.some(t => t[0] === v));
  const last = {}; // última pestaña abierta de cada grupo
  const nav = $('#nav');
  const dots = { roblox: 'navRbxDot', minecraft: 'navMcDot', account: 'navUpdDot' };
  nav.replaceChildren(el('div', { class: 'nav-pill', id: 'navPill' }), ...G.map(([v, i, name]) =>
    el('button', { 'data-group': v, class: v === 'panel' ? 'hidden' : null, onclick: () => go(last[v] || v) }, ico(i), el('span', {}, name),
      v === 'directo' ? el('b', { class: 'dot-mini', id: 'navLiveDot' }) : null, v === 'lives' ? el('b', { class: 'count hidden', id: 'navLives' }) : null, v === 'roblox' ? el('b', { class: 'dot-mini', 'data-dot': dots.roblox }) : null, v === 'settings' ? el('b', { class: 'dot-mini', id: 'navUpdDot2' }) : null)));
  // Pestañas encima de cada vista del grupo.
  for (const [, , , tabs] of G) for (const [v] of tabs || []) {
    const view = $('#view-' + v); if (!view) continue;
    view.prepend(el('div', { class: 'subtabs', role: 'tablist' }, tabs.map(([t, name]) => el('button', { role: 'tab', 'data-tab': t, class: t === v ? 'on' : '', onclick: () => go(t) }, name, dots[t] ? el('b', { class: 'dot-mini', 'data-dot': dots[t] }) : null))));
  }
  // Los avisos de Roblox, Minecraft y actualización se pintan en su pestaña (los scripts escriben en estos puntos ocultos).
  const hid = $('#navHidden');
  const sync = () => { for (const id of Object.values(dots)) { const c = $('#' + id).className.replace('dot-mini', '').trim(); $$(`[data-dot="${id}"]`).forEach(b => b.className = 'dot-mini ' + c); if (id === 'navUpdDot') $('#navUpdDot2').className = 'dot-mini ' + c; } };
  new MutationObserver(sync).observe(hid, { subtree: true, attributes: true, attributeFilter: ['class'] });

  const old = go;
  go = function (view) {
    if (!$('#view-' + view)) view = 'home';
    old(view);
    const g = groupOf(view); if (g) last[g[0]] = view;
    $$('#nav button').forEach(b => b.classList.toggle('active', b.dataset.group === g?.[0]));
    movePill();
  };
  // Ir a una pestaña desde cualquier texto: <a href="#roblox">
  LTX.group = groupOf;

  // ---------- temas ----------
  const T = [
    ['morado', 'Noche morada', 'Oscuro'], ['medianoche', 'Medianoche', 'Oscuro'], ['carbon', 'Carbón', 'Oscuro'], ['bosque', 'Bosque', 'Oscuro'],
    ['galaxia', 'Galaxia', 'Espacial'], ['nebulosa', 'Nebulosa', 'Espacial'], ['marte', 'Marte', 'Espacial'],
    ['claro', 'Claro', 'Claro'], ['papel', 'Papel', 'Claro'],
    ['algodon', 'Algodón de azúcar', 'Pastel'], ['menta', 'Menta', 'Pastel'], ['cielo', 'Cielo', 'Pastel'],
  ];
  const root = document.documentElement;
  const put = t => { root.dataset.tema = T.some(x => x[0] === t) ? t : 'morado'; try { localStorage.setItem('lt_tema', root.dataset.tema); } catch {} };
  function paintThemes() {
    const host = $('#temasGrid'); if (!host) return;
    const kinds = [...new Set(T.map(t => t[2]))];
    host.replaceChildren(...kinds.map(k => el('div', { class: 'tema-grupo' }, el('h2', {}, { Oscuro: 'Oscuros', Espacial: 'Espaciales', Claro: 'Claros', Pastel: 'Pasteles' }[k]),
      el('div', { class: 'tema-grid' }, T.filter(t => t[2] === k).map(([id, name]) => el('button', { class: 'tema' + (root.dataset.tema === id ? ' on' : ''), 'aria-pressed': String(root.dataset.tema === id), onclick: safe(async () => {
        put(id); paintThemes(); S.settings.tema = id; await api('PUT', '/api/settings', { tema: id });
      }) },
        el('span', { class: 'tema-mini', 'data-tema': id }, el('i', { class: 'a' }, el('i'), el('i'), el('i')), el('i', { class: 'b' }, el('i', { class: 'h' }), el('i', { class: 'c' }), el('i', { class: 'c' }), el('i', { class: 'g' }))),
        el('b', {}, name)))))));
  }
  LTX.onView.temas = paintThemes;
  LTX.onState.push(() => { if (S.settings.tema) put(S.settings.tema); });
  put(root.dataset.tema || 'morado');
})();