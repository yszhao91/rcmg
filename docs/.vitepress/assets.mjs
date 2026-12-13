// 只接受资源阶段的真实 API、同一 WASM 包和许可；不读取旧站点首页/导航。
import { readdir, stat, readFile, mkdir, writeFile } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
import { createHash } from 'node:crypto';
import { regularFile } from './paths.mjs';

export const maxBytes = 512 * 1024 * 1024;
// 完整API/541条示例路由实测521MiB；整站另含SSR页面和清单，不能与原始资源混算。
export const maxSiteBytes = 576 * 1024 * 1024;
// 复用Cargo文档缓存时可能仍有已迁移Owner的旧页；发布不能重新暴露退役类型入口。
// 当前合法Owner是rcmg-traits（CHANGELOG），这里只过滤三个已核验的旧产物，不改源缓存。
const retiredAPI = new Set([
  'api/rcmg_calculus/autodiff/trait.DifferentiableScalar.html',
  'api/rcmg_calculus/autodiff/scalar/trait.DifferentiableScalar.html',
  'api/trait.impl/rcmg_calculus/autodiff/scalar/trait.DifferentiableScalar.js',
]);
export async function resourceFiles(root, packageRoot = null, apiRoot = null) {
  const required = ['licenses/LICENSE-MIT', 'licenses/LICENSE-APACHE', 'build.json',
    ...(!apiRoot ? ['api/rcmg/index.html'] : []),
    ...(!packageRoot ? ['demos/pkg/rcmg_ffi.js', 'demos/pkg/rcmg_ffi_bg.wasm'] : [])];
  for (const path of required) await regularFile(root, path);
  if (apiRoot) for (const name of ['rcmg/index.html','rcmg/all.html']) await regularFile(apiRoot,name);
  const packagePath = name => packageRoot ? regularFile(packageRoot, name) : regularFile(root, `demos/pkg/${name}`);
  // TS 演示是交付的一部分，不能等到网页构建后才发现声明缺失。
  for(const name of ['rcmg_ffi.d.ts','rcmg_ffi_bg.wasm.d.ts'])await packagePath(name);
  const wasm = await readFile(await packagePath('rcmg_ffi_bg.wasm'));
  if (!WebAssembly.validate(wasm)) throw new Error('缺少有效 WASM 产物');
  const wasmExports = new Set(WebAssembly.Module.exports(new WebAssembly.Module(wasm))
    .filter(entry => entry.kind === 'function').map(entry => entry.name));
  const binding = await readFile(await packagePath('rcmg_ffi.js'), 'utf8');
  const paired = new Map([
    ['demos/pkg/rcmg_ffi_bg.wasm', createHash('sha256').update(wasm).digest('hex')],
    ['demos/pkg/rcmg_ffi.js', createHash('sha256').update(binding).digest('hex')],
  ]);
  // 同一目录定义实际页面消费的正式导出，避免新增绑定后仍允许复用旧七接口包。
  const catalog=JSON.parse(await readFile(new URL('../examples/catalog.json',import.meta.url),'utf8'));
  const requiredAPIs=new Set(catalog.examples.flatMap(entry=>entry.javascript_exports||[]));
  for (const name of requiredAPIs) {
    if (!binding.includes(`function ${name}(`) || !wasmExports.has(name)) {
      throw new Error(`资源阶段的 JS/WASM 缺少 ${name}；不可使用旧包`);
    }
  }
  const build = JSON.parse(await readFile(resolve(root, 'build.json'), 'utf8'));
  if (build.repository !== 'rcmg') throw new Error('资源阶段不是 RCMG');
  const files = [];
  async function walk(relative, sourceRoot=root, prefix='') {
    for (const item of await readdir(resolve(sourceRoot, relative), { withFileTypes: true })) {
      const path = `${relative ? relative+'/' : ''}${item.name}`;
      if (item.isSymbolicLink()) throw new Error(`资源包含链接：${path}`);
      if (item.isDirectory()) await walk(path,sourceRoot,prefix);
      else if (item.isFile()) {
        if (retiredAPI.has(prefix+path)) continue;
        const source = await regularFile(sourceRoot, path);
        files.push({ source, path:prefix+path, bytes: (await stat(source)).size, sha256: paired.get(prefix+path) });
      }
    }
  }
  for (const folder of ['licenses', ...(!apiRoot ? ['api'] : []), ...(!packageRoot ? ['demos/pkg'] : [])]) await walk(folder);
  if(apiRoot) await walk('',apiRoot,'api/');
  if (packageRoot) for (const name of ['rcmg_ffi.js', 'rcmg_ffi_bg.wasm', 'rcmg_ffi.d.ts', 'rcmg_ffi_bg.wasm.d.ts']) {
    const source = await packagePath(name), path = `demos/pkg/${name}`;
    const content = await readFile(source);
    files.push({ source, path, bytes: content.length, sha256: paired.get(path) || createHash('sha256').update(content).digest('hex') });
  }
  const bytes = files.reduce((sum, file) => sum + file.bytes, 0);
  if (bytes > maxBytes) throw new Error(`资源超过 512 MiB：${bytes}`);
  return files;
}

export async function copyResources(files, output) {
  const records = [];
  for (const file of files) {
    const content = await readFile(file.source);
    if (content.length !== file.bytes) throw new Error(`资源在构建中变化：${file.path}`);
    const hash = createHash('sha256').update(content).digest('hex');
    if (file.sha256 && hash !== file.sha256) throw new Error(`已验证的 JS/WASM 包在构建中变化：${file.path}`);
    const target = resolve(output, file.path);
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, content);
    records.push({ path: file.path, bytes: content.length, sha256: hash });
  }
  return records;
}
