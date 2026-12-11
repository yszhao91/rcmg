// 实际控件、同一WASM和复制程序；不在浏览器注入几何实现或预制结果。
import assert from 'node:assert/strict';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {selectExample,choosePreset,presetOptions} from './browser_select.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
export async function checkPolygonOffset({page,url,catalog,run,returned,pixels,output,directory}) {
  const entry=catalog.examples.find(e=>e.id==='showcase-polygon-offset');assert.ok(entry);
  const target=resolve(output,'offset-copies');await mkdir(resolve(target,'showcase'),{recursive:true});
  const records=[];
  await page.goto(url+'labs.html?debug=1');await selectExample(page,entry.id);
  const lab=page.locator(`[data-lab="${entry.id}"]`);
  const receipt=async()=>{await returned(lab);return JSON.parse(await lab.locator('.rcmg-result').textContent());};
  await run('偏移全部预设：孔/消失/分裂/合并/连接/端帽、快照与执行复制程序',async item=>{
    const expected=[96,32,140,196,0,15.68,14.84,null,null,64,null,20,24,20+Math.PI,94,
      96-2*(2-Math.SQRT2)**2,92+Math.PI,20+Math.PI,0.64];
    assert.equal(expected.length,Object.keys(entry.runtime.presets).length,"Each preset needs its own oracle expectation");let index=0;
    for(const name of Object.keys(entry.runtime.presets)) {
      await choosePreset(lab,name);const data=await receipt();
      assert.ok(await lab.getByRole('checkbox',{name:'叠加初始轮廓 / Overlay initial outline',exact:true}).isChecked());
      if(expected[index]!==null)assert.ok(Math.abs(data.output.summary.area_m2-expected[index])<.01,`${name}: ${data.output.summary.area_m2}`);
      assert.equal(data.output.frames.length,3);
      const steps=lab.getByRole('combobox',{name:'操作步骤 / Operation step',exact:true});
      await steps.selectOption('0');const before=await pixels(lab);
      await steps.selectOption('2');assert.notEqual(await pixels(lab),before,'Material operation must be visible');
      const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);
      await writeFile(resolve(target,`copied-${index}.mjs`),copied.js,'utf8');
      await lab.locator('.rcmg-code-language select').selectOption('ts');
      await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();const ts=await page.evaluate(()=>navigator.clipboard.readText());
      await writeFile(resolve(target,`copied-${index}.mts`),ts,'utf8');
      records.push({preset:name,input:data.input,output:data.output,js:copied.js,ts});
      await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
      if([3,5,8].includes(index))await lab.screenshot({path:resolve(output,`offset-preset-${index}.png`)});
      index++;
    }
    item.presets=records.length;item.copied_js_executed=records.length;
  });
  await run('单位方形内缩0.1m到0.2m，四边支撑线与面积独立核验',async item=>{
    await choosePreset(lab,'单位方形精确内缩 / Unit-square inset');const initial=await receipt();
    assert.ok(Math.abs(initial.output.summary.area_m2-.64)<1e-8);const before=await pixels(lab);
    await lab.locator('[data-parameter="distance_m"]').fill('-0.2');
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();const changed=await receipt();
    assert.equal(changed.input.distance_m,-.2);assert.ok(Math.abs(changed.output.summary.area_m2-.36)<1e-8);
    assert.equal(changed.output.summary.regions,1);assert.equal(changed.output.summary.holes,0);
    for(const b of changed.output.summary.boundaries)for(const p of b.points_m)for(const x of p)
      assert.ok(Math.min(Math.abs(x-.2),Math.abs(x-.8))<1e-8);
    assert.notEqual(before,await pixels(lab));await lab.screenshot({path:resolve(output,'unit-square-inset.png')});
    item.before=initial;item.after=changed;
  });
  await run('偏移控件、四种连接/三种端帽、生成输入及同种子重放',async item=>{
    await choosePreset(lab,0);await receipt();item.joins=[];
    assert.equal(await lab.locator('[data-parameter="cap"]').count(),0,'Closed material does not use an open cap');
    for(const join of ['miter','bevel','square','round']) {
      await lab.locator('[data-parameter="join"]').selectOption(join);
      await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
      const data=await receipt();assert.equal(data.output.summary.join,join);item.joins.push(data);
      assert.equal(await lab.locator('[data-parameter="miter_limit"]').count(),join==='miter'?1:0);
      assert.equal(await lab.locator('[data-parameter="arc_tolerance_m"]').count(),join==='round'?1:0);
    }
    await choosePreset(lab,'平端帽 / Butt cap');await receipt();item.caps=[];
    for(const cap of ['butt','square','round']) {
      await lab.locator('[data-parameter="cap"]').selectOption(cap);
      await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
      const data=await receipt();assert.equal(data.output.summary.cap,cap);item.caps.push(data);
    }
    const replay=lab.locator('.rcmg-seed-replay');if(await replay.getAttribute('open')===null)await replay.locator('summary').click();
    item.random=[];
    for(const seed of ['42','42','7']) {
      await lab.getByLabel('随机种子 / Random seed',{exact:true}).fill(seed);
      await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();item.random.push(await receipt());
    }
    assert.deepEqual(item.random[0].input,item.random[1].input);assert.deepEqual(item.random[0].output,item.random[1].output);
    assert.notDeepEqual(item.random[1].input,item.random[2].input);
  });
  await run('偏移预期预算拒绝、同页恢复及390px窄屏',async item=>{
    item.expected_rejection=true;
    await lab.locator('.advanced-parameters summary').click();
    await lab.locator('[data-parameter="max_work"]').fill('1');
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
    await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"]`)?.dataset.state==='error',entry.id);
    assert.match(await lab.locator('.rcmg-result').textContent(),/BudgetExceeded/);
    await choosePreset(lab,0);await receipt();
    await page.setViewportSize({width:390,height:844});
    const width=await page.evaluate(()=>({viewport:innerWidth,document:document.documentElement.scrollWidth}));
    assert.ok(width.document<=width.viewport+1,JSON.stringify(width));item.mobile=width;
    await lab.screenshot({path:resolve(output,'offset-mobile.png')});await page.setViewportSize({width:1440,height:1080});
  });
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/showcase',name),resolve(target,'showcase',name));
  await writeFile(resolve(output,'offset-copies.json'),JSON.stringify(records,null,2)+'\n','utf8');
}
