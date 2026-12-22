// Junta roblox/src en un archivo que Roblox Studio abre con doble clic: roblox/dist/LiveTok-Mundo.rbxlx
// Uso: node roblox/construir.mjs [--prueba http://localhost:PUERTO]
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const SRC = path.join(AQUI, 'src');
const i = process.argv.indexOf('--prueba');
const prueba = i > 0 ? process.argv[i + 1] : '';
const OUT = path.join(AQUI, 'dist', prueba ? 'LiveTok-Mundo-PRUEBA.rbxlx' : 'LiveTok-Mundo.rbxlx');

let ref = 0;
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const prop = {
  s: (n, v) => `<string name="${n}">${esc(v)}</string>`, b: (n, v) => `<bool name="${n}">${v}</bool>`, f: (n, v) => `<float name="${n}">${v}</float>`,
  i: (n, v) => `<int name="${n}">${v}</int>`, t: (n, v) => `<token name="${n}">${v}</token>`, c: (n, r, g, b) => `<Color3 name="${n}"><R>${r}</R><G>${g}</G><B>${b}</B></Color3>`,
};
const item = (cls, props, kids = []) => `<Item class="${cls}" referent="RBX${++ref}"><Properties>${props.join('')}</Properties>${kids.join('')}</Item>`;
function script(file) {
  const base = path.basename(file), code = fs.readFileSync(file, 'utf8');
  if (code.includes(']]>')) throw new Error(`${base}: no puede contener ]]>`);
  const [cls, name] = base.endsWith('.server.luau') ? ['Script', base.slice(0, -12)] : base.endsWith('.client.luau') ? ['LocalScript', base.slice(0, -12)] : ['ModuleScript', base.slice(0, -5)];
  return item(cls, [prop.s('Name', name), `<ProtectedString name="Source"><![CDATA[${code}]]></ProtectedString>`]);
}
function tree(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name)).map(e => {
    const f = path.join(dir, e.name);
    return e.isDirectory() ? item(e.name === 'StarterPlayerScripts' ? 'StarterPlayerScripts' : 'Folder', [prop.s('Name', e.name)], [...tree(f), ...(e.name === 'LiveTok' ? [mallas(), centros()] : [])]) : script(f);
  });
}
// Atributos de Roblox (binario): nº de atributos, nombre, tipo 0x02 = texto, valor.
function attrs(o) {
  const u32 = n => { const b = Buffer.alloc(4); b.writeUInt32LE(n); return b; };
  const str = s => { const b = Buffer.from(s, 'utf8'); return Buffer.concat([u32(b.length), b]); };
  const k = Object.entries(o);
  return `<BinaryString name="AttributesSerialize">${Buffer.concat([u32(k.length), ...k.flatMap(([a, v]) => [str(a), Buffer.from([2]), str(v)])]).toString('base64')}</BinaryString>`;
}

// Modelos propios: una MeshPart de plantilla por modelo y el módulo con el desfase de su centro.
const MODELOS = JSON.parse(fs.readFileSync(path.join(AQUI, 'modelos.json'), 'utf8'));
const vec = (n, [x, y, z]) => `<Vector3 name="${n}"><X>${x}</X><Y>${y}</Y><Z>${z}</Z></Vector3>`;
const mallas = () => item('Folder', [prop.s('Name', 'Mallas')], Object.entries(MODELOS).map(([n, m]) => item('MeshPart', [prop.s('Name', n), `<Content name="MeshId"><url>rbxassetid://${m.id}</url></Content>`, vec('InitialSize', m.size), vec('size', m.size), prop.b('Anchored', true), prop.b('CanCollide', false), prop.b('CanTouch', false), prop.b('CanQuery', false), prop.b('CastShadow', false), prop.t('Material', 272), prop.t('CollisionFidelity', 2), '<Color3uint8 name="Color3uint8">4294967295</Color3uint8>'])));
const centros = () => item('ModuleScript', [prop.s('Name', 'Centros'), `<ProtectedString name="Source"><![CDATA[return {\n${Object.entries(MODELOS).map(([n, m]) => `\t${n} = Vector3.new(${m.centro.join(', ')}),`).join('\n')}\n}]]></ProtectedString>`]);

const xml = `<roblox xmlns:xmime="http://www.w3.org/2005/05/xmlmime" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" version="4">
${[
  item('Workspace', [prop.s('Name', 'Workspace'), prop.b('StreamingEnabled', false), prop.f('FallenPartsDestroyHeight', -400), prop.f('Gravity', 196.2)]),
  item('Lighting', [prop.s('Name', 'Lighting'), prop.s('TimeOfDay', '14:00:00'), prop.f('Brightness', 2.6), prop.b('GlobalShadows', true), prop.c('OutdoorAmbient', 0.55, 0.52, 0.62)],
    [item('Atmosphere', [prop.s('Name', 'Atmosfera'), prop.f('Density', 0.3), prop.f('Haze', 1.2), prop.f('Glare', 0.2), prop.c('Color', 0.78, 0.86, 1), prop.c('Decay', 0.6, 0.72, 0.95)]),
      item('BloomEffect', [prop.s('Name', 'Brillo'), prop.f('Intensity', 0.55), prop.f('Size', 26), prop.f('Threshold', 1.6)]),
      item('SunRaysEffect', [prop.s('Name', 'Rayos'), prop.f('Intensity', 0.06), prop.f('Spread', 0.7)]),
      item('ColorCorrectionEffect', [prop.s('Name', 'Color'), prop.f('Saturation', 0.16), prop.f('Contrast', 0.08)])]),
  item('ReplicatedStorage', [prop.s('Name', 'ReplicatedStorage')], tree(path.join(SRC, 'ReplicatedStorage'))),
  item('ServerScriptService', [prop.s('Name', 'ServerScriptService'), ...(prueba ? [attrs({ PuentePrueba: prueba })] : [])], tree(path.join(SRC, 'ServerScriptService'))),
  item('StarterPlayer', [prop.s('Name', 'StarterPlayer'), prop.b('CharacterUseJumpPower', false), prop.f('CharacterJumpHeight', 7.2), prop.f('CharacterWalkSpeed', 16), prop.t('DevCameraOcclusionMode', 1)], tree(path.join(SRC, 'StarterPlayer'))),
  item('TextChatService', [prop.s('Name', 'TextChatService'), prop.t('ChatVersion', 1)]),
  item('HttpService', [prop.s('Name', 'HttpService'), prop.b('HttpEnabled', true)]),
].join('\n')}
</roblox>
`;
fs.mkdirSync(path.dirname(OUT), { recursive: true });
fs.writeFileSync(OUT, xml);
console.log(`${OUT} · ${(xml.length / 1024).toFixed(0)} KB · ${ref} objetos`);
