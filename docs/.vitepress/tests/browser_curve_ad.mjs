// 真实页面参数、原核回执和复制代码同时验收。
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertCurveAD} from '../../../examples/showcase/curve-ad-oracle.mjs';
export async function checkCurveAD({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('Curve参数微分与真实长度约束：独立页面、八预设、实际编辑和JS/TS',async item=>{
  const entries=catalog.examples.filter(e=>['curve-differentiation','constraint-curve-length'].includes(e.runtime?.case_id));assert.equal(entries.length,2);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());
  }
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;item.edits=[];
  for(const entry of entries){const id=entry.runtime.case_id;
   for(const variant of scenarios(entry)){
    await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const data=await read(lab);assertCurveAD(data.output,data.input,id);
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(variant.id==='bezier'||variant.id==='grow')await page.screenshot({path:resolve(output,id+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertCurveAD(generated.output,generated.input,id);
    assert.notDeepEqual(generated.input,data.input);item.cases.push({id,scenario:variant.id,preset:data,generated});
   }
   await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const before=await pixels(lab);
   if(id==='curve-differentiation'){
    await lab.locator('[data-parameter="fraction"]').fill('0.7');await returned(lab);const data=await read(lab);assert.equal(data.input.fraction,.7);assertCurveAD(data.output,data.input,id);assert.notEqual(await pixels(lab),before);
    await lab.locator('[data-parameter="family"]').selectOption('parabola');await returned(lab);const changed=await read(lab);assertCurveAD(changed.output,changed.input,id);
    item.edits.push({id,parameter:true,family:true});
   }else{
    await lab.locator('[data-parameter="target_length_m"]').fill('1.5');await returned(lab);const data=await read(lab);assert.equal(data.input.target_length_m,1.5);assertCurveAD(data.output,data.input,id);assert.notEqual(await pixels(lab),before);
    item.edits.push({id,target:true,actual_geometry:true});
   }
  }
 });
}
