import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertFixedQuadrature} from '../../../examples/showcase/fixed-quadrature-oracle.mjs';
export async function checkFixedQuadrature({page,url,run,returned,pixels,output,catalog}){
 await run('固定求积：九情形、函数/分区/方向/预算与实际JS-TS',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='integration');assert.ok(entry);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const r=await page.request.get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());}
  item.cases=[];item.copied_js_executed=0;
  for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
   const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse),data=await read();assertFixedQuadrature(data.output,data.input);
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   await writeFile(resolve(types,'fixed-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   if(variant.id==='degree-eight')await page.screenshot({path:resolve(output,'degree-eight.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read();assertFixedQuadrature(generated.output,generated.input);
   item.cases.push({scenario:variant.id,preset:{input:data.input,summary:data.output.summary},generated:{input:generated.input,summary:generated.output.summary}});
  }
  await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
  const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse),before=await pixels(lab);
  await lab.locator('[data-parameter="function"]').selectOption('degree8');await returned(lab);let d=await read();assertFixedQuadrature(d.output,d.input);assert.notEqual(await pixels(lab),before);
  await lab.locator('[data-parameter="intervals"]').fill('3');await returned(lab);d=await read();assertFixedQuadrature(d.output,d.input);assert.equal(d.output.summary.rules[1].error_reason,'InvalidInput');
  await lab.locator('[data-parameter="intervals"]').fill('4');await returned(lab);
  const budget=lab.locator('[data-parameter="max_evaluations"]');for(const x of await budget.locator('xpath=ancestor::details').all())if(await x.getAttribute('open')===null)await x.locator(':scope > summary').click();
  await budget.fill('4');await returned(lab);d=await read();assertFixedQuadrature(d.output,d.input);assert.ok(d.output.summary.rules.every(r=>r.status==='rejected'));
  await budget.fill('64');await returned(lab);d=await read();assertFixedQuadrature(d.output,d.input);assert.ok(d.output.summary.rules.every(r=>r.status==='evaluated'));
  await lab.locator('[data-parameter="a"]').fill('1');await returned(lab);await lab.locator('[data-parameter="b"]').fill('0');await returned(lab);d=await read();assertFixedQuadrature(d.output,d.input);assert.ok(d.output.summary.gauss5<0);
  item.function_edit=true;item.odd_subdivision_recovery=true;item.reverse_domain=true;item.budget_recovery=true;
 });
}
