// 原生三次偏移的网页操作与原始失败状态；不在前端拟合。
import assert from 'node:assert/strict';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertCubicOffset} from '../../../examples/showcase/cubic-offset-oracle.mjs';
export async function checkCubicOffset({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('可编辑Bezier偏移：四情形、独立解析、真实控件/预算恢复和JS/TS',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='cubic-offset-fit');assert.ok(entry);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());
  }
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const data=await read(lab);assertCubicOffset(data.output,data.input);
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,'cubic-offset-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();if(['bezier','slope'].includes(variant.id))await page.screenshot({path:resolve(output,'cubic-'+variant.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertCubicOffset(generated.output,generated.input);assert.notDeepEqual(generated.input,data.input);item.cases.push({id:variant.id,preset:data,generated});
  }
  await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const before=await pixels(lab);
  await lab.locator('[data-parameter="distance_m"]').fill('0.3');await returned(lab);let data=await read(lab);assertCubicOffset(data.output,data.input);assert.equal(data.input.distance_m,.3);assert.notEqual(await pixels(lab),before);
  const pieces=data.output.summary.pieces;const image=await pixels(lab);await lab.locator('[data-input-path="show_controls"]').check();await returned(lab);data=await read(lab);assert.deepEqual(data.output.summary.pieces,pieces);assert.notEqual(await pixels(lab),image);
  const budget=lab.locator('[data-parameter="max_evaluations"]');
  const advanced=lab.locator('details.advanced-parameters');
  if(await advanced.getAttribute('open')===null)await advanced.locator(':scope > summary').click();
  assert.ok(await budget.isVisible());await budget.fill('4');await returned(lab);data=await read(lab);assertCubicOffset(data.output,data.input,{expectedError:'EvaluationBudget'});item.failure=data;
  await budget.fill('100000');await returned(lab);data=await read(lab);assertCubicOffset(data.output,data.input);item.recovered=data;
  await lab.locator('[data-parameter="family"]').selectOption('sloped-line');await returned(lab);data=await read(lab);assertCubicOffset(data.output,data.input);assert.equal(data.output.scene.dimension,3);
  item.actual_changes={distance:true,control_polygons_display_only:true,budget_rejected_and_recovered:true,sloped_3D_line:true};
 });
}
