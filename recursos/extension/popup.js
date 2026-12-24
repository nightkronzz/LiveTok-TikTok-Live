// LiveTok · Música de YouTube. Creado por Nightkronz · TikTok @nightkronzz
chrome.runtime.sendMessage({ t: 'popup' }).then((r) => { const e = document.getElementById('e'); e.textContent = r?.conectado ? 'Conectada con LiveTok. Las canciones del chat sonarán en su pestaña.' : 'No encuentra LiveTok: ábrelo en este PC.'; e.className = r?.conectado ? 'bien' : ''; });
document.getElementById('b').onclick = () => chrome.runtime.sendMessage({ t: 'abre' }).then(() => window.close());
