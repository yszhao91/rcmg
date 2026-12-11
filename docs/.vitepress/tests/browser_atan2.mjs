// 参数修改/退化恢复及复制代码真实执行；不在前端生成算法结果。
import assert from 'node:assert/strict';
import {mkdir,writeFile}from'node:fs/promises';
import {resolve}from'node:path';
import {examplePath,scenarios}from'../example_routes.mjs';
import {executeCopiedJS}from'./browser_showcase.mjs';
import {assertAngleAD}from'../../../examples/showcase/atan2-oracle.mjs';
export async function checkAngleAD({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('方向角AD：四尺度、原解析偏导、变量单位、零点恢复和复制JS/TS',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='atan2-differentiation');assert.ok(entry);const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());
  }
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const data=await read(lab);assertAngleAD(data.output,data.input);
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,'angle-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();if(['unit','anisotropic'].includes(variant.id))await page.screenshot({path:resolve(output,'angle-'+variant.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertAngleAD(generated.output,generated.input);assert.notDeepEqual(generated.input,data.input);item.cases.push({id:variant.id,preset:data,generated});
  }
  await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const image=await pixels(lab);
  await lab.locator('[data-parameter="x"]').fill('2');await returned(lab);let data=await read(lab);assertAngleAD(data.output,data.input);assert.notEqual(await pixels(lab),image);
  const parameterGradient=data.output.summary.gradient_yx;
  for(const name of['x_exponent','y_exponent']){await lab.locator('[data-parameter="'+name+'"]').fill('200');await returned(lab);const step=await read(lab);assertAngleAD(step.output,step.input);}
  data=await read(lab);assertAngleAD(data.output,data.input);data.output.summary.gradient_yx.forEach((x,i)=>assert.ok(Math.abs(x-parameterGradient[i])<1e-14));
  await lab.locator('[data-parameter="order"]').selectOption('first');await returned(lab);await lab.locator('[data-parameter="differentiate"]').selectOption('world');await returned(lab);data=await read(lab);assertAngleAD(data.output,data.input);assert.equal(data.output.summary.gradient_units,'rad/m');item.world=data;
  for(const name of['x','y']){await lab.locator('[data-parameter="'+name+'"]').fill('0');await returned(lab);}
  data=await read(lab);assertAngleAD(data.output,data.input,{expectedError:'NonFiniteOutput'});item.failure=data;
  await lab.locator('[data-parameter="x"]').fill('1');await returned(lab);data=await read(lab);assertAngleAD(data.output,data.input);item.recovered=data;
  item.actual_changes={direction:true,common_scale_keeps_parameter_gradient:true,world_units_and_nonzero_small_gradient:true,undefined_origin_rejected_and_recovered:true};
 });
}
