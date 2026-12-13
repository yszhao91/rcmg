import {checkLinearQuery} from './browser_linear_query.mjs';
import {launchEngine} from './browser_engine.mjs';
import {checkSelfQuery} from './browser_self_query.mjs';
import {checkPlanarQuery} from './browser_planar_query.mjs';
import {checkNativeDomain} from './browser_native_domain.mjs';
import {checkAnalyticOffset} from './browser_analytic_offset.mjs';
import {checkCurvePlane} from './browser_curve_plane.mjs';
import {checkCurveCertificates} from './browser_curve_certificates.mjs';
import {checkAngleAD} from './browser_atan2.mjs';
import {checkCubicOffset} from './browser_cubic_offset.mjs';
import {checkCurveEdit} from './browser_curve_edit.mjs';
import {checkMeasurements} from './browser_measurement.mjs';
import {checkTopologyValidation} from './browser_topology_validation.mjs';
import {checkCurveAD} from './browser_curve_ad.mjs';
import {checkSampleEstimates} from './browser_sample_estimates.mjs';
import {checkFixedQuadrature} from './browser_fixed_quadrature.mjs';
import {checkDisplacements} from './browser_displacement.mjs';
import {checkSampleDisplacement} from './browser_sample_displacement.mjs';
import {checkCurveOffsets} from './browser_curve_offset.mjs';
import {checkEuler} from './browser_euler.mjs';
import {checkGjk} from './browser_gjk.mjs';
import {checkRegistration} from './browser_registration.mjs';
import {checkExampleMenu} from './browser_menu.mjs';
import {checkSampling} from './browser_sampling.mjs';
import {checkBoolean} from './browser_boolean.mjs';
import {checkHousing} from './browser_housing.mjs';
import {checkRobotIK} from './browser_robot_ik.mjs';
import {checkNormal} from './browser_normal.mjs';
import {checkPlanarAPI} from './browser_planar_api.mjs';
import {checkPlanarOffset} from './browser_planar_offset.mjs';
import {checkDelaunay} from './browser_delaunay.mjs';
import {checkVoronoi} from './browser_voronoi.mjs';
import {checkPolylineFillet} from './browser_fillet.mjs';
import {checkInterface} from './browser_interface.mjs';
import {checkIndependent} from './browser_independent.mjs';
import {checkCylinderSeam} from './browser_seam.mjs';
import {checkHydrationNavigation} from './browser_hydration.mjs';
import {checkSobol} from './browser_sobol.mjs';
import {checkAdaptive} from './browser_adaptive.mjs';
import {checkClarity,checkDirectory} from './browser_clarity.mjs';
import {selectExample,openFilters,choosePreset,presetOptions} from './browser_select.mjs';
// 真实浏览器核对 Vue 文档组件与同一 WASM；运行工具路径由调用者显式提供。
import { createServer } from 'node:http';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, extname, sep } from 'node:path';
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { here } from '../paths.mjs';
import { checkShowcase,checkRecovery,checkRandomInputs } from './browser_showcase.mjs';
import { checkGeometry } from './browser_geometry.mjs';
import { checkPolygonMaterial } from './browser_polygon.mjs';
import { checkPolygonOffset } from './browser_offset.mjs';

