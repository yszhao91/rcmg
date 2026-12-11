import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertPolylineFillet} from '../../../examples/showcase/fillet-oracle.mjs';
export async function checkPolylineFillet({page,url,run,returned,pixels,output,catalog}){
 await run('开放折线圆角：空间/多转角/预算/重叠拒绝、真实参数及JS-TS',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='polyline-fillet');
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const r=await page.request.get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());
  }
  item.cases=[];
  for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
   const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);
   const data=await read();assertPolylineFillet(data.output,data.input);
   assert.equal(data.output.scene.dimension,variant.id==='space'?3:2);
   assert.equal(await lab.locator('canvas[data-renderer]').getAttribute('data-dimension'),variant.id==='space'?'3':'2');
   if(['budget','overlap'].includes(variant.id)){
    assert.equal(data.output.summary.status,'rejected');assert.ok((await lab.textContent()).includes('明确拒绝'));
    assert.equal(data.output.summary.error_reason,variant.id==='budget'?'SampleBudget':'RadiusTooLarge');
   }else assert.equal(data.output.summary.status,'rounded');
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   await writeFile(resolve(types,variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();await page.screenshot({path:resolve(output,variant.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read();assertPolylineFillet(generated.output,generated.input);
   item.cases.push({id:variant.id,preset:{input:data.input,summary:data.output.summary},generated:{input:generated.input,summary:generated.output.summary}});
  }
  await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
  const before=await pixels(lab);await lab.locator('[data-parameter=radius_m]').fill('.35');await returned(lab);const changed=await lab.locator('.rcmg-result').textContent().then(JSON.parse);
  assert.equal(changed.input.radius_m,.35);assertPolylineFillet(changed.output,changed.input);assert.notEqual(before,await pixels(lab));
  await lab.locator('[data-parameter=max_output_points]').fill('3');await returned(lab);assert.equal((await lab.locator('.rcmg-result').textContent().then(JSON.parse)).output.summary.status,'rejected');
  await lab.locator('[data-parameter=max_output_points]').fill('128');await returned(lab);assert.equal((await lab.locator('.rcmg-result').textContent().then(JSON.parse)).output.summary.status,'rounded');
  item.live_radius_changed=true;item.budget_rejection_and_recovery=true;
 });
}
