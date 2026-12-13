// 同一原生/WASM复合BRep：真实页面控件、独立体积oracle、复制代码和Worker生命周期。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
import {examplePath,scenarios} from '../example_routes.mjs';
import {assertHousing} from '../../../examples/showcase/housing-oracle.mjs';
export async function checkHousing({page,url,run,returned,pixels,output,catalog,directory}){
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='boolean-housing');assert.ok(entry);
  const types=resolve(output,'housing-copies');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/showcase',name),resolve(types,'showcase',name));
  const records=[];
  const receipt=async lab=>{await returned(lab);const data=JSON.parse(await lab.locator('.rcmg-result').textContent());assertHousing(data.output,data.input);return data;};
  await run('复杂壳体六独立页面：连续加工/并交差、真实来源/体积与JS/TS',async item=>{
    for(const variant of scenarios(entry)){
      item.active={scenario:variant.id};
      await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');
      const data=await receipt(lab);assert.equal(page.workers().length,1);
      const edges=data.output.scene.lines.filter(line=>!line.parameter_seam).length;
      assert.equal(Number(await lab.locator('canvas').getAttribute('data-displayed-lines')),edges,'display original boundaries while hiding certified periodic seams');
      const loaded=await page.workers()[0].evaluate(()=>performance.getEntriesByType('resource').some(e=>e.name.endsWith('.wasm')));assert.ok(loaded);
      const step=lab.getByRole('combobox',{name:'操作步骤 / Operation step',exact:true});
      await step.selectOption('0');const before=await pixels(lab);
      await step.selectOption(String(data.output.frames.length-1));assert.notEqual(before,await pixels(lab));
      const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);assertHousing(copied.actual,data.input);
      await writeFile(resolve(types,variant.id+'.mjs'),copied.js,'utf8');
      await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
      await writeFile(resolve(types,variant.id+'.mts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
      await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
      await lab.screenshot({path:resolve(output,'housing-'+variant.id+'.png')});
      records.push({scenario:variant.id,input:data.input,summary:data.output.summary});
    }
    assert.equal(records.length,6);item.cases=records;
  });
  await run('孔数/孔径/壁厚/容差控件与随机种子确实改变同一模型',async item=>{
    await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));
    const lab=page.locator('[data-lab]');const baseline=await receipt(lab);
    for(const [key,value] of [['rows','1'],['columns','2'],['radius_m','0.12'],['wall_m','0.24']])await lab.locator(`[data-parameter="${key}"]`).fill(value);
    await lab.locator('.advanced-parameters summary').click();await lab.locator('[data-parameter="geometric_tolerance_m"]').fill('0.00001');
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();const changed=await receipt(lab);
    assert.equal(changed.output.summary.floor_holes,2);assert.notDeepEqual(changed.output.summary.final,baseline.output.summary.final);
    const replay=lab.locator('.rcmg-seed-replay');if(await replay.getAttribute('open')===null)await replay.locator('summary').click();
    item.generated=[];const generated=[];
    for(const seed of ['42','42','7']){
      await lab.getByLabel('随机种子 / Random seed',{exact:true}).fill(seed);
      await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();
      const data=await receipt(lab);generated.push(data);
      const file=`housing-seed-${seed}-${generated.length}.json`;await writeFile(resolve(output,file),JSON.stringify(data));
      item.generated.push({seed,input:data.input,summary:data.output.summary,elapsed_ms:data.elapsedMs,raw:file});
    }
    assert.deepEqual(generated[0].input,generated[1].input);assert.deepEqual(generated[0].output,generated[1].output);
    assert.notDeepEqual(generated[1].input,generated[2].input);
    item.changed={input:changed.input,summary:changed.output.summary};
  });
  await run('复杂加工可停止、无孤儿线程、原页重新执行与窄屏',async item=>{
    await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));
    await page.getByRole('button',{name:'停止 / Stop',exact:true}).click();
    await page.locator('[data-lab][data-state=cancelled][aria-busy=false]').waitFor();
    for(let i=0;i<40&&page.workers().length;i++)await page.waitForTimeout(50);
    assert.equal(page.workers().length,0);
    const lab=page.locator('[data-lab]');await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();await receipt(lab);
    await page.setViewportSize({width:390,height:844});
    const size=await page.evaluate(()=>({width:innerWidth,document:document.documentElement.scrollWidth}));assert.ok(size.document<=size.width+1);item.mobile=size;
    await lab.screenshot({path:resolve(output,'housing-mobile.png')});await page.setViewportSize({width:1440,height:1080});
  });
  await writeFile(resolve(output,'housing-copies.json'),JSON.stringify(records,null,2)+'\n','utf8');
}
