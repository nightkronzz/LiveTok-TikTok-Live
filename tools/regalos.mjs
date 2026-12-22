// Actualiza recursos/gifts-catalog.json, la copia del catálogo de regalos de TikTok que va dentro de la app.
// Uso: node tools/regalos.mjs
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

async function fetchLang(lang) {
  const qs = new URLSearchParams({
    aid: '1988', app_language: lang, app_name: 'tiktok_web', browser_language: lang, browser_name: 'Mozilla',
    browser_platform: 'Win32', device_platform: 'web_pc', webcast_language: lang
  });
  const r = await fetch('https://webcast.tiktok.com/webcast/gift/list/?' + qs, {
    headers: { 'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36' },
    signal: AbortSignal.timeout(20000)
  });
  if (!r.ok) throw new Error('HTTP ' + r.status);
  const gifts = (await r.json())?.data?.gifts;
  if (!Array.isArray(gifts) || !gifts.length) throw new Error('TikTok no devolvió regalos');
  return gifts;
}

const pic = g => g.image?.url_list?.[0] || g.icon?.url_list?.[0] || '';

/** Descarga el catálogo actual de TikTok (español + inglés) y lo normaliza. */
async function fetchCatalog() {
  const [es, en] = await Promise.all([fetchLang('es'), fetchLang('en').catch(() => [])]);
  const enName = new Map(en.map(g => [g.id, g.name]));
  return es
    .filter(g => g.name && g.diamond_count > 0)
    .map(g => ({ id: g.id, name: g.name.trim(), en: (enName.get(g.id) || '').trim(), coins: g.diamond_count, image: pic(g), combo: !!g.combo || g.type === 1 }))
    .sort((a, b) => a.coins - b.coins || a.name.localeCompare(b.name, 'es'));
}

const gifts = await fetchCatalog();
fs.writeFileSync(path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'recursos', 'gifts-catalog.json'), JSON.stringify({ updated: Date.now(), gifts }));
console.log(`${gifts.length} regalos`);
