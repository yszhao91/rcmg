// 独立示例消费者的 JS/WASM 成对校验；不改变正式 FFI 包的覆盖合同。
import { readFile, stat, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { createHash } from 'node:crypto';
import { regularFile } from './paths.mjs';
export async function showcaseFiles(root) {
  const names = ['rcmg_showcase.js', 'rcmg_showcase_bg.wasm', 'rcmg_showcase.d.ts', 'rcmg_showcase_bg.wasm.d.ts'];
  const files = [];
  const wasm = await readFile(await regularFile(root, names[1]));
  if (!WebAssembly.validate(wasm)) throw new Error('Invalid showcase WebAssembly');
  const exports = new Set(WebAssembly.Module.exports(new WebAssembly.Module(wasm)).map(item => item.name));
  const js = await readFile(await regularFile(root, names[0]), 'utf8');
  for (const name of ['runExample', 'capabilityCatalog', 'structureCatalog']) {
    if (!exports.has(name) || !js.includes(`function ${name}(`)) throw new Error(`Showcase binding mismatch: ${name}`);
  }
  for (const name of names) {
    const source = await regularFile(root, name), content = await readFile(source);
    files.push({ source, path: `demos/showcase/${name}`, bytes: (await stat(source)).size,
      sha256: createHash('sha256').update(content).digest('hex') });
  }
  const notices = JSON.parse(await readFile(await regularFile(root, 'licenses/registry-licenses.json'), 'utf8'));
  if (notices.package !== 'rcmg-showcase' || notices.unresolved.length) throw new Error('Missing showcase dependency notices');
  async function walk(folder) {
    for (const item of await readdir(resolve(root, folder), { withFileTypes: true })) {
      if (item.isSymbolicLink()) throw new Error('Showcase notice link is not allowed');
      const name = `${folder}/${item.name}`;
      if (item.isDirectory()) await walk(name);
      else if (item.isFile()) {
        const source = await regularFile(root, name), content = await readFile(source);
        files.push({ source, path: `demos/showcase/${name}`, bytes: content.length,
          sha256: createHash('sha256').update(content).digest('hex') });
      }
    }
  }
  await walk('licenses');
  return files;
}
