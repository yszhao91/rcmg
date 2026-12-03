// 真实浏览器核对 Vue 文档组件与同一 WASM；运行工具路径由调用者显式提供。
import { createServer } from 'node:http';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, extname, sep } from 'node:path';
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import { here } from '../paths.mjs';

const args = {};
for (let i = 2; i < process.argv.length; i += 2) args[process.argv[i].replace(/^--/, '')] = process.argv[i + 1];
for (const key of ['playwright', 'browser', 'evidence']) if (!args[key]) throw new Error(`必须提供 --${key}`);
const output = resolve(args.evidence);
await mkdir(output, { recursive: true });
const directory = resolve(here, 'dist');
const requestFailures = [];
const mime = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json',
  '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' };
const server = createServer(async (request, response) => {
  try {
    let path = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
    if (!path.startsWith('/rcmg/')) { response.writeHead(404).end(); return; }
    path = path.slice('/rcmg/'.length) || 'index.html';
    const file = resolve(directory, path);
    if (!file.startsWith(directory + sep)) { response.writeHead(403).end(); return; }
    const content = await readFile(file);
    response.writeHead(200, { 'Content-Type': mime[extname(file)] || 'application/octet-stream' });
    response.end(content);
  } catch (error) { requestFailures.push({ path: request.url, error: String(error) }); response.writeHead(404).end(); }
});
await new Promise(accept => server.listen(0, '127.0.0.1', accept));
const url = `http://127.0.0.1:${server.address().port}/rcmg/`;
const { chromium } = createRequire(import.meta.url)(resolve(args.playwright));
const browser = await chromium.launch({ executablePath: resolve(args.browser), headless: true });
const page = await browser.newPage({ viewport: { width: 1400, height: 1000 } });
const report = { url, framework: 'vitepress@1.6.4', runtime: 'real_browser_wasm', status: 'running', cases: [], errors: [],
  request_failures: requestFailures,
  limitations: ['仅本机 Chrome；不代表公网或全部算法覆盖', '输入非法/预算负控使用页面错误状态，不吞正常错误'] };
