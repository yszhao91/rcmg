import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertSampleEstimate,sampleEstimateCases} from '../../../examples/showcase/sample-estimate-oracle.mjs';
export async function checkSampleEstimates({page,url,run,returned,pixels,output,catalog}){
 await run('两页采样估计：全部情形/真实JS-TS/参数和作者输入',async item=>{
  const entries=catalog.examples.filter(e=>sampleEstimateCases.includes(e.runtime?.case_id));assert.equal(entries.length,2);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const r=await page.request.get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());}
  item.cases=[];item.copied_js_executed=0;item.edits=[];
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);
  for(const entry of entries){
   const id=entry.runtime.case_id;
   for(const variant of scenarios(entry)){
    await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
    const data=await read(lab);assertSampleEstimate(data.output,data.input,id);
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    await writeFile(resolve(types,id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(variant.id===scenarios(entry)[0].id)await page.screenshot({path:resolve(output,id+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertSampleEstimate(generated.output,generated.input,id);
    item.cases.push({id,scenario:variant.id,preset:data,generated});
   }
   await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const before=await pixels(lab);
   await lab.locator('[data-parameter="count"]').fill('128');await returned(lab);let data=await read(lab);assertSampleEstimate(data.output,data.input,id);assert.notEqual(await pixels(lab),before);
   const seed=lab.locator('[data-parameter="seed"]');await seed.fill('2147483647');await returned(lab);data=await read(lab);assertSampleEstimate(data.output,data.input,id);
   const budget=lab.locator('[data-parameter="max_samples"]');for(const x of await budget.locator('xpath=ancestor::details').all())if(await x.getAttribute('open')===null)await x.locator(':scope > summary').click();
   await budget.fill('2');await returned(lab);data=await read(lab);assertSampleEstimate(data.output,data.input,id);assert.equal(data.output.summary.status,'rejected');
   await budget.fill('4096');await returned(lab);data=await read(lab);assertSampleEstimate(data.output,data.input,id);assert.equal(data.output.summary.status,'estimated');
   // 实际作者输入编辑，验证字段并非只改标签/缓存；失败后恢复同一原执行入口。
   const details=lab.locator('.rcmg-input');if(await details.getAttribute('open')===null)await details.locator('summary').click();
   const author={...data.input,samples:[[0.1,0.1],[0.9,0.9]],cancel_after:4096};
   await lab.locator('textarea').fill(JSON.stringify(author));await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();await returned(lab);data=await read(lab);assertSampleEstimate(data.output,data.input,id);assert.deepEqual(data.output.summary.source_points,author.samples);
   assert.equal(await lab.locator('[data-parameter="count"]').count(),0);assert.equal(await lab.locator('[data-parameter="seed"]').count(),0);
   await page.screenshot({path:resolve(output,id+'-author.png'),fullPage:true});
   item.edits.push({id,point_count:true,seed:true,budget_recovery:true,author_samples:true});
  }
 });
}
