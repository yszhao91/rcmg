import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertSampleDisplacement} from '../../../examples/showcase/sample-displacement-oracle.mjs';
export async function checkSampleDisplacement({page,url,run,returned,pixels,output,catalog}){
 await run('采样行位移：六情形、原点/倍率编辑、预算恢复、实际JS与TS',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='sample-displacement');assert.ok(entry);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const r=await page.request.get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());}
  item.cases=[];
  for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
   const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);const data=await read();
   assertSampleDisplacement(data.output,data.input);
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   await writeFile(resolve(types,'displacement-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   if(variant.id==='field')await page.screenshot({path:resolve(output,'field.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const random=await read();assertSampleDisplacement(random.output,random.input);
   item.cases.push({scenario:variant.id,preset:{input:data.input,summary:data.output.summary},generated:{input:random.input,summary:random.output.summary}});
  }
  await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
  const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);const before=await pixels(lab);
  await lab.locator('[data-parameter="factor"]').fill('1.5');await returned(lab);let data=await read();assert.equal(data.input.factor,1.5);assertSampleDisplacement(data.output,data.input);assert.notEqual(await pixels(lab),before);
  const coordinate=lab.locator('[data-input-path="positions_m.1.1.2"]');
  for(const details of await coordinate.locator('xpath=ancestor::details').all())if(await details.getAttribute('open')===null)await details.locator(':scope > summary').click();
  await coordinate.fill('.2');await returned(lab);data=await read();assert.equal(data.input.positions_m[1][1][2],.2);assertSampleDisplacement(data.output,data.input);
  const budget=lab.locator('[data-parameter="max_records"]');for(const d of await budget.locator('xpath=ancestor::details').all())if(await d.getAttribute('open')===null)await d.locator(':scope > summary').click();
  await budget.fill('11');await returned(lab);assert.equal((await read()).output.summary.error_reason,'RecordBudget');
  await budget.fill('4096');await returned(lab);data=await read();assertSampleDisplacement(data.output,data.input);
  item.live_factor=true;item.author_point_edit=true;item.budget_recovery=true;item.copied_js_executed=6;
 });
}
