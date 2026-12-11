import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertDisplacement} from '../../../examples/showcase/displacement-oracle.mjs';
async function visible(field){
 for(const d of await field.locator('xpath=ancestor::details').all())if(await d.getAttribute('open')===null)await d.locator(':scope > summary').click();
 assert.ok(await field.isVisible());return field;
}
export async function checkDisplacements({page,url,run,returned,pixels,output,catalog}){
 await run('独立折线/网格位移：13情形、调参/索引编辑/预算恢复及实际JS-TS',async item=>{
  const entries=catalog.examples.filter(e=>['polyline-turns','mesh-displacement'].includes(e.runtime?.case_id));assert.equal(entries.length,2);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const r=await page.request.get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());}
  item.cases=[];item.copied_js_executed=0;
  for(const entry of entries)for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
   const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse),data=await read();
   assertDisplacement(data.output,data.input,entry.runtime.case_id);
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   await writeFile(resolve(types,entry.runtime.case_id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   if(variant.id==='1'||entry.runtime.case_id==='mesh-displacement'&&variant.id==='2')await page.screenshot({path:resolve(output,entry.runtime.case_id+'-'+variant.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read();assertDisplacement(generated.output,generated.input,entry.runtime.case_id);
   item.cases.push({id:entry.id,scenario:variant.id,preset:{input:data.input,summary:data.output.summary},generated:{input:generated.input,summary:generated.output.summary}});
  }
  for(const entry of entries){
   await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
   const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse),before=await pixels(lab);
   await lab.locator('[data-parameter="distance_m"]').fill('.4');await returned(lab);let data=await read();assert.equal(data.input.distance_m,.4);assertDisplacement(data.output,data.input,entry.runtime.case_id);assert.notEqual(await pixels(lab),before);
   if(entry.runtime.case_id==='mesh-displacement'){
    const index=await visible(lab.locator('[data-input-path="faces.0.0"]'));await index.fill('99');await returned(lab);assert.match((await read()).output.summary.error_reason,/InvalidIndex/);
    await index.fill('0');await returned(lab);assertDisplacement((await read()).output,(await read()).input,entry.runtime.case_id);
   }else{
    await lab.locator('[data-parameter="turn_gain"]').fill('1.2');await returned(lab);data=await read();assert.equal(data.input.turn_gain,1.2);assertDisplacement(data.output,data.input,entry.runtime.case_id);
   }
   const key=entry.runtime.case_id==='mesh-displacement'?'max_corners':'max_output_points',budget=await visible(lab.locator(`[data-parameter="${key}"]`));
   await budget.fill('1');await returned(lab);assert.equal((await read()).output.summary.status,'rejected');
   await budget.fill('1024');await returned(lab);data=await read();assertDisplacement(data.output,data.input,entry.runtime.case_id);
  }
  item.live_distance=true;item.turn_gain_edit=true;item.invalid_index_recovery=true;item.budget_recovery=true;
 });
}