report.artifacts = [];
for (const path of ['index.html', 'labs.html', 'catalog.html', 'docs/examples/catalog.json',
  'demos/pkg/rcmg_ffi.js', 'demos/pkg/rcmg_ffi_bg.wasm', 'build.json']) {
  const bytes = await readFile(resolve(directory, path));
  report.artifacts.push({ path, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') });
}
page.on('pageerror', error => report.errors.push(String(error)));
page.on('console', message => { if (message.type() === 'error') report.errors.push({ message: message.text(), location: message.location() }); });
page.on('response', response => { if (response.status() >= 400) report.errors.push(`${response.status()} ${response.url()}`); });

async function run(name, work) {
  const item = { name, status: 'running' }; report.cases.push(item);
  try { await work(item); item.status = 'passed'; }
  catch (error) { item.status = 'failed'; item.error = String(error.stack || error); throw error; }
}
async function pixels(lab) {
  const bytes = await lab.locator('canvas').screenshot();
  return createHash('sha256').update(bytes).digest('hex');
}
async function returned(lab) { await lab.locator('.rcmg-status').waitFor(); await page.waitForFunction(id =>
  document.querySelector(`[data-lab="${id}"]`)?.dataset.state === 'returned', await lab.getAttribute('data-lab')); }
try {
  await run('渲染原 Markdown、导航和Rustdoc子路径', async item => {
    assert.equal((await page.goto(url)).status(), 200);
    await page.getByRole('heading', { name: /RCMG — Rust Core Math/ }).waitFor();
    const api = page.getByRole('link', { name: 'Rust API', exact: true }).first();
    item.api_href = await api.getAttribute('href');
    assert.equal(item.api_href, '/rcmg/api/rcmg/index.html');
    assert.equal((await page.request.get(url + 'api/rcmg/index.html')).status(), 200);
  });
  await run('六类 Vue 实验真实 WASM 首次计算及各预设', async item => {
    await page.goto(url + 'labs.html');
    const ids = ['segments', 'polygons', 'transform', 'bezier', 'bvh', 'roots'];
    item.labs = [];
    for (const id of ids) {
      const lab = page.locator(`[data-lab="${id}"]`);
      await returned(lab);
      const record = { id, presets: [], first: JSON.parse(await lab.locator('.rcmg-result').textContent()) };
      for (const button of await lab.locator('.rcmg-actions button[type=button]').all()) {
        await button.click(); await returned(lab);
        record.presets.push({ name: await button.textContent(), image_sha256: await pixels(lab),
          result: JSON.parse(await lab.locator('.rcmg-result').textContent()) });
      }
      assert.ok(new Set(record.presets.map(p => p.image_sha256)).size > 1, `${id} 预设没有改变 Canvas 图像`);
      item.labs.push(record);
    }
    assert.deepEqual(item.labs.map(x => x.id), ids);
    const first = Object.fromEntries(item.labs.map(lab => [lab.id, lab.first.output]));
    assert.ok(first.segments[8] <= 4 && first.segments[9] >= 4);
    assert.equal(first.polygons.length, 6);
    assert.deepEqual(first.transform, [1, 0, 0, 1, 3, 0, 0, 1, 3, 2, 0, 1, 1, 2, 0, 1]);
    assert.deepEqual(first.bezier.slice(0, 3), [0, 0, 0]);
    assert.deepEqual(first.bezier.slice(-3), [4, 0, 0]);
    assert.equal(first.roots.roots[1], 3);
  });
  await run('编辑矩阵改变真实输出；预算拒绝后可恢复', async item => {
    const matrix = page.locator('[data-lab=transform]');
    const input = JSON.parse(await matrix.locator('textarea').inputValue());
    const previous = JSON.parse(await matrix.locator('.rcmg-result').textContent()).output;
    input.matrix[12] += 9;
    await matrix.locator('textarea').fill(JSON.stringify(input));
    await matrix.getByRole('button', { name: '运行 WASM', exact: true }).click(); await returned(matrix);
    item.changed = JSON.parse(await matrix.locator('.rcmg-result').textContent()).output;
    assert.notDeepEqual(item.changed, previous);
    const polygon = page.locator('[data-lab=polygons]');
    const original = await polygon.locator('textarea').inputValue();
    const rejected = JSON.parse(original); rejected.budget = 0;
    await polygon.locator('textarea').fill(JSON.stringify(rejected));
    await polygon.getByRole('button', { name: '运行 WASM', exact: true }).click();
    assert.equal(await polygon.getAttribute('data-state'), 'error');
    item.expected_rejection = await polygon.locator('.rcmg-result').textContent();
    await polygon.locator('textarea').fill(original);
    await polygon.getByRole('button', { name: '运行 WASM', exact: true }).click(); await returned(polygon);
  });
  await run('目录原JSON、筛选与实验链接', async item => {
    await page.goto(url + 'catalog.html');
    await page.locator('[data-example]').first().waitFor();
    item.entries = await page.locator('[data-example]').count();
    item.modules = await page.locator('[data-module]').count();
    assert.equal(item.modules, 27);
    const search = page.getByRole('searchbox');
    await search.fill('web-transform');
    await page.waitForFunction(() => document.querySelectorAll('[data-example]').length === 1);
    assert.equal(await page.locator('[data-example]').getAttribute('data-example'), 'web-transform');
    assert.equal(await page.getByRole('link', { name: '操作实验' }).getAttribute('href'), '/rcmg/labs.html#transform');
    await search.fill('');
  });
  await run('390px响应布局与键盘焦点', async item => {
    await page.setViewportSize({ width: 390, height: 844 }); await page.goto(url + 'labs.html');
    await returned(page.locator('[data-lab=segments]'));
    item.dimensions = await page.evaluate(() => ({ viewport: innerWidth, content: document.documentElement.scrollWidth }));
    assert.ok(item.dimensions.content <= item.dimensions.viewport + 1);
    await page.keyboard.press('Tab');
    item.focus = await page.evaluate(() => document.activeElement.tagName);
    assert.notEqual(item.focus, 'BODY');
    await page.screenshot({ path: resolve(output, 'labs-mobile.png'), fullPage: true });
  });
  assert.deepEqual(report.errors, []); report.status = 'passed';
} catch (error) { report.status = 'failed'; report.error = String(error.stack || error); process.exitCode = 1; }
finally {
  await writeFile(resolve(output, 'browser.json'), JSON.stringify(report, null, 2) + '\n', 'utf8');
  await browser.close(); await new Promise(accept => server.close(accept));
  console.log(JSON.stringify({ status: report.status, cases: report.cases.map(x => [x.name, x.status]), errors: report.errors }));
}
