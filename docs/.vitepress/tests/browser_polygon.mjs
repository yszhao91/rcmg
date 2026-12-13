// 真实页面控件、同源WASM与复制代码；不向页面注入几何或预置结果。
import assert from 'node:assert/strict';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {selectExample,choosePreset,presetOptions} from './browser_select.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertPerforatedMaterial} from '../../../examples/showcase/perforated-oracle.mjs';
export async function checkPolygonMaterial({page,url,catalog,run,returned,pixels,output,directory}) {
  const entry=catalog.examples.find(e=>e.id==='showcase-polygon-material');
  assert.ok(entry,'Missing real polygon material example');
  const target=resolve(output,'polygon-copies');await mkdir(resolve(target,'showcase'),{recursive:true});
  const records=[],samples=[];
  await page.goto(url+'labs.html?debug=1');await selectExample(page,entry.id);
  const lab=page.locator(`[data-lab="${entry.id}"]`);
  const receipt=async()=>{await returned(lab);return JSON.parse(await lab.locator('.rcmg-result').textContent());};
  await run('材料域全部预设、孔/自交/空集、真实前后快照及复制JS/TS',async item=>{
    const expected=[1.75,56,8,8,8,68,0,9,8.477192982456142,12.238596491228071,9,156,1232,
      60*32*Math.sin(Math.PI/32),909,179,685,730];let index=0;
    assert.equal(expected.length,Object.keys(entry.runtime.presets).length,'每个预设必须有独立面积预期');
    for(const name of Object.keys(entry.runtime.presets)) {
      await choosePreset(lab,name);
      const data=await receipt();assert.ok(Math.abs(data.output.summary.area_m2-expected[index])<1e-8);
      if(index>=14)assertPerforatedMaterial(data.output,data.input);
      assert.equal(data.output.frames.length,2);
      const steps=lab.getByRole('combobox',{name:'操作步骤 / Operation step',exact:true});
      await steps.selectOption('0');const before=await pixels(lab);
      await steps.selectOption('1');assert.notEqual(await pixels(lab),before,'Input and material result must be visibly different');
      const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);
      await writeFile(resolve(target,`copied-${index}.mjs`),copied.js,'utf8');
      await lab.locator('.rcmg-code-language select').selectOption('ts');
      await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
      const ts=await page.evaluate(()=>navigator.clipboard.readText());
      await writeFile(resolve(target,`copied-${index}.mts`),ts,'utf8');
      records.push({preset:name,input:data.input,output:data.output,js:copied.js,ts});samples.push(`copied-${index}.mts`);
      await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
      if(index===1||index===6)await lab.screenshot({path:resolve(output,index===1?'polygon-hole-split.png':'polygon-empty-xor.png')});
      if(index===5||index===12)await lab.screenshot({path:resolve(output,index===5?'polygon-nested-hole.png':'polygon-four-holes.png')});
      if(index>=14)await lab.screenshot({path:resolve(output,`polygon-perforated-${data.input.operation}.png`)});
      index++;
    }
    item.presets=records.length;item.copied_js_executed=records.length;item.typescript_files=samples;
  });
  await run('材料域四种操作、填充控件与同种子重放',async item=>{
    await choosePreset(lab,0);await receipt();
    item.operations=[];
    for(const operation of ['union','intersection','difference','xor']) {
      await lab.locator('[data-parameter="operation"]').selectOption(operation);
      await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
      const data=await receipt();assert.equal(data.output.summary.operation,operation);item.operations.push(data);
    }
    await lab.locator('[data-parameter="fill_rule"]').selectOption('nonzero');
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
    assert.equal((await receipt()).output.summary.fill_rule,'nonzero');
    const replay=lab.locator('.rcmg-seed-replay');if(await replay.getAttribute('open')===null)await replay.locator('summary').click();
    item.random=[];
    for(const seed of ['42','42','7']) {
      await lab.getByLabel('随机种子 / Random seed',{exact:true}).fill(seed);
      await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();item.random.push(await receipt());
    }
    assert.deepEqual(item.random[0].input,item.random[1].input);assert.deepEqual(item.random[0].output,item.random[1].output);
    assert.notDeepEqual(item.random[1].input,item.random[2].input);
  });
  await run('预期预算拒绝与同页恢复；窄屏没有整页横向溢出',async item=>{
    item.expected_rejection=true;
    await lab.locator('.advanced-parameters summary').click();
    await lab.locator('[data-parameter="max_work"]').fill('1');
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
    item.after_budget_click={state:await lab.getAttribute('data-state'),input:JSON.parse(await lab.locator('textarea').inputValue())};
    await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"]`)?.dataset.state==='error',entry.id);
    assert.match(await lab.locator('.rcmg-result').textContent(),/BudgetExceeded/);
    assert.equal(item.after_budget_click.input.max_work,1);
    await choosePreset(lab,0);await receipt();
    await lab.locator('[data-parameter="max_work"]').fill('');
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
    await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"]`)?.dataset.state==='error',entry.id);
    assert.match(await lab.locator('.rcmg-result').textContent(),/Complete the numeric input/);
    await lab.locator('[data-parameter="max_work"]').fill('1000000');
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();await receipt();
    await page.setViewportSize({width:390,height:844});
    const width=await page.evaluate(()=>({viewport:innerWidth,document:document.documentElement.scrollWidth}));
    assert.ok(width.document<=width.viewport+1,JSON.stringify(width));item.mobile=width;
    await lab.screenshot({path:resolve(output,'polygon-mobile.png')});
    await page.setViewportSize({width:1440,height:1080});
  });
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/showcase',name),resolve(target,'showcase',name));
  await writeFile(resolve(output,'polygon-copies.json'),JSON.stringify(records,null,2)+'\n','utf8');
}
