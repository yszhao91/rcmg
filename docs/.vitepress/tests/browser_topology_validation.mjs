// 真实页面、Owner回执、可操作参数与复制程序共同验收，不以截图代替计算。
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertTopologyValidation,topologyValidationCases} from '../../../examples/showcase/topology-validation-oracle.mjs';
export async function checkTopologyValidation({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('独立流形/绕序：七情形、参数、身份/翻面、JSON恢复和真实JS/TS',async item=>{
  const entries=catalog.examples.filter(e=>topologyValidationCases.includes(e.runtime?.case_id));assert.equal(entries.length,2);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const n of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const response=await(requestClient||page.request).get(url+'demos/showcase/'+n);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',n),await response.body());}
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;item.edits=[];
  for(const entry of entries){const id=entry.runtime.case_id;
   for(const variant of scenarios(entry)){
    await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const data=await read(lab);assertTopologyValidation(data.output,data.input,id);
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(variant.id==='pinched'||variant.id==='same'||(id==='topo-winding-check'&&variant.id==='hole'))await page.screenshot({path:resolve(output,id+'-'+variant.id+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertTopologyValidation(generated.output,generated.input,id);item.cases.push({id,scenario:variant.id,preset:data,generated});
   }
   await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));let lab=page.locator('[data-lab]');await returned(lab);const before=await pixels(lab);
   await lab.locator('[data-parameter="height_m"]').fill('2.5');await returned(lab);let data=await read(lab);assert.equal(data.input.height_m,2.5);assertTopologyValidation(data.output,data.input,id);assert.notEqual(await pixels(lab),before);
   if(id==='topo-winding-check'){
    const box=lab.locator('[data-input-path="reverse_second"]');await box.uncheck();await returned(lab);data=await read(lab);assert.equal(data.output.summary.accepted,false);assertTopologyValidation(data.output,data.input,id);
    await box.check();await returned(lab);data=await read(lab);assert.equal(data.output.summary.accepted,true);assertTopologyValidation(data.output,data.input,id);
    item.edits.push({id,height:true,winding_flip:true});
   }else{
    const scenario=scenarios(entry).find(s=>s.id==='pinched');await page.goto(url+examplePath(entry,scenario).slice(1));lab=page.locator('[data-lab]');await returned(lab);
    await lab.locator('[data-input-path="split_vertex"]').check();await returned(lab);data=await read(lab);assert.equal(data.output.summary.accepted,true);assertTopologyValidation(data.output,data.input,id);
    const source=data.output.summary.source,author={...data.input,vertices_m:source.vertices_m,edges:source.edges,faces:source.faces,shell_faces:data.output.summary.shell_faces};
    const details=lab.locator('.rcmg-input');if(await details.getAttribute('open')===null)await details.locator('summary').click();
    const saved=structuredClone(author);author.edges[0].start=999;await lab.locator('textarea').fill(JSON.stringify(author));await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();await returned(lab);data=await read(lab);assert.equal(data.output.summary.error,'InvalidReference');
    await lab.locator('textarea').fill(JSON.stringify(saved));await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();await returned(lab);data=await read(lab);assert.equal(data.output.summary.accepted,true);
    assert.equal(await lab.locator('[data-parameter="height_m"]').count(),0);item.edits.push({id,height:true,identity_split:true,same_coordinate_independent_ids:true,author_bad_reference_recovery:true});
   }
  }
 });
}
