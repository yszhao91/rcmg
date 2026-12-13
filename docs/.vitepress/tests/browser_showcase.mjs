import {assertCurveAD} from '../../../examples/showcase/curve-ad-oracle.mjs';
import {assertParametricNative} from '../../../examples/showcase/parametric-oracle.mjs';
import {assertMidpoint} from '../../../examples/showcase/midpoint-oracle.mjs';
import {selectExample,choosePreset,presetOptions} from './browser_select.mjs';
import {assertAnalyticPrecision} from '../../../examples/showcase/analytic-oracle.mjs';
// 全部交互入口的真实预设、剪贴板 JS 执行及 TS 类型检查输入；不复制算法。
import assert from 'node:assert/strict';
import { writeFile, mkdir, copyFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export async function executeCopiedJS(page, lab) {
  await lab.getByRole('tab',{name:'代码 / Code',exact:true}).click();
  await lab.locator('.rcmg-code-language select').selectOption('js');
  await lab.getByRole('button', { name: '复制 / Copy', exact: true }).click();
  const js = await page.evaluate(() => navigator.clipboard.readText());
  const actual = await page.evaluate(async code => {
    const source = code.replace(/(["'])\.\/(pkg|showcase)\//g, (_, quote, folder) => `${quote}${location.origin}/rcmg/demos/${folder}/`);
    const blob = URL.createObjectURL(new Blob([source + '\nexport { result as copiedResult };'], { type: 'text/javascript' }));
    try {
      const result = (await import(blob)).copiedResult;
      // 与页面 JSON 回执同样规范化负零；不改变计算精度。
      return JSON.parse(JSON.stringify(ArrayBuffer.isView(result) ? Array.from(result) : result));
    } finally { URL.revokeObjectURL(blob); }
  }, js);
  return { js, actual };
}
export async function checkShowcase({ page, url, catalog, run, returned, pixels, output, directory }) {
  const samples = [], jsRecords = [];
  if(catalog.examples.some(entry=>entry.id==='showcase-noise-texture')) {
    await run('R8纹理逐像素显示原生回执及解析中灰格点',async item=>{
      await page.goto(url+'labs.html?debug=1');await selectExample(page,'showcase-noise-texture');
      const lab=page.locator('[data-lab="showcase-noise-texture"]');await returned(lab);
      async function checkPixels() {
        const receipt=JSON.parse(await lab.locator('.rcmg-result').textContent());
        const data=receipt.output.summary, preview=lab.locator('[data-r8-receipt]');
        await preview.locator('canvas').waitFor();
        await page.waitForFunction(([w,h])=>{const c=document.querySelector('[data-r8-receipt] canvas');return c?.width===w&&c?.height===h;},[data.width,data.height]);
        assert.equal(await preview.getAttribute('data-raster-state'),'ready');
        const rgba=await preview.locator('canvas').evaluate(c=>Array.from(c.getContext('2d').getImageData(0,0,c.width,c.height).data));
        assert.equal(rgba.length,data.r8_row_major.length*4);
        data.r8_row_major.forEach((value,index)=>assert.deepEqual(rgba.slice(index*4,index*4+4),[value,value,value,255]));
        return data;
      }
      const names=await presetOptions(lab);
      for(const name of names){await choosePreset(lab,name);await returned(lab);await checkPixels();}
      await lab.locator('.rcmg-input summary').click();
      await lab.locator('textarea').fill(JSON.stringify({width:3,height:3,seed:42,frequency:2,octaves:1,lacunarity:2,persistence:.5}));
      await lab.locator('button[type=submit]').click();await returned(lab);
      assert.deepEqual((await checkPixels()).r8_row_major,Array(9).fill(128));
      item.presets=names.length;item.analytic_lattice_pixels=9;item.matches_native_bytes=true;
    });
  }
  await run('全部交互入口的预设、实际复制代码和 WASM 回执一致', async item => {
    await page.goto(url + 'labs.html?debug=1');
    const entries = catalog.examples.filter(entry => entry.kind === 'web_lab');
    for (const entry of entries) {
      item.active_entry=entry.id;
      await selectExample(page,entry.id);
      const id = entry.visual_url.split('#')[1], lab = page.locator(`[data-lab="${id}"]`);
      await returned(lab);
      for (const presetName of await presetOptions(lab)) {
        item.active_preset=presetName;
        await choosePreset(lab,presetName); await returned(lab);
        const receipt = JSON.parse(await lab.locator('.rcmg-result').textContent());
        if(entry.runtime?.case_id?.startsWith('constraint-'))assert.equal(receipt.output.summary.converged,receipt.input.expected_converged??true,`${entry.id}: preset feasibility`);
        const { js, actual } = await executeCopiedJS(page,lab);
        assert.deepEqual(actual, receipt.output, `${entry.id}: copied JS must match the page result`);
        if(entry.runtime?.case_id==='analytic-precision')assertAnalyticPrecision(actual,receipt.input);
        if(entry.runtime?.case_id==='parametric-native')assertParametricNative(actual,receipt.input);
        if(['curve-differentiation','constraint-curve-length'].includes(entry.runtime?.case_id))assertCurveAD(actual,receipt.input,entry.runtime.case_id);
        if(entry.runtime?.case_id==='interval-midpoint')assertMidpoint(actual,receipt.input);
        if(entry.runtime?.case_id==='inner-boundary-assignment') {
          const summary=actual.summary;
          assert.deepEqual(summary.captured_loop_ids,receipt.input.separator_uv[0]<receipt.input.point_uv[0]?[1,2]:[1]);
          assert.equal(summary.raw_inner_boundary_count,2);
          assert.equal(summary.material_hole_count,1);
          assert.equal(summary.source_unchanged,true);
          assert.equal(summary.boundaries[1].vertex_id,8);
          summary.boundaries[1].parameter_point.forEach((value,i)=>assert.ok(Math.abs(value-receipt.input.point_uv[i])<1e-6));
        }
        if(entry.runtime?.case_id==='segment-distance-2d' && receipt.input.segments_m[0]?.[0]===1e8) {
          // 真实浏览器和复制代码都必须保留原f64细节，不能借图示容差接受零距离。
          const x=receipt.input.queries_m[0][0];
          assert.equal(actual.summary.distances_squared_m2[0],(x-1e8)**2);
          assert.ok(actual.summary.distances_squared_m2[0]>0);
          assert.deepEqual(actual.summary.display_origin_m,[1e8,0]);
        }
        await lab.locator('.rcmg-code-language select').selectOption('ts');
        await lab.getByRole('button', { name: '复制 / Copy', exact: true }).click();
        const ts = await page.evaluate(() => navigator.clipboard.readText());
        samples.push({ id: entry.id, preset: presetName, code: ts });
        jsRecords.push({ id: entry.id, preset: presetName, input: receipt.input, result: actual, copied_js: js });
      }
      if (entry.runtime?.kind === 'showcase') {
        assert.ok(await lab.getByText('全部原生诊断 / All native diagnostics',{exact:true}).isVisible());
        assert.ok((await lab.locator('.rcmg-code-pane').textContent()).includes('--manifest-path'));
        await lab.locator('.rcmg-code-language select').selectOption('rust');
        // 原计算叶可使用pub(super)/pub(crate)；不能把合法可见性当成源码加载失败。
        await page.waitForFunction(id => /\bpub(?:\([^)]*\))?\s+fn\s/.test(document.querySelector(`[data-lab="${id}"] .rcmg-code pre`)?.textContent||''), id);
      }
      if(entry.id==='showcase-disjoint-set') {
        assert.equal(await lab.locator('.rcmg-point-labels span').count(),6);
        assert.equal(await lab.locator('.rcmg-point-labels span').first().textContent(),'0');
        await page.screenshot({path:resolve(output,'disjoint-set.png'),fullPage:true});
      }
    }
    item.cases = entries.length; item.presets = jsRecords.length; item.actual_copied_js_executions = jsRecords.length;
    delete item.active_entry;delete item.active_preset;
    await writeFile(resolve(output, 'copied-code-results.json'), JSON.stringify(jsRecords, null, 2) + '\n', 'utf8');
    const copied = resolve(output, 'copied-typescript'); await mkdir(copied, { recursive: true });
    for (const folder of ['pkg', 'showcase']) {
      await mkdir(resolve(copied, folder), { recursive: true });
      const file = folder === 'pkg' ? 'rcmg_ffi.d.ts' : 'rcmg_showcase.d.ts';
      await copyFile(resolve(directory, 'demos', folder, file), resolve(copied, folder, file));
    }
    for (const [index, sample] of samples.entries()) await writeFile(resolve(copied, `sample-${index}.ts`), sample.code, 'utf8');
    await writeFile(resolve(output, 'copied-typescript.json'), JSON.stringify(samples, null, 2) + '\n', 'utf8');
  });
  await run('Rust 注册能力全表、示例缺口和链接可检索', async item => {
    const full=page.locator('.rcmg-full-map');
    if(await full.count())await full.locator(':scope > summary').click();
    const details = page.locator('[data-capabilities]'); await details.locator('summary').click();
    await page.waitForFunction(() => Number(document.querySelector('[data-capabilities]')?.dataset.capabilities) > 0);
    item.registered = Number(await details.getAttribute('data-capabilities'));
    item.demonstrated = Number(await details.getAttribute('data-demonstrated'));
    assert.equal(await details.locator('[data-capability]').count(), item.registered);
    await details.getByRole('checkbox').check();
    item.without_interactive = await details.locator('[data-capability]').count();
    assert.equal(item.without_interactive, item.registered - item.demonstrated);
    await details.getByRole('checkbox').uncheck();
    await details.getByRole('searchbox').fill('ComplementarityProblems');
    assert.equal(await details.locator('[data-capability]').count(), 1);
    assert.ok((await details.locator('[data-capability]').textContent()).includes('rcmg-constraints'));
    const link = details.locator('a[href="#showcase-bounded-lcp"]'); await link.click();
    await returned(page.locator('[data-lab=showcase-bounded-lcp]'));
    await details.locator('summary').click();
  });
  await run('具体结构和编译器公开路径逐项可检索', async item => {
    const structures=page.locator('.rcmg-structure-map'); await structures.locator('summary').click();
    await page.waitForFunction(()=>Number(document.querySelector('.rcmg-structure-map')?.dataset.structures)>0);
    item.backends=Number(await structures.getAttribute('data-structures'));
    assert.equal(await structures.locator('[data-structure]').count(),item.backends);
    await structures.getByRole('searchbox').fill('time.segment_tree_schedule');
    assert.equal(await structures.locator('[data-structure]').count(),1);
    assert.ok((await structures.locator('[data-structure]').textContent()).includes('rcmg_core::SegmentTreeSchedule'));
    await structures.locator('summary').click();
    const api=page.locator('.rcmg-api-map'); await api.locator('summary').click();
    await page.waitForFunction(()=>Number(document.querySelector('.rcmg-api-map')?.dataset.publicPaths)>0);
    item.documented_public_paths=Number(await api.getAttribute('data-public-paths'));
    assert.ok(item.documented_public_paths>100);
    assert.equal(await api.locator('[data-public-item]').count(),50);
    await api.getByRole('searchbox').fill('numerics::calculus::integrate::trapezoidal');
    assert.equal(await api.locator('[data-public-item]').count(),1);
    const link=api.locator('[data-public-item] td').first().locator('a');
    assert.equal((await page.request.get(new URL(await link.getAttribute('href'),url).href)).status(),200);
    assert.ok((await api.locator('[data-public-item]').textContent()).includes('积分'));
    await api.locator('summary').click();
    const full=page.locator('.rcmg-full-map');
    if(await full.count())await full.locator(':scope > summary').click();
  });
  await checkRandomInputs({page,url,catalog,run,returned,pixels,output,directory});
  await checkRecovery({page,run,returned,pixels,output});
}

// 可独立续验随机输入；静态API链接的夹具问题不再迫使重复执行全部预设。
export async function checkRandomInputs({page,url,catalog,run,returned,pixels,output,directory}) {
  const folder=resolve(output,'copied-typescript');await mkdir(folder,{recursive:true});
  for(const [sub,name] of [['pkg','rcmg_ffi'],['showcase','rcmg_showcase']]){
    await mkdir(resolve(folder,sub),{recursive:true});
    await copyFile(resolve(directory,'demos',sub,name+'.d.ts'),resolve(folder,sub,name+'.d.ts'));
  }
  await page.goto(url+'labs.html?debug=1');
  await run('全部交互案例的随机参数、种子复现和变化', async item => {
    const records = [], randomSamples = [];
    for (const entry of catalog.examples.filter(entry => entry.kind === 'web_lab')) {
      await selectExample(page,entry.id);
      const lab = page.locator(`[data-lab="${entry.visual_url.split('#')[1]}"]`); await returned(lab);
      const generated = new Set();
      const replayPanel=lab.locator('.rcmg-seed-replay');
      if(await replayPanel.getAttribute('open')===null)await replayPanel.locator('summary').click();
      for (const seed of ['0','42','137','4294967295']) {
        item.active_case = entry.id; item.active_seed = seed;
        await lab.getByRole('textbox', { name: '随机种子 / Random seed', exact: true }).fill(seed);
        await lab.getByRole('button', { name: '按种子生成 / Replay seed', exact: true }).click(); await returned(lab);
        const first = JSON.parse(await lab.locator('.rcmg-result').textContent());
        await lab.getByRole('button', { name: '按种子生成 / Replay seed', exact: true }).click(); await returned(lab);
        const replay = JSON.parse(await lab.locator('.rcmg-result').textContent());
        if(entry.runtime?.case_id?.startsWith('constraint-'))assert.equal(replay.output.summary.converged,replay.input.expected_converged??true,`${entry.id}/${seed}: feasibility`);
        assert.deepEqual(first.input,replay.input,`${entry.id}/${seed}: input replay`);
        assert.deepEqual(first.output,replay.output,`${entry.id}/${seed}: output replay`);
        if(entry.runtime?.case_id==='analytic-precision')assertAnalyticPrecision(replay.output,replay.input);
        if(entry.runtime?.case_id==='parametric-native')assertParametricNative(replay.output,replay.input);
        if(['curve-differentiation','constraint-curve-length'].includes(entry.runtime?.case_id))assertCurveAD(replay.output,replay.input,entry.runtime.case_id);
        generated.add(JSON.stringify(first.input)); records.push({id:entry.id,seed,input:first.input,output:first.output});
      }
      assert.ok(generated.size > 1,`${entry.id}: generated inputs must vary`);
      await lab.getByRole('button', {name:'换一组输入',exact:true}).click(); await returned(lab);
      const seed = await lab.getByRole('textbox',{name:'随机种子 / Random seed',exact:true}).inputValue();
      const fresh = JSON.parse(await lab.locator('.rcmg-result').textContent());
      await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click(); await returned(lab);
      const replay = JSON.parse(await lab.locator('.rcmg-result').textContent());
      assert.deepEqual(replay.input,fresh.input); assert.deepEqual(replay.output,fresh.output);
      const {js,actual} = await executeCopiedJS(page,lab);
      assert.deepEqual(actual,fresh.output,`${entry.id}: random input copied JS`);
      if(entry.runtime?.case_id==='analytic-precision')assertAnalyticPrecision(actual,fresh.input);
      if(entry.runtime?.case_id==='parametric-native')assertParametricNative(actual,fresh.input);
        if(['curve-differentiation','constraint-curve-length'].includes(entry.runtime?.case_id))assertCurveAD(actual,fresh.input,entry.runtime.case_id);
      await lab.locator('.rcmg-code-language select').selectOption('ts');
      await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
      const ts = await page.evaluate(()=>navigator.clipboard.readText());
      await writeFile(resolve(output,'copied-typescript',`sample-random-${randomSamples.length}.ts`),ts,'utf8');
      randomSamples.push({id:entry.id,seed,code:ts});
      records.push({id:entry.id,seed,input:fresh.input,output:fresh.output,copied_js:js});
    }
    item.cases = new Set(records.map(record=>record.id)).size; item.generated_inputs = records.length;
    item.actual_copied_js_executions = randomSamples.length; delete item.active_case; delete item.active_seed;
    await writeFile(resolve(output,'random-inputs.json'),JSON.stringify(records,null,2)+'\n','utf8');
    await writeFile(resolve(output,'random-typescript.json'),JSON.stringify(randomSamples,null,2)+'\n','utf8');
  });
}
export async function checkRecovery({page,run,returned,pixels,output}) {
  await run('新增消费者二维拖动、错误恢复与三维绘制', async item => {
    await selectExample(page,'showcase-integration');
    const lab = page.locator('[data-lab=showcase-integration]'); await returned(lab);
    await lab.locator('.rcmg-input summary').click();
    await lab.locator('textarea').fill(JSON.stringify({a:-.7345,b:1.2345,intervals:22}));
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();await returned(lab);
    const receipt = await lab.locator('.rcmg-result').textContent();
    const canvas = lab.locator('canvas'); const before = await pixels(lab), bounds = await canvas.boundingBox();
    await page.mouse.move(bounds.x + bounds.width * .4, bounds.y + bounds.height * .5);
    await page.mouse.down(); await page.mouse.move(bounds.x + bounds.width * .6, bounds.y + bounds.height * .6, { steps: 6 }); await page.mouse.up();
    assert.notEqual(await pixels(lab), before);
    assert.equal(await lab.locator('.rcmg-result').textContent(), receipt);
    const valid = await lab.locator('textarea').inputValue();
    await lab.locator('textarea').fill('{invalid'); await lab.getByRole('button', { name: '更新结果 / Run', exact: true }).click();
    assert.equal(await lab.getAttribute('data-state'), 'error');
    await lab.locator('textarea').fill(valid); await lab.getByRole('button', { name: '更新结果 / Run', exact: true }).click(); await returned(lab);
    await selectExample(page,'showcase-solid-boolean');
    const solid = page.locator('[data-lab=showcase-solid-boolean]'); await returned(solid);
    await solid.locator('canvas[data-renderer="three@0.187.0"]').waitFor();
    assert.equal(await page.locator('canvas').count(), 1);
    item.summary = JSON.parse(await solid.locator('.rcmg-result').textContent()).output.summary;
    await page.screenshot({ path: resolve(output, 'boolean-3d.png'), fullPage: true });
  });
}
