// LiveTok 2.11 · Fidelidad: cuánto tiempo pasa cada persona en tus lives, a cuántos viene y quién más dona.
'use strict';
(() => {
  const DE = [['live', 'Este live'], ['semana', 'Esta semana'], ['mes', 'Este mes'], ['siempre', 'Desde siempre']];
  const POR = [['tiempo', 'Más tiempo'], ['lives', 'Más lives'], ['coins', 'Más monedas']];
  const NADA = { tiempo: 'El tiempo empieza a contarse en tu próximo live.', lives: 'Aquí saldrá quien venga a tus lives.', coins: 'Aquí saldrá quien te mande regalos.' };
  let de = 'siempre', por = 'tiempo', n = 30, q = '', pide = 0;
  /** 12000 → «3 h 20 min». */
  const rato = s => { const m = Math.floor((s || 0) / 60), h = Math.floor(m / 60); return !m ? (s > 0 ? '1 min' : '—') : !h ? m + ' min' : m % 60 ? `${fmt(h)} h ${m % 60} min` : fmt(h) + ' h'; };
  window.LT_rato = rato;
  const seg = (l, v, on, nombre) => el('div', { class: 'seg', role: 'group', 'aria-label': nombre }, l.map(([k, t]) => el('button', { type: 'button', class: k === v ? 'on' : '', 'aria-pressed': String(k === v), onclick: () => on(k) }, t)));
  const PF = { kick: 'Kick', twitch: 'Twitch' };

  function fila(u) {
    const abre = () => LT_ficha(u.id);
    return el('div', { class: 'fd-fila' + (u.puesto < 4 ? ' p' + u.puesto : ''), role: 'button', tabindex: 0, title: 'Ver su ficha', onclick: abre, onkeydown: e => { if (e.key === 'Enter') abre(); } },
      el('span', { class: 'n' }, u.puesto), el('span', { class: 'fd-quien' }, LT_cara(u, 'mini'), el('b', {}, u.nick || u.id), PF[u.platform] ? el('small', { class: 'muted' }, PF[u.platform]) : null),
      el('span', { class: por === 'tiempo' ? 'on' : '' }, rato(u.tiempo)), el('span', { class: por === 'lives' ? 'on' : '' }, u.lives ? fmt(u.lives) : '—'), el('span', {}, u.racha > 1 ? fmt(u.racha) : '—'), el('span', { class: por === 'coins' ? 'on' : '' }, u.coins ? fmt(u.coins) : '—'), el('span', { class: 'muted fd-visto' }, ago(u.visto)));
  }
  async function trae() {
    const yo = ++pide, r = await api('GET', `/api/fidelidad?de=${de}&por=${por}&n=${n}&q=${encodeURIComponent(q)}`); if (yo !== pide || !$('#fdLista')) return;
    const s = r.resumen, dato = (i, v, t) => el('div', { class: 'stat' }, ico(i), el('b', {}, v), el('span', {}, t));
    $('#fdDatos').replaceChildren(dato('gente', fmt(s.personas), 'personas'), dato('estrella', fmt(s.vuelven), 'vinieron a dos lives o más'), dato('reloj', rato(s.tiempo), 'entre todos'), dato('regalo', fmt(s.coins), 'monedas'));
    $('#fdLista').replaceChildren(...(r.list.length ? [el('div', { class: 'fd-fila fd-cab' }, ...['#', 'Persona', 'Tiempo', 'Lives', 'Seguidos', 'Monedas', 'Visto'].map((t, i) => el('span', { class: i === 6 ? 'fd-visto' : '' }, t))), ...r.list.map(fila)]
      : [el('div', { class: 'empty' }, q ? 'Nadie con ese nombre.' : NADA[por])]),
      r.total > r.list.length ? el('button', { type: 'button', class: 'btn soft fd-mas', onclick: safe(async () => { n += 30; await trae(); }) }, `Ver más (${fmt(r.total - r.list.length)})`) : '');
  }
  function pinta() {
    const pon = f => k => { f(k); n = 30; pinta(); };
    $('#fdTabla').replaceChildren(head('Quién es más fiel', el('input', { id: 'fdBusca', type: 'search', placeholder: 'Buscar a alguien…', 'aria-label': 'Buscar a alguien', value: q, oninput: e => { q = e.target.value; n = 30; trae().catch(() => {}); } })),
      el('div', { class: 'fd-filtros' }, seg(DE, de, pon(k => { de = k; }), 'De cuándo'), seg(POR, por, pon(k => { por = k; }), 'Ordenar por')), el('div', { class: 'fd-datos', id: 'fdDatos' }), el('div', { id: 'fdLista' }));
    trae().catch(e => toast(e.message, 'err'));
  }
  function lado() {
    const c = FX.fidelidad ||= { callado: 20 }, cmd = FX.commands, h = $('#fdMuestra'), a = $('#fdAjustes');
    h.replaceChildren(head('Muéstralo en tu live'), el('p', { class: 'muted' }, 'El top 30 de donadores y el top 30 de tiempo, por turnos. En Overlays → Ranking de fidelidad → Editar eliges qué lista sale, de cuándo, cuántas personas y cada cuánto pasa.'), urlBox('fidelidad.html'),
      el('p', { class: 'muted' }, 'Cada persona puede preguntar por lo suyo escribiendo ', el('b', {}, cmd.time || '!horas'), '.'));
    autoSave(a, 'fidelidad', c);
    a.replaceChildren(head('Cómo se cuenta', guardado()), el('p', { class: 'muted' }, 'TikTok avisa de quién entra, pero no de quién se va. LiveTok cuenta el tiempo mientras la persona da señales: entra, escribe, da likes o regala. Por eso es aproximado, y quien solo mira sin tocar nada suma menos.'),
      fld('Si alguien no hace nada, sigue contando durante', sel(c, 'callado', [['5', '5 minutos'], ['10', '10 minutos'], ['20', '20 minutos'], ['30', '30 minutos'], ['60', '1 hora']])),
      el('p', { class: 'muted small' }, 'Tu propia cuenta y las personas de «Probar» no salen en la lista.'));
  }
  LTX.onView.fidelidad = safe(async () => { if (!FX) await loadFX(); pinta(); lado(); });
  setInterval(() => { if (!document.hidden && $('#view-fidelidad')?.classList.contains('active') && !document.querySelector('dialog[open]')) trae().catch(() => {}); }, 20000);
})();
