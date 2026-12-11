import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertMeasurement,measurementCases} from '../../../examples/showcase/measurement-oracle.mjs';
export async function checkMeasurements({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('两页测度：12情形、真实JS/TS、尺寸、取消恢复与作者网格',async item=>{
  const entries=catalog.examples.filter(e=>measurementCases.includes(e.runtime?.case_id));assert.equal(entries.length,2);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const n of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const r=await (requestClient||page.request).get(url+'demos/showcase/'+n);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',n),await r.body());}
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;item.edits=[];
  for(const entry of entries){const id=entry.runtime.case_id;
   for(const variant of scenarios(entry)){
    await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const data=await read(lab);assertMeasurement(data.output,data.input,id);
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(['concave','hole','box','cavity'].includes(variant.id))await page.screenshot({path:resolve(output,id+'-'+variant.id+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertMeasurement(generated.output,generated.input,id);item.cases.push({id,scenario:variant.id,preset:data,generated});
   }
   await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const before=await pixels(lab);
   await lab.locator('[data-parameter="width_m"]').fill('5');await returned(lab);let data=await read(lab);assertMeasurement(data.output,data.input,id);assert.notEqual(await pixels(lab),before);
   const budget=lab.locator('[data-parameter="max_work"]');for(const x of await budget.locator('xpath=ancestor::details').all())if(await x.getAttribute('open')===null)await x.locator(':scope > summary').click();
   await budget.fill('2');await returned(lab);data=await read(lab);assert.equal(data.output.summary.status,'rejected');assert.equal(data.output.summary.properties,null);
   await budget.fill('100000');await returned(lab);data=await read(lab);assertMeasurement(data.output,data.input,id);
   const details=lab.locator('.rcmg-input');if(await details.getAttribute('open')===null)await details.locator('summary').click();
   const author={...data.input,vertices_m:id==='mesh-surface-properties'?[[0,0,0],[6,0,0],[0,2,0]]:[[0,0,0],[3,0,0],[0,2,0],[0,0,4]],triangles:id==='mesh-surface-properties'?[[0,1,2]]:[[0,2,1],[0,1,3],[0,3,2],[1,2,3]]};
   await lab.locator('textarea').fill(JSON.stringify(author));await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();await returned(lab);data=await read(lab);
   assert.equal(data.output.summary.status,'measured');assert.deepEqual(data.output.summary.source_vertices_m,author.vertices_m);const p=data.output.summary.properties;
   assert.ok(Math.abs((id==='mesh-surface-properties'?p.area_m2:p.volume_m3)-(id==='mesh-surface-properties'?6:4))<1e-12);
   assert.equal(await lab.locator('[data-parameter="width_m"]').count(),0);item.edits.push({id,dimensions:true,budget_recovery:true,author_mesh:true});
  }
 });
}
