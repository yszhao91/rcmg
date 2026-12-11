// 实际页面编辑、原核结果和复制JS/TS同流程验收；不在浏览器执行几何内核。
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertCurveEdit} from '../../../examples/showcase/curve-edit-oracle.mjs';
export async function checkCurveEdit({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('原生f64精确切分/截取：两页面、八预设、真实参数和JS/TS',async item=>{
  const entries=catalog.examples.filter(e=>['curve-split','curve-trim'].includes(e.runtime?.case_id));assert.equal(entries.length,2);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());
  }
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;item.edits=[];
  for(const entry of entries){const id=entry.runtime.case_id;
   for(const variant of scenarios(entry)){
    await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const data=await read(lab);assertCurveEdit(data.output,data.input,id);
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(variant.id==='bezier'||variant.id==='precision')await page.screenshot({path:resolve(output,id+'-'+variant.id+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertCurveEdit(generated.output,generated.input,id);
    assert.notDeepEqual(generated.input,data.input);item.cases.push({id,scenario:variant.id,preset:data,generated});
   }
   await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const before=await pixels(lab);
   await lab.locator('[data-parameter="first_fraction"]').fill('0.62');await returned(lab);const data=await read(lab);assert.equal(data.input.first_fraction,.62);assertCurveEdit(data.output,data.input,id);assert.notEqual(await pixels(lab),before);
   await lab.locator('[data-parameter="family"]').selectOption('bspline');await returned(lab);const changed=await read(lab);assertCurveEdit(changed.output,changed.input,id);assert.deepEqual(changed.output.summary.source_domain,[2,5]);
   if(id==='curve-split'){
    const source=changed.output.summary.parts.map(p=>p.samples);await lab.locator('[data-parameter="display_separation"]').fill('0');await returned(lab);const zero=await read(lab);assert.deepEqual(zero.output.summary.parts.map(p=>p.samples),source);
   }
   item.edits.push({id,parameter:true,family:true,display_gap_only:id==='curve-split'});
  }
 });
}