const args = {};
for (let i = 2; i < process.argv.length; i += 2) args[process.argv[i].replace(/^--/, '')] = process.argv[i + 1];
// 公网传输预算独立于算法/交互预算；不能用慢速下载冒充算法耗时。
const httpTimeout = Number(args['http-timeout-ms'] || 120000);
if(!Number.isInteger(httpTimeout)||httpTimeout<1000||httpTimeout>600000)throw new Error('HTTP timeout outside [1000,600000] ms');
for (const key of ['playwright', 'evidence']) if (!args[key]) throw new Error(`必须提供 --${key}`);
if(!args.browser&&args.engine!=='firefox')throw new Error('Chromium验收必须显式提供 --browser');
const output = resolve(args.evidence);
await mkdir(output, { recursive: true });
await writeFile(resolve(output,'browser_engine.mjs'),await readFile(new URL('./browser_engine.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_gjk.mjs'),await readFile(new URL('./browser_gjk.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_topology_validation.mjs'),await readFile(new URL('./browser_topology_validation.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_curve_certificates.mjs'),await readFile(new URL('./browser_curve_certificates.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_curve_plane.mjs'),await readFile(new URL('./browser_curve_plane.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_native_domain.mjs'),await readFile(new URL('./browser_native_domain.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_atan2.mjs'),await readFile(new URL('./browser_atan2.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_cubic_offset.mjs'),await readFile(new URL('./browser_cubic_offset.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_curve_edit.mjs'),await readFile(new URL('./browser_curve_edit.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_curve_ad.mjs'),await readFile(new URL('./browser_curve_ad.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_registration.mjs'),await readFile(new URL('./browser_registration.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_menu.mjs'),await readFile(new URL('./browser_menu.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_sampling.mjs'),await readFile(new URL('./browser_sampling.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_boolean.mjs'),await readFile(new URL('./browser_boolean.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_housing.mjs'),await readFile(new URL('./browser_housing.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_robot_ik.mjs'),await readFile(new URL('./browser_robot_ik.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_normal.mjs'),await readFile(new URL('./browser_normal.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_fillet.mjs'),await readFile(new URL('./browser_fillet.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_curve_offset.mjs'),await readFile(new URL('./browser_curve_offset.mjs',import.meta.url)));
await writeFile(resolve(output,'runner.mjs'),await readFile(fileURLToPath(import.meta.url)));
await writeFile(resolve(output,'browser_showcase.mjs'),await readFile(new URL('./browser_showcase.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_geometry.mjs'),await readFile(new URL('./browser_geometry.mjs',import.meta.url)));
for(const file of ['browser_measurement.mjs','browser_sample_estimates.mjs','browser_fixed_quadrature.mjs','browser_displacement.mjs','browser_clarity.mjs','browser_select.mjs','browser_interface.mjs','browser_independent.mjs','browser_seam.mjs','browser_hydration.mjs','browser_euler.mjs','browser_adaptive.mjs','browser_sobol.mjs']) await writeFile(resolve(output,file),await readFile(new URL('./'+file,import.meta.url)));
const directory = args['site-directory'] ? resolve(args['site-directory']) : resolve(here, 'dist');
await writeFile(resolve(output,'browser_polygon.mjs'),await readFile(new URL('./browser_polygon.mjs',import.meta.url)));
await writeFile(resolve(output,'browser_offset.mjs'),await readFile(new URL('./browser_offset.mjs',import.meta.url)));
const catalog = JSON.parse(await readFile(resolve(directory, 'docs/examples/catalog.json'), 'utf8'));
const requestFailures = [];
const mime = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.json': 'application/json',
  '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' };
const server = createServer(async (request, response) => {
  try {
    let path = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
    if (!path.startsWith('/rcmg/')) { response.writeHead(404).end(); return; }
    path = path.slice('/rcmg/'.length) || 'index.html';
    if (path.endsWith('/')) path += 'index.html';
    const file = resolve(directory, path);
    if (!file.startsWith(directory + sep)) { response.writeHead(403).end(); return; }
    const content = await readFile(file);
    response.writeHead(200, { 'Content-Type': mime[extname(file)] || 'application/octet-stream' });
    response.end(content);
  } catch (error) { requestFailures.push({ path: request.url, error: String(error) }); response.writeHead(404).end(); }
});
if (!args.url) await new Promise(accept => server.listen(0, '127.0.0.1', accept));
const url = args.url || `http://127.0.0.1:${server.address().port}/rcmg/`;
const playwright = createRequire(import.meta.url)(resolve(args.playwright));
const {request} = playwright;
const {browser,engine} = await launchEngine(playwright,args);
const page = await browser.newPage({ viewport: { width: 1400, height: 1000 } });
// 接口取字节与浏览器页面可分别选路；始终访问同一公网URL并逐字节核对，绝不本地替换资源。
const assetClient = args.url && args['asset-transport'] === 'direct' ? await request.newContext() : null;
if(engine==='chromium') await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
const entryIds={segments:'web_segment_pair',polygons:'web_polygon',transform:'web-transform',bezier:'web-bezier',bvh:'web-bvh',roots:'web-roots'};
const report = { url, framework: 'vitepress@1.6.4', runtime: 'real_browser_wasm', engine, browser_version:browser.version(), status: 'running', cases: [], errors: [], warnings:[],
  request_failures: requestFailures,
  limitations: [args.url ? `本机 ${engine} 访问指定公开站点；不代表全部浏览器或全部算法覆盖` : `仅本地 ${engine}；不代表公网或全部算法覆盖`, '输入非法/预算负控使用页面错误状态，不吞正常错误', ...(engine==='firefox'?['Firefox测试配置只启用真实异步剪贴板的自动化权限；仍实际点击复制、读取Clipboard并执行代码']:[])] };
report.artifacts = [];
try {
for (const path of ['index.html', 'labs.html', 'catalog.html', 'docs/examples/catalog.json',
  'demos/pkg/rcmg_ffi.js', 'demos/pkg/rcmg_ffi_bg.wasm',
  'demos/showcase/rcmg_showcase.js', 'demos/showcase/rcmg_showcase_bg.wasm', 'build.json']) {
  const bytes = await readFile(resolve(directory, path));
  const sha256 = createHash('sha256').update(bytes).digest('hex');
  if (args.url) {
    const response = await (assetClient || page.request).get(url + path + `?verify=${Date.now()}`,{timeout:httpTimeout});
    assert.equal(response.status(), 200, path);
    assert.equal(createHash('sha256').update(await response.body()).digest('hex'), sha256, `Published bytes differ: ${path}`);
  }
  report.artifacts.push({ path, bytes: bytes.length, sha256, online_matches: Boolean(args.url) });
}
report.asset_transport = assetClient ? `direct API bytes; original ${engine} route unchanged` : 'page context';
} catch(error) {
  report.status='failed'; report.error=String(error.stack||error);
  await writeFile(resolve(output,'browser.json'),JSON.stringify(report,null,2)+'\n','utf8');
  await assetClient?.dispose(); await browser.close(); if(server.listening) await new Promise(accept=>server.close(accept));
  throw error;
}
page.on('pageerror', error => report.errors.push(String(error)));
page.on('console', message => { const row={message:message.text(),location:message.location(),page:page.url()};if(message.type()==='error')report.errors.push(row);else if(message.type()==='warning')report.warnings.push(row); });
page.on('response', response => { if (response.status() >= 400) report.errors.push(`${response.status()} ${response.url()}`); });

async function run(name, work) {
  const item = { name, status: 'running' }; report.cases.push(item);
  try { await work(item); item.status = 'passed'; }
  catch (error) { item.status = 'failed'; item.error = String(error.stack || error); throw error; }
}
async function pixels(lab) {
  // 固定页眉属于页面布局，不能被截图滚动覆盖到 Canvas 后冒充渲染差异。
  const bytes = await lab.locator('.rcmg-visual canvas').screenshot({style:'.VPNav,.VPLocalNav{visibility:hidden!important}'});
  return createHash('sha256').update(bytes).digest('hex');
}
async function returned(lab) { await page.waitForFunction(id =>
  document.querySelector(`[data-lab="${id}"]`)?.dataset.state === 'returned'
    && document.querySelector(`[data-lab="${id}"]`)?.getAttribute('aria-busy') === 'false', await lab.getAttribute('data-lab'),{timeout:args.url?httpTimeout:30000});
  await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
  await page.waitForFunction(id=>['ready','error'].includes(document.querySelector(`[data-lab="${id}"] .rcmg-visual`)?.dataset.previewState),await lab.getAttribute('data-lab'));
  assert.equal(await lab.locator('.rcmg-visual').getAttribute('data-preview-state'),'ready',(await lab.getByRole('alert').allTextContents()).join('; ')); }
try {
  if(args.checks==='delaunay'){await checkDelaunay({page,url,run,output,directory});}
  else if(args.checks==='voronoi'){await checkVoronoi({page,url,run,output,directory});}
  else if(args.checks==='directory'){await checkDirectory({page,url,run,returned,catalog,output});}
  else if(args.checks==='planar-api'){await checkPlanarAPI({page,url,run,returned,pixels,output,directory});}
  else if(args.checks==='planar-offset'){await checkPlanarOffset({page,url,run,returned,pixels,output,directory});}
  else if(args.checks==='random-inputs'){await checkRandomInputs({page,url,run,returned,pixels,output,catalog,directory});}
  else if(args.checks==='measurements'){await checkMeasurements({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='native-domain'){await checkNativeDomain({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='self-query'){await checkSelfQuery({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='linear-query'){await checkLinearQuery({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='planar-query'){await checkPlanarQuery({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='analytic-offset'){await checkAnalyticOffset({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='curve-plane'){await checkCurvePlane({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='curve-certificates'){await checkCurveCertificates({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='angle-ad'){await checkAngleAD({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='cubic-offset'){await checkCubicOffset({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='curve-edit'){await checkCurveEdit({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='curve-ad'){await checkCurveAD({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='topology-validation'){await checkTopologyValidation({page,url,run,returned,pixels,output,catalog,requestClient:assetClient});}
  else if(args.checks==='menu') {await checkExampleMenu({page,url,run,returned,output,catalog,directory});}
  else if(args.checks==='sampling') {await checkSampling({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='boolean') {await checkBoolean({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='housing') {await checkHousing({page,url,run,returned,pixels,output,catalog,directory});}
  else if(args.checks==='robot-ik') {await checkRobotIK({page,url,run,returned,pixels,output,catalog,directory});}
  else if(args.checks==='normal') {await checkNormal({page,url,run,returned,pixels,output,catalog,directory});}
  else if(args.checks==='fixed-quadrature') {await checkFixedQuadrature({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='displacement') {await checkDisplacements({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='sample-displacement') {await checkSampleDisplacement({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='curve-offset') {await checkCurveOffsets({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='fillet') {await checkPolylineFillet({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='registration') {await checkRegistration({page,url,run,returned,pixels,output});}
  else if(args.checks==='gjk') {await checkGjk({page,url,run,returned,pixels,output});}
  else if(args.checks==='euler') {await checkEuler({page,url,run,returned,pixels,output});}
  else if(args.checks==='adaptive') {await checkAdaptive({page,url,run,returned,output});}
  else if(args.checks==='sobol') {await checkSobol({page,url,run,returned,pixels,output});}
  else if(args.checks==='hydration') {await checkHydrationNavigation({page,url,run,returned});}
  else if(args.checks==='sample-estimates') {await checkSampleEstimates({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='seam') {await checkCylinderSeam({page,url,run,returned,catalog,pixels,output});}
  else if(args.checks==='independent') {await checkIndependent({page,url,run,returned,catalog,pixels,output,directory});await checkCylinderSeam({page,url,run,returned,catalog,pixels,output});}
  else if(args.checks==='independent-delivery') {await checkHydrationNavigation({page,url,run,returned});await checkIndependent({page,url,run,returned,catalog,pixels,output,directory,delivery:true});await checkCylinderSeam({page,url,run,returned,catalog,pixels,output});}
  else if(args.checks==='navigation') {await checkDirectory({page,url,run,returned,catalog});}
  else if(args.checks==='polygon') {await checkPolygonMaterial({page,url,catalog,run,returned,pixels,output,directory});}
  else if(args.checks==='offset') {await checkPolygonOffset({page,url,catalog,run,returned,pixels,output,directory});}
  else if(args.checks==='runtime') {await checkShowcase({page,url,catalog,run,returned,pixels,output,directory});await checkGeometry({page,url,run,returned,pixels,output});if(catalog.examples.some(e=>e.id==='showcase-polygon-material'))await checkPolygonMaterial({page,url,catalog,run,returned,pixels,output,directory});if(catalog.examples.some(e=>e.id==='showcase-polygon-offset'))await checkPolygonOffset({page,url,catalog,run,returned,pixels,output,directory});}
  else if(args.checks==='interface') {await checkInterface({page,url,run,returned,pixels,output,catalog});}
  else if(args.checks==='clarity') {await page.goto(url+'labs.html?debug=1');await checkRecovery({page,run,returned,pixels,output});await checkGeometry({page,url,run,returned,pixels,output});await checkClarity({page,url,run,returned,pixels,output,catalog});}
  else {
  await checkClarity({page,url,run,returned,pixels,output,catalog});
  await run('渲染原 Markdown、导航和Rustdoc子路径', async item => {
    assert.equal((await page.goto(url)).status(), 200);
    await page.getByRole('heading', { name: /RCMG — Rust Common Math/ }).waitFor();
    const api = page.getByRole('link', { name: 'Rust API', exact: true }).first();
    item.api_href = await api.getAttribute('href');
    assert.equal(item.api_href, '/rcmg/api/rcmg/index.html');
    assert.equal((await page.request.get(url + 'api/rcmg/index.html')).status(), 200);
  });
  await run('六类 Vue 实验真实 WASM 首次计算及各预设', async item => {
    await page.goto(url + 'labs.html?debug=1');
    const ids = ['segments', 'polygons', 'transform', 'bezier', 'bvh', 'roots'];
    item.labs = [];
    for (const id of ids) {
      await selectExample(page,entryIds[id]);
      const lab = page.locator(`[data-lab="${id}"]`);
      await returned(lab);
      const record = { id, presets: [], first: JSON.parse(await lab.locator('.rcmg-result').textContent()) };
      for (const presetName of await presetOptions(lab)) {
        await choosePreset(lab,presetName); await returned(lab);
        record.presets.push({ name: presetName, image_sha256: await pixels(lab),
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
    await selectExample(page,'web-transform');
    const matrix = page.locator('[data-lab=transform]');
    await matrix.locator('.rcmg-input summary').click();
    const input = JSON.parse(await matrix.locator('textarea').inputValue());
    const previous = JSON.parse(await matrix.locator('.rcmg-result').textContent()).output;
    input.matrix[12] += 9;
    await matrix.locator('textarea').fill(JSON.stringify(input));
    await matrix.getByRole('button', { name: '更新结果 / Run', exact: true }).click(); await returned(matrix);
    item.changed = JSON.parse(await matrix.locator('.rcmg-result').textContent()).output;
    assert.notDeepEqual(item.changed, previous);
    await selectExample(page,'web_polygon');
    const polygon = page.locator('[data-lab=polygons]');
    await polygon.locator('.rcmg-input summary').click();
    const original = await polygon.locator('textarea').inputValue();
    const rejected = JSON.parse(original); rejected.budget = 0;
    await polygon.locator('textarea').fill(JSON.stringify(rejected));
    await polygon.getByRole('button', { name: '更新结果 / Run', exact: true }).click();
    assert.equal(await polygon.getAttribute('data-state'), 'error');
    item.expected_rejection = await polygon.locator('.rcmg-result').textContent();
    await polygon.locator('textarea').fill(original);
    await polygon.getByRole('button', { name: '更新结果 / Run', exact: true }).click(); await returned(polygon);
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
    await page.setViewportSize({ width: 390, height: 844 }); await page.goto(url + 'labs.html?debug=1#segments');
    await returned(page.locator('[data-lab=segments]'));
    item.dimensions = await page.evaluate(() => ({ viewport: innerWidth, content: document.documentElement.scrollWidth }));
    assert.ok(item.dimensions.content <= item.dimensions.viewport + 1);
    await page.keyboard.press('Tab');
    item.focus = await page.evaluate(() => document.activeElement.tagName);
    assert.notEqual(item.focus, 'BODY');
    await page.screenshot({ path: resolve(output, 'labs-mobile.png'), fullPage: true });
  });
  await run('分类、原源码与默认可见代码；复制和键盘视图',async item=>{
    await page.setViewportSize({width:1400,height:1000});await page.goto(url+'labs.html?debug=1');
    const sidebar=page.locator('.rcmg-example-sidebar');await openFilters(page);
    assert.equal(await sidebar.locator('[data-select-example]').count(),catalog.examples.length);
    const group=sidebar.locator('select').nth(0),mode=sidebar.locator('select').nth(1);
    assert.equal(await group.locator('option').count(),10);
    await group.selectOption('queries');
    assert.equal(await sidebar.locator('[data-select-example=web_segment_pair]').count(),1);
    assert.equal(await sidebar.locator('[data-select-example="web-bvh"]').count(),1);
    assert.equal(await sidebar.locator('[data-select-example=robot_ik]').count(),0);
    await group.selectOption('');await mode.selectOption('web');
    assert.equal(await sidebar.locator('[data-select-example]').count(),catalog.examples.filter(e=>e.kind==='web_lab').length);
    await mode.selectOption('source');assert.equal(await sidebar.locator('[data-select-example]').count(),catalog.examples.filter(e=>e.kind!=='web_lab').length);
    await selectExample(page,'cad_features');
    const rust=page.locator('[data-source-example=cad_features]');
    await rust.locator('.rcmg-code-highlight .shiki').waitFor();
    assert.ok((await rust.locator('.rcmg-code pre').textContent()).includes('fn main('));
    assert.ok(await rust.getByRole('link',{name:'GitHub 原文件 / Source ↗'}).isVisible());
    await mode.selectOption('');await sidebar.getByRole('searchbox').fill('web-transform');
    assert.equal(await sidebar.locator('[data-select-example]').count(),1);
    await selectExample(page,'web-transform');
    await sidebar.getByRole('searchbox').fill('');
    const lab=page.locator('[data-lab=transform]');await returned(lab);
    await lab.getByRole('tab',{name:'图形与代码 / View + code',exact:true}).click();
    await lab.locator('.rcmg-code-highlight .shiki').waitFor();
    assert.ok(await lab.locator('canvas').isVisible());assert.ok(await lab.locator('.rcmg-code').isVisible());
    assert.equal(await lab.locator('details .rcmg-code').count(),0);
    await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    const copied=await page.evaluate(()=>navigator.clipboard.readText());
    assert.ok(copied.includes('await init();')&&copied.includes('ReturnType<typeof rcmg.transformPoints4>'));
    item.copied_typescript=copied;
    await lab.locator('.rcmg-code-language select').selectOption('js');
    await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    const js=await page.evaluate(()=>navigator.clipboard.readText());assert.ok(!js.includes('ReturnType<'));assert.ok(js.includes('new Float64Array'));
    await lab.getByRole('tab',{name:'代码 / Code',exact:true}).click();assert.equal(await lab.locator('canvas').isVisible(),false);
    await lab.getByRole('tab',{name:'结果 / Result',exact:true}).click();assert.ok(await lab.locator('.rcmg-result').isVisible());
    await lab.getByRole('tab',{name:'图形与代码 / View + code',exact:true}).focus();await page.keyboard.press('ArrowRight');
    assert.equal(await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).getAttribute('aria-selected'),'true');
    await page.keyboard.press('Home');assert.equal(await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).getAttribute('aria-selected'),'true');
    await page.screenshot({path:resolve(output,'explorer-desktop.png'),fullPage:true});
    await page.locator('.VPSwitchAppearance:visible').click();
    assert.ok((await page.locator('html').getAttribute('class')).split(' ').includes('dark'));
    await page.screenshot({path:resolve(output,'explorer-dark.png'),fullPage:true});
    item.source_links=await lab.locator('.rcmg-source-links a').evaluateAll(links=>links.map(a=>a.href));
  });
  await run('英文入口与共享原文档导航',async item=>{
    assert.equal((await page.goto(url+'en/index.html')).status(),200);
    assert.equal(await page.locator('html').getAttribute('lang'),'en');
    item.heading=await page.locator('h1').textContent();assert.ok(item.heading.includes('RCMG'));
    assert.equal(await page.getByRole('link',{name:'Rust API',exact:true}).first().getAttribute('href'),'/rcmg/api/rcmg/index.html');
    assert.ok(await page.getByRole('link',{name:'Examples · 双语',exact:true}).isVisible());
  });
  await run('Three.js 三维交互、原始回执不变、按需绘制与切换释放', async item => {
    await page.setViewportSize({ width: 1400, height: 1000 });
    await page.goto(url + 'labs.html?debug=1#bezier');
    const lab = page.locator('[data-lab=bezier]'); await returned(lab);
    const canvas = lab.locator('canvas[data-renderer="three@0.187.0"]'); await canvas.waitFor();
    const original = await lab.locator('.rcmg-result').textContent();
    await choosePreset(lab,(await presetOptions(lab)).find(name=>/空间曲线/.test(name))); await returned(lab);
    const receipt = await lab.locator('.rcmg-result').textContent();
    const before = await pixels(lab), bounds = await canvas.boundingBox();
    await canvas.screenshot({path:resolve(output,'reset-before.png'),style:'.VPNav,.VPLocalNav{visibility:hidden!important}'});
    await page.mouse.move(bounds.x + bounds.width * 0.45, bounds.y + bounds.height * 0.5);
    await page.mouse.down(); await page.mouse.move(bounds.x + bounds.width * 0.7, bounds.y + bounds.height * 0.65, { steps: 8 });
    await page.mouse.up();
    item.orbit_changes_pixels = before !== await pixels(lab); assert.ok(item.orbit_changes_pixels);
    assert.equal(await lab.locator('.rcmg-result').textContent(), receipt);
    const rotated = await pixels(lab); await page.mouse.wheel(0, -160); await page.waitForTimeout(150);
    assert.notEqual(await pixels(lab), rotated);
    await lab.getByRole('button', { name: '重置视角 / Reset view', exact: true }).click();
    await canvas.screenshot({path:resolve(output,'reset-after.png'),style:'.VPNav,.VPLocalNav{visibility:hidden!important}'});
    assert.equal(await pixels(lab), before);
    const frames = await canvas.getAttribute('data-frames'); await page.waitForTimeout(200);
    assert.equal(await canvas.getAttribute('data-frames'), frames, '静止时不应持续渲染');
    item.idle_frames = frames; item.original_result_preserved = receipt !== original;
    for (const id of ['segments', 'transform', 'bvh', 'bezier', 'segments', 'bezier']) {
      await selectExample(page,entryIds[id]);
      const current = page.locator(`[data-lab="${id}"]`); await returned(current);
      await current.locator('canvas[data-renderer="three@0.187.0"]').waitFor();
      assert.equal(await page.locator('canvas').count(), 1, '缓存案例不得保留多个活动 WebGL Canvas');
    }
    assert.equal(await lab.locator('.rcmg-result').textContent(), receipt, '恢复案例不应重复计算或丢失输入');
    await page.screenshot({ path: resolve(output, 'spatial-3d.png'), fullPage: true });
  });
  await checkFixedQuadrature({page,url,run,returned,pixels,output,catalog});
  await checkDisplacements({page,url,run,returned,pixels,output,catalog});
  await checkShowcase({ page, url, catalog, run, returned, pixels, output, directory });
  await checkGeometry({page,url,run,returned,pixels,output});
  }
  assert.deepEqual(report.errors, []);assert.ok(!report.warnings.some(w=>/Hydration|PCFSoftShadowMap/.test(w.message))); report.status = 'passed';
} catch (error) { report.status = 'failed'; report.error = String(error.stack || error); process.exitCode = 1; }
finally {
  await writeFile(resolve(output, 'browser.json'), JSON.stringify(report, null, 2) + '\n', 'utf8');
  await assetClient?.dispose();
  await browser.close(); if (server.listening) await new Promise(accept => server.close(accept));
  console.log(JSON.stringify({ status: report.status, cases: report.cases.map(x => [x.name, x.status]), errors: report.errors }));
}
