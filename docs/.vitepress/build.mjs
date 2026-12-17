// VitePress 构建与资源组合入口；不运行 Cargo、不发布、不借用外部工作树。
import { spawn } from 'node:child_process';
import { readFile, writeFile, mkdir, readdir, stat } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
import { docs, here, library, layoutPaths, generated } from './paths.mjs';
import { resourceFiles, copyResources, maxSiteBytes } from './assets.mjs';
import { npmNotices } from './npm_notices.mjs';
import { showcaseFiles } from './showcase_assets.mjs';

export function options(args) {
  const values = { layout: 'standalone' };
  for (let i = 0; i < args.length; i += 2) {
    const key = args[i];
    if (!['--layout', '--assets-root', '--showcase-root', '--ffi-root', '--api-root'].includes(key) || !args[i + 1] || args[i + 1].startsWith('--')) {
      throw new Error('用法：docs:build -- [--layout standalone|xor] --assets-root <资源阶段目录> --showcase-root <示例 WASM 包>');
    }
    values[key.slice(2)] = args[i + 1];
  }
  if (!values['assets-root']) throw new Error('必须显式提供 --assets-root，不能生成缺 API/WASM 的站点');
  return values;
}

async function main() {
  const args = options(process.argv.slice(2));
  await layoutPaths(args.layout);
  const root = resolve(library, args['assets-root']);
  const apiRoot = args['api-root'] ? resolve(library,args['api-root']) : null;
  await new Promise((accept, reject) => {
    const child = spawn(process.env.RCMG_DOCS_PYTHON || 'python', [resolve(library, 'tools/public_api_index.py'),
      '--source', resolve(apiRoot || resolve(root,'api'), 'rcmg/all.html'), '--output', resolve(generated, 'public_api.json'),
      '--catalog', resolve(docs, 'examples/catalog.json')], { stdio: 'inherit' });
    child.on('error', reject);
    child.on('exit', code => code === 0 ? accept() : reject(new Error(`Public API map failed: ${code}`)));
  });
  const ffiRoot = args['ffi-root'] ? resolve(library, args['ffi-root']) : null;
  const files = await resourceFiles(root, ffiRoot, apiRoot);
  const catalog = await readFile(resolve(docs, 'examples/catalog.json'));
  const needsShowcase = JSON.parse(catalog).examples.some(entry => entry.runtime?.kind === 'showcase');
  if (needsShowcase && !args['showcase-root']) throw new Error('新增示例必须提供真实的 --showcase-root');
  const showcaseRoot = args['showcase-root'] ? resolve(library, args['showcase-root']) : null;
  if (showcaseRoot) files.push(...await showcaseFiles(showcaseRoot));
  const output = resolve(here, 'dist');
  const command = resolve(docs, 'node_modules/vitepress/bin/vitepress.js');
  await new Promise((accept, reject) => {
    const child = spawn(process.execPath, [command, 'build', docs], { stdio: 'inherit',
      env: { ...process.env, RCMG_DOCS_LAYOUT: args.layout } });
    child.on('error', reject);
    child.on('exit', code => code === 0 ? accept() : reject(new Error(`VitePress 失败：${code}`)));
  });
  const artifacts = await copyResources(files, output);
  // 对照页须在真实发布目录，且使用这次验收的同源 Web 绑定。
  if (showcaseRoot) {
    const path='demos/sweep-comparison/index.html';
    const page=await readFile(resolve(output,path));
    if (!page.includes('../showcase/rcmg_showcase.js') || page.includes('const WASM_GZIP=')) {
      throw new Error('扫掠对照页未使用本站的 Showcase 资源');
    }
    artifacts.push({path,bytes:page.length,sha256:createHash('sha256').update(page).digest('hex')});
  }
  const dependencies = await npmNotices(docs, output);
  await mkdir(resolve(output, 'docs/examples'), { recursive: true });
  await writeFile(resolve(output, 'docs/examples/catalog.json'), catalog);
  const framework = JSON.parse(await readFile(resolve(docs, 'node_modules/vitepress/package.json'), 'utf8'));
  if (framework.version !== '1.6.4') throw new Error('VitePress 版本与发布合同不符');
  async function count(directory) {
    let bytes = 0;
    for (const item of await readdir(directory, { withFileTypes: true })) {
      const path = resolve(directory, item.name);
      bytes += item.isDirectory() ? await count(path) : (await stat(path)).size;
    }
    return bytes;
  }
  const bytes = await count(output);
  if (bytes > maxSiteBytes) throw new Error('站点资源超出预算');
  const report = { repository: 'rcmg', framework: `vitepress@${framework.version}`, base: '/rcmg/',
    runtime_status: 'not_verified_by_static_build', layout: args.layout, assets_root: root, api_root: apiRoot, ffi_root: ffiRoot, showcase_root: showcaseRoot,
    catalog_sha256: createHash('sha256').update(catalog).digest('hex'), artifacts,
    npm_packages: dependencies.length,
    npm_missing_root_notices: dependencies.filter(item => item.included_notices.length === 0).map(item => item.name) };
  const manifest = Buffer.from(JSON.stringify(report, null, 2) + '\n', 'utf8');
  const totalBytes = bytes + manifest.length;
  if (totalBytes > maxSiteBytes) throw new Error('站点及完整哈希清单超出预算');
  await writeFile(resolve(output, 'build.json'), manifest);
  await writeFile(resolve(output, '.nojekyll'), '');
  console.log(JSON.stringify({ output, resources: artifacts.length, bytes: totalBytes, runtime_status: report.runtime_status }));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(error => { console.error(error); process.exitCode = 1; });
}
