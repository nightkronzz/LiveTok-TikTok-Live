// LiveTok · Música de YouTube. Creado por Nightkronz · TikTok @nightkronzz
// Habla con LiveTok (solo en este PC) y lleva una pestaña de YouTube: busca la canción que toca, la pone y avisa cuando acaba.
const PUERTO = __PUERTO__;
const YT = 'https://www.youtube.com/';
let ws = null, E = null, otra = false;

// Chrome apaga este archivo cuando no hace nada: lo que hay que recordar se guarda en la sesión del navegador.
const estado = async () => E ||= (await chrome.storage.session.get('e')).e || { tab: 0, key: '', paso: '' };
const guarda = async (x) => { Object.assign(await estado(), x); await chrome.storage.session.set({ e: E }); };
const di = (m) => { if (ws?.readyState === 1) ws.send(JSON.stringify(m)); };

function conecta() {
  if (ws && ws.readyState < 2) return;
  const s = ws = new WebSocket(`ws://127.0.0.1:${PUERTO}/ws?role=musica`);
  s.onopen = async () => { di({ op: 'hola', version: chrome.runtime.getManifest().version, key: (await estado()).key }); chrome.action.setBadgeText({ text: '' }); };
  s.onmessage = (m) => recibe(JSON.parse(m.data)).catch((e) => console.warn('LiveTok:', e));
  s.onclose = () => { if (ws === s) ws = null; if (!otra) setTimeout(conecta, 4000); otra = false; };
}
chrome.alarms.create('conecta', { periodInMinutes: 0.5 });
chrome.alarms.onAlarm.addListener(conecta);
chrome.runtime.onStartup.addListener(conecta);
chrome.runtime.onInstalled.addListener(conecta);
conecta();

/** Lleva la pestaña de la música a una dirección; si no hay, la abre. */
async function va(url) {
  const { tab } = await estado();
  if (tab) { try { await chrome.tabs.update(tab, { url }); return; } catch { /* ya no existe */ } }
  let t; try { t = await chrome.tabs.create({ url, active: true }); } catch { t = (await chrome.windows.create({ url })).tabs[0]; }
  await guarda({ tab: t.id });
}
async function recibe(m) {
  const e = await estado();
  if (m.kind === 'pon') {
    await guarda({ key: m.key, que: m, lista: m.video ? [m.video] : [], paso: m.video ? 'mira' : 'busca', suya: false, quieta: false });
    if (m.video) return pon();
    // Solo videos (sp), con lo que se pidió: la misma página que verías al buscarlo tú.
    await va(`${YT}results?search_query=${encodeURIComponent(m.q)}&sp=EgIQAQ%253D%253D`); vigila(m.key, 'busca');
  } else if (m.kind === 'otra') {
    otra = true; // ya hay otro navegador poniendo la música: se vuelve a probar cada medio minuto
  } else if (m.kind === 'para') {
    const { tab, suya } = e; await guarda({ key: '', paso: '' });
    if (tab && !suya && !m.seguir) { try { const t = await chrome.tabs.get(tab); if (/\/(watch|results)/.test(t.url || '')) await chrome.tabs.update(tab, { url: YT }); } catch { /* cerrada */ } }
  } else if (m.kind === 'pausa') {
    await guarda({ quieta: !!m.on }); // por si la página aún se está abriendo
    if (e.tab) chrome.tabs.sendMessage(e.tab, { t: 'pausa', on: m.on }).catch(() => {});
  } else if (m.kind === 'recarga') {
    // LiveTok trae otra versión y ya la dejó en la carpeta: se recarga una sola vez por versión.
    const { hecha } = await chrome.storage.local.get('hecha'); if (hecha === m.version) return di({ op: 'hola', version: chrome.runtime.getManifest().version, key: e.key, igual: true });
    await chrome.storage.local.set({ hecha: m.version }); chrome.runtime.reload();
  }
}
async function pon() {
  const e = await estado(); const v = e.lista[0];
  if (!v) { di({ op: 'falla', key: e.key, motivo: 'no salió ningún video que valga' }); return; }
  await guarda({ paso: 'mira', video: v }); await va(`${YT}watch?v=${v}`); vigila(e.key, 'mira', v);
}
/** Si en 30 s no pasa nada: o YouTube pide algo (aceptar condiciones, demostrar que no eres un robot) o el video no va. */
function vigila(key, paso, video) {
  setTimeout(async () => {
    const e = await estado(); if (e.key !== key || e.paso !== paso || (video && e.video !== video)) return;
    let url = ''; try { url = (await chrome.tabs.get(e.tab)).url || ''; } catch { return; }
    if (!url.startsWith(YT)) di({ op: 'clic', key }); else if (paso === 'busca') di({ op: 'falla', key, motivo: 'YouTube no mostró resultados' });
  }, 30000);
}

chrome.runtime.onMessage.addListener((m, de, responde) => {
  (async () => {
    const e = await estado();
    if (m.t === 'popup') return responde({ conectado: ws?.readyState === 1, tab: e.tab });
    if (m.t === 'abre') { await va(YT); const t = await chrome.tabs.get((await estado()).tab); chrome.tabs.update(t.id, { active: true }); return responde({}); }
    if (!de.tab || de.tab.id !== e.tab || !e.key) return responde(null);
    if (m.t === 'listo') return responde(m.ruta === '/results' && e.paso === 'busca' ? { haz: 'busca', que: e.que } : m.ruta === '/watch' && m.v === e.video && e.paso !== 'busca' ? { haz: 'mira', video: e.video, max: e.que.max, quieta: !!e.quieta } : null);
    responde({});
    if (m.t === 'elegidas') { await guarda({ lista: m.ids }); return pon(); }
    if (m.t === 'suena') { await guarda({ paso: 'suena' }); return di({ ...m.datos, op: 'suena', key: e.key }); }
    if (m.t === 'fin') { await guarda({ suya: !!m.otra }); return di({ op: 'fin', key: e.key }); }
    if (m.t === 'falla') { const lista = e.lista.slice(1); await guarda({ lista }); return lista.length ? pon() : di({ op: 'falla', key: e.key, motivo: m.motivo }); }
    if (m.t === 'viva') return di({ op: 'viva', key: e.key, anuncio: m.anuncio });
    if (m.t === 'clic') return di({ op: 'clic', key: e.key });
    if (m.t === 'pausada') return di({ op: 'pausada', key: e.key, on: m.on });
  })();
  return true;
});
chrome.tabs.onRemoved.addListener(async (id) => { const e = await estado(); if (id !== e.tab) return; const sonaba = e.key; await guarda({ tab: 0, key: '', paso: '' }); if (sonaba) di({ op: 'cerrada' }); });
