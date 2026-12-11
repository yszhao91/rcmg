import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertBoolean} from '../../../examples/showcase/boolean-oracle.mjs';
import {examplePath,scenarios} from '../example_routes.mjs';
export async function checkBoolean({page,url,run,returned,pixels,output,catalog}){
 await run('真实复制/精度：工作线程、停止、导航、原体积与拓扑、参数/随机/JS/TS',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const r=await page.request.get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());
  }
  await page.goto(url+'examples/showcase-boolean-copy-array/nine.html');
  const stop=page.getByRole('button',{name:'停止 / Stop',exact:true});await stop.waitFor();await stop.click();
  await page.locator('[data-lab][data-state=cancelled][aria-busy=false]').waitFor();
  item.cancel_workers=[];
  for(let i=0;i<40&&page.workers().length;i++){item.cancel_workers.push({after_ms:i*50,urls:page.workers().map(w=>w.url())});await page.waitForTimeout(50);}
  assert.equal(page.workers().length,0);item.cancelled_active_worker=true;
  await page.getByRole('button',{name:'更新结果 / Run',exact:true}).click();await returned(page.locator('[data-lab]'));
  item.cases=[];
  for(const entry of catalog.examples.filter(e=>['boolean-copy-array','boolean-precision'].includes(e.runtime?.case_id))){
   const id=entry.runtime.case_id;
   for(const variant of scenarios(entry)){
    await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
    const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);
    let data=await read();assertBoolean(data.output,data.input,id);assert.equal(page.workers().length,1);
    const loaded=await page.workers()[0].evaluate(()=>performance.getEntriesByType('resource').some(e=>e.name.endsWith('.wasm')));assert.ok(loaded,'real WASM must be instantiated in the worker');
    if(id==='boolean-copy-array'){
     const step=lab.getByRole('combobox',{name:'操作步骤 / Operation step',exact:true});await step.selectOption('0');const before=await pixels(lab);
     await step.selectOption(String(data.output.frames.length-1));assert.notEqual(before,await pixels(lab));
    }
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);assertBoolean(copied.actual,data.input,id);
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    await writeFile(resolve(types,id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();await page.screenshot({path:resolve(output,id+'-'+variant.id+'.png'),fullPage:true});
    const preset={input:data.input,summary:data.output.summary};
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();
    try{await returned(lab);}catch(error){
     item.failed_random={id,scenario:variant.id,state:await lab.getAttribute('data-state'),
      input:await lab.locator('textarea').inputValue(),status:await lab.locator('.rcmg-status').allTextContents(),
      preview_errors:await lab.getByRole('alert').allTextContents(),
      receipt:await lab.locator('.rcmg-result').textContent()};
     await page.screenshot({path:resolve(output,'failed-random.png'),fullPage:true});throw error;
    }
    data=await read();assertBoolean(data.output,data.input,id);
    item.cases.push({id,scenario:variant.id,preset,generated:{input:data.input,summary:data.output.summary}});
    if(id==='boolean-precision'&&variant.id==='lost-overlap'){
     await lab.getByText('按种子重放',{exact:true}).click();
     await lab.getByRole('textbox',{name:'随机种子 / Random seed',exact:true}).fill('3');
     await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();await returned(lab);
     const fixed=await read();assertBoolean(fixed.output,fixed.input,id);
     item.large_origin_regression={seed:3,input:fixed.input,summary:fixed.output.summary};
    }
   }
  }
  // 通过真正的分类侧栏作SPA导航，复核旧页面卸载不终止新页面线程、不留多Canvas。
  await page.locator('[data-example-sidebar] input').fill('复制阵列');
  await page.locator('[data-example-menu-entry=showcase-boolean-copy-array]').getByRole('link',{name:'四个圆孔 / Four round holes',exact:true}).click();
  await returned(page.locator('[data-lab]'));assert.equal(page.workers().length,1);assert.equal(await page.locator('canvas').count(),1);
  assert.equal(item.cases.length,11);
 });
}
