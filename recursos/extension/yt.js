// LiveTok · Música de YouTube. Creado por Nightkronz · TikTok @nightkronzz
// Dentro de la pestaña de la música: lee los resultados o vigila el video que suena. En las demás pestañas no hace nada.
(async () => {
  const di = (m) => chrome.runtime.sendMessage(m).catch(() => null);
  const r = await di({ t: 'listo', ruta: location.pathname, v: new URLSearchParams(location.search).get('v') });
  if (r?.haz === 'busca') {
    let datos = null; for (const s of document.scripts) { const m = /var ytInitialData = (\{.*\});?\s*$/s.exec(s.textContent); if (m) { try { datos = JSON.parse(m[1]); } catch { /* otra forma */ } } }
    di({ t: 'elegidas', ids: elige(candidatos(datos), r.que) });
  }
  if (r?.haz === 'mira') mira(r.video, r.max, r.quieta);

  function mira(video, max, quieta) {
    const caja = () => document.querySelector('#movie_player'), v = () => document.querySelector('#movie_player video');
    const desde = Date.now(); let sono = false, listo = false, parado = false, clic = false, viva = desde;
    const cierra = (m) => { if (!listo) { listo = true; clearInterval(reloj); di(m); } };
    const mirada = () => {
      if (listo) return;
      const x = v(), c = caja()?.classList;
      // Pusiste otro video en esta pestaña: se deja como está.
      if (new URLSearchParams(location.search).get('v') !== video) return cierra({ t: 'fin', otra: true });
      if (!sono && (document.querySelector('ytd-watch-flexy[player-unavailable]') || c?.contains('unplayable'))) return cierra({ t: 'falla', motivo: 'ese video no se puede ver' });
      if (!x) return;
      const anuncio = !!(c?.contains('ad-showing') || c?.contains('ad-interrupting'));
      // Se pulsó «Pausa» mientras cargaba o durante el anuncio: LiveTok sabe que sigue aquí y no pasa a otra.
      if (!sono && (anuncio || quieta) && Date.now() - viva > 15000) { viva = Date.now(); di({ t: 'viva', anuncio }); }
      if (quieta) { if (!x.paused) x.pause(); return; }
      if (!sono && x.paused && !x.ended && x.currentTime < 0.1 && Date.now() - desde > 5000) {
        // El navegador no deja sonar nada hasta que se hace clic en la página.
        x.play().catch((e) => { if (e.name === 'NotAllowedError' && !clic) { clic = true; di({ t: 'clic' }); } });
        return;
      }
      // Los anuncios se ven enteros, como siempre.
      if (anuncio) return;
      if (!sono) {
        if (!x.paused && x.currentTime > 0.2) {
          if (!Number.isFinite(x.duration)) return cierra({ t: 'falla', motivo: 'es un directo' });
          if (max && x.duration > max + 5) return cierra({ t: 'falla', motivo: 'dura demasiado' });
          sono = true;
          di({ t: 'suena', datos: { video, secs: Math.round(x.duration), title: document.querySelector('meta[name="title"]')?.content || document.title.replace(/ - YouTube$/, ''), channel: document.querySelector('ytd-watch-metadata ytd-channel-name a')?.textContent?.trim() || '' } });
        }
        return;
      }
      if (x.ended || c?.contains('ended-mode')) return cierra({ t: 'fin' });
      if (x.paused !== parado) { parado = x.paused; di({ t: 'pausada', on: parado }); }
    };
    const reloj = setInterval(mirada, 500);
    for (const e of ['ended', 'playing', 'pause']) document.addEventListener(e, mirada, true);
    chrome.runtime.onMessage.addListener((m) => { if (m.t !== 'pausa') return; const x = v(); quieta = m.on && !sono; if (m.on) x?.pause(); else x?.play().catch(() => {}); });
  }
})();
