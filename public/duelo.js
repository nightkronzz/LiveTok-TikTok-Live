// LiveTok · Chicas contra chicos: el botón que abre el juego, cómo ponerlo en el directo, las pruebas y los equipos.
// La partida la lleva rust/src/duelo.rs y el dibujo, overlay/duelo.html.
(() => {
  let st = null;
  const op = (x, ok) => safe(async () => { st = await api('POST', '/api/duelo', x); pinta(); if (ok) toast(ok, 'ok'); });
  const forma = f => safe(async () => { if (!FX) await loadFX(); FX.duelo.formato = f; if (st?.abierta) st = await api('POST', '/api/duelo', { op: 'abrir', formato: f }); else { await api('PUT', '/api/features', { duelo: FX.duelo }); st = { ...st, formato: f }; } pinta(); });
  const nombre = i => st?.equipos?.[i]?.name || (i ? 'CHICOS' : 'CHICAS');
  function pinta() {
    if (!st) return;
    const v = st.formato === 'v', b = $('#dlJuego'), clave = st.formato + st.abierta;
    if (b.dataset.k !== clave) { // La vista previa no se recarga por cada cambio.
      b.dataset.k = clave;
      b.replaceChildren(
        el('div', { class: 'row wrap dl-botones' },
          st.abierta ? el('button', { class: 'btn soft', onclick: op({ op: 'cerrar' }) }, 'Cerrar el juego') : el('button', { class: 'btn primary dl-abre', onclick: op({ op: 'abrir', formato: st.formato }) }, 'Abrir el juego'),
          el('div', { class: 'seg' }, ...[['h', 'Horizontal'], ['v', 'Vertical']].map(([f, t]) => el('button', { type: 'button', class: st.formato === f ? 'on' : '', 'aria-pressed': String(st.formato === f), onclick: forma(f) }, t)))),
        st.abierta ? el('div', { class: 'dl-abierto' }, el('b', {}, 'El juego está abierto'), el('span', { class: 'muted' }, 'Muévelo arrastrándolo. Al pasar el ratón salen sus botones; en la captura no se ven.'))
          : el('div', { class: 'dl-prev' + (v ? ' v' : '') }, el('iframe', { src: '/overlay/duelo.html?preview=1', title: 'Vista previa', tabindex: -1 })));
    }
    $('#dlPuntos').textContent = `${nombre(0)} ${st.puntos[0]} · ${st.puntos[1]} ${nombre(1)}`;
    $('#dlPrueba').replaceChildren(...[0, 1].map(eq => el('div', { class: 'dl-fila' }, el('b', { class: 'dl-eq e' + eq }, nombre(eq)),
      ...[['chat', 'Ánimo'], ['regalo', 'Regalo'], ['super', 'Súper'], ['borde', 'Al borde']].map(([q, t]) => el('button', { class: 'btn tiny soft', title: q === 'borde' ? 'Llega al borde y empieza la cuenta atrás' : '', onclick: op({ op: 'probar', eq, que: q }) }, t)))));
  }
  function captura() {
    const url = ovUrl('duelo.html'), v = st?.formato === 'v';
    $('#dlCaptura').replaceChildren(head('Ponlo en tu live'),
      el('p', { class: 'dl-paso' }, el('b', {}, 'TikTok LIVE Studio'), el('span', {}, 'Abre el juego y añade una captura de ventana. Elige «LiveTok - Chicas contra chicos».')),
      el('p', { class: 'dl-paso' }, el('b', {}, 'OBS'), el('span', {}, `Copia la URL y añádela como Navegador, a ${v ? '1080 × 1920' : '1920 × 1080'} y 60 FPS. Así no hace falta abrir la ventana.`)),
      el('div', { class: 'row wrap' }, ...botonesUrl(url)),
      el('p', { class: 'muted small' }, 'Usa solo una de las dos formas o el sonido saldrá doble. Si en OBS prefieres capturar la ventana y sale negra, cambia el método de captura a «Windows 10».'));
  }
  function equipos() {
    const d = FX.duelo, host = $('#dlEquipos'), form = el('div'), put = autoSave(form, 'duelo', d);
    form.append(el('div', { class: 'dl-equipos' }, ...d.equipos.map((t, i) => el('div', { class: 'dl-equipo e' + i },
      fld('Nombre', inp(t, 'name', { ph: i ? 'CHICOS' : 'CHICAS' })),
      fld('Regalo del equipo', giftField(t, 'gift', 'giftCoins', put)),
      fld('Regalo del súper golpe', giftField(t, 'super', 'superCoins', put)),
      fld('Palabras para animar', inp(t, 'palabras', { ph: i ? 'b, chicos' : 'g, chicas' }), 'Separadas por comas. La primera es la que se ve en pantalla.')))),
      row(sw(d, 'likes', 'Los likes también empujan'), sw(d, 'sonido', 'Sonido'), fld('Volumen', inp(d, 'volumen', { type: 'range', min: 0, max: 100 })), guardado()));
    host.replaceChildren(head('Equipos'), form);
  }
  async function carga() {
    if (!FX) await loadFX();
    st = await api('GET', '/api/duelo'); pinta(); captura(); equipos();
  }
  LTX.onView.duelo = safe(carga);
  LTX.onMsg.push(m => {
    if (!st) return;
    if (m.kind === 'duelov') { st.abierta = m.abierta; pinta(); }
    if (m.kind !== 'duelo') return;
    const cambia = m.puntos.join() !== st.puntos.join() || m.equipos; st.puntos = m.puntos; if (m.equipos) st.equipos = m.equipos;
    if (cambia && $('#view-duelo').classList.contains('active')) pinta();
  });
  $('#dlReinicia').onclick = op({ op: 'reiniciar' }, 'Marcador a cero');
})();
