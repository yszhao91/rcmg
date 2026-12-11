import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertCurveOffset} from '../../../examples/showcase/curve-offset-oracle.mjs';
async function visible(field){
 for(const details of await field.locator('xpath=ancestor::details').all())if(await details.getAttribute('open')===null)await details.locator(':scope > summary').click();
 assert.ok(await field.isVisible());return field;
}
export async function checkCurveOffsets({page,url,run,returned,pixels,output,catalog}){
 await run('三个独立曲线偏移入口：12情形、结构/标量编辑、预算恢复与真实JS-TS',async item=>{
  const entries=catalog.examples.filter(e=>e.runtime?.case_id?.startsWith('curve-offset-'));
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const r=await page.request.get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());}
  item.cases=[];
  for(const entry of entries)for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
   const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);const data=await read();
   assertCurveOffset(data.output,data.input,entry.runtime.case_id);
   assert.equal(await lab.locator('canvas').getAttribute('data-dimension'),entry.runtime.case_id.endsWith('-spatial')?'3':'2');
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   const name=entry.runtime.case_id+'-'+variant.id;await writeFile(resolve(types,name+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();await page.screenshot({path:resolve(output,name+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read();assertCurveOffset(generated.output,generated.input,entry.runtime.case_id);
   item.cases.push({id:entry.id,scenario:variant.id,preset:{input:data.input,summary:data.output.summary},generated:{input:generated.input,summary:generated.output.summary}});
  }
  const entry=entries.find(e=>e.runtime.case_id==='curve-offset-planar');await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
  const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);const before=await pixels(lab);
  await lab.locator('[data-parameter="distance_m"]').fill('.3');await returned(lab);let data=await read();assert.equal(data.input.distance_m,.3);assertCurveOffset(data.output,data.input,entry.runtime.case_id);assert.notEqual(before,await pixels(lab));
  const coordinate=await visible(lab.locator('[data-input-path="control_points_m.1.1"]'));await coordinate.fill('.8');await returned(lab);data=await read();assert.equal(data.input.control_points_m[1][1],.8);assertCurveOffset(data.output,data.input,entry.runtime.case_id);
  await lab.locator('[data-parameter="sampling"]').selectOption('uniform');await returned(lab);await lab.locator('[data-parameter="sample_points"]').fill('8');await returned(lab);data=await read();assert.equal(data.output.summary.output_points,8);assert.equal(data.output.summary.max_sampled_deviation_m,null);
  await lab.locator('[data-parameter="sampling"]').selectOption('adaptive');await returned(lab);
  const budget=await visible(lab.locator('[data-parameter="max_output_points"]'));await budget.fill('5');await returned(lab);assert.equal((await read()).output.summary.error_reason,'PointBudget');
  await budget.fill('4096');await returned(lab);data=await read();assertCurveOffset(data.output,data.input,entry.runtime.case_id);assert.equal(data.output.summary.status,'sampled');
  item.live_distance=true;item.control_point_edit=true;item.uniform_and_adaptive=true;item.budget_recovery=true;
 });
}
