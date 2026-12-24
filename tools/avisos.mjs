// Crea THIRD-PARTY-NOTICES.md con las licencias de los componentes de terceros que van dentro de LiveTok.
// Uso: node tools/avisos.mjs
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '../rust');
const SALIDA = path.resolve(HERE, '../THIRD-PARTY-NOTICES.md');
const meta = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--filter-platform', 'x86_64-pc-windows-msvc'], { cwd: ROOT, maxBuffer: 1 << 28 }).toString());
// Solo dependencias normales que acaban en el ejecutable (no las de compilación ni de pruebas).
const byId = new Map(meta.packages.map(p => [p.id, p]));
const nodes = new Map(meta.resolve.nodes.map(n => [n.id, n]));
const keep = new Set(), stack = [meta.resolve.root];
while (stack.length) {
  const id = stack.pop(); if (keep.has(id)) continue; keep.add(id);
  for (const d of nodes.get(id)?.deps || []) if (d.dep_kinds.some(k => k.kind === null)) stack.push(d.pkg);
}
keep.delete(meta.resolve.root);
const texts = new Map(); // hash → { text, crates: [] }
const noText = [];
for (const id of [...keep].sort()) {
  const p = byId.get(id);
  const dir = path.dirname(p.manifest_path);
  const files = fs.readdirSync(dir).filter(f => /^(licen[cs]e|copying|notice)/i.test(f) && fs.statSync(path.join(dir, f)).isFile()).sort();
  const label = `${p.name} ${p.version}` + (p.license ? ` (${p.license})` : '');
  if (!files.length) { noText.push(label); continue; }
  for (const f of files) {
    const text = fs.readFileSync(path.join(dir, f), 'utf8').trim();
    const h = crypto.createHash('sha1').update(text).digest('hex');
    if (!texts.has(h)) texts.set(h, { text, crates: [] });
    texts.get(h).crates.push(label);
  }
}
let md = `# Avisos de terceros · Third-party notices\n\nLiveTok © 2026 Nightkronz se publica con la licencia GNU AGPL 3.0 (ver LICENSE) y los créditos obligatorios de CREDITOS.md. Incluye estos componentes de otras personas, cada uno con su licencia.\n\n`;
md += `## TikTok-Live-Connector\n© zerodytrash y colaboradores · https://github.com/zerodytrash/TikTok-Live-Connector · AGPL-3.0 con permisos adicionales.\n\nLa conexión con TikTok LIVE (\`rust/src/tiktok.rs\`) está adaptada de la versión 2.6: se pasó de TypeScript a Rust en 2026 y se cambió para LiveTok. Los números de campo de \`rust/proto/webcast.proto\` salen de tiktok-live-proto, del mismo proyecto y con la misma licencia. El texto de la AGPL está en LICENSE.\n\n`;
md += `## Fabric API\n© FabricMC · https://github.com/FabricMC/fabric · Apache License 2.0. Va sin cambios dentro del mod de Minecraft, con su licencia.\n\n`;
md += `## Fuente Outfit\nOutfit © The Outfit Project Authors. SIL Open Font License 1.1: el texto está en public/fonts/OFL-Outfit.txt.\n\n`;
md += `## Microsoft Edge WebView2\nLiveTok usa el componente WebView2 que ya trae Windows (o que el instalador descarga de Microsoft); no se redistribuye.\n\n`;
md += `## Componentes de Rust (${keep.size} paquetes)\n\n`;
for (const { text, crates } of [...texts.values()].sort((a, b) => b.crates.length - a.crates.length)) {
  md += `### ${crates.slice(0, 6).join(', ')}${crates.length > 6 ? ` y ${crates.length - 6} más` : ''}\n\n<details><summary>Paquetes (${crates.length}) y texto de la licencia</summary>\n\n${crates.map(c => '- ' + c).join('\n')}\n\n\`\`\`\n${text}\n\`\`\`\n</details>\n\n`;
}
if (noText.length) md += `### Paquetes sin archivo de licencia propio (licencia indicada en su manifiesto)\n\n${noText.map(c => '- ' + c).join('\n')}\n`;
fs.writeFileSync(SALIDA, md.replace(/\r\n/g, '\n').trimEnd() + '\n');
console.log(`${keep.size} paquetes · ${texts.size} textos de licencia distintos · ${(md.length / 1024).toFixed(0)} KB`);
