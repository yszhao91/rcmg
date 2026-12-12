// 单条曲线/六情形；真实WASM、参数编辑、复制代码与显示变化。
import assert from'node:assert/strict';
import{mkdir,writeFile}from'node:fs/promises';import{resolve}from'node:path';
import{examplePath,scenarios}from'../example_routes.mjs';import{executeCopiedJS}from'./browser_showcase.mjs';
import{assertPlanarSelfQuery}from'../../../examples/showcase/planar-self-query-oracle.mjs';
export async function checkSelfQuery({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('曲线自交：六情形、原参数、编辑和复制代码',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const r=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());}
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='planar-self-query');assert.ok(entry);
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  const open=async id=>{await page.goto(url+examplePath(entry,scenarios(entry).find(s=>s.id===id)).slice(1));const lab=page.locator('[data-lab]');await returned(lab);return lab;};
  for(const scenario of scenarios(entry)){
   const lab=await open(scenario.id),data=await read(lab);assertPlanarSelfQuery(data.output,data.input);assert.equal(await lab.locator('.view-clipped').count(),0);
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,'self-'+scenario.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   if(['crossing','monotone','closed'].includes(scenario.id))await page.screenshot({path:resolve(output,'self-'+scenario.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertPlanarSelfQuery(generated.output,generated.input);assert.notDeepEqual(generated.input,data.input);item.cases.push({scenario:scenario.id,preset:data,generated});
  }
  let lab=await open('crossing');const before=await pixels(lab);
  await lab.locator('[data-input-path="show_controls"]').check();await returned(lab);let data=await read(lab);assert.equal(data.input.show_controls,true);assert.notEqual(await pixels(lab),before);assertPlanarSelfQuery(data.output,data.input);
  await lab.locator('[data-parameter="end_x_ratio"]').fill('18');await returned(lab);data=await read(lab);assert.equal(data.output.summary.intersections.length,0);assert.equal(data.output.summary.complete_within_tolerance,false);
  await lab.locator('[data-parameter="return_x_ratio"]').fill('13');await returned(lab);data=await read(lab);assert.equal(data.output.summary.complete_within_tolerance,true);assertPlanarSelfQuery(data.output,data.input);
  lab=await open('crossing');const advanced=lab.locator('details.advanced-parameters');await advanced.locator(':scope > summary').click();
  await lab.locator('[data-parameter="scale_exponent"]').fill('-12');await returned(lab);data=await read(lab);assert.ok(data.output.summary.display_scale_m<1e-11);assertPlanarSelfQuery(data.output,data.input);
  await lab.locator('[data-parameter="z_slope_ratio"]').fill('3');await returned(lab);data=await read(lab);assert.equal(data.input.z_slope_ratio,3);assertPlanarSelfQuery(data.output,data.input);
  await lab.locator('[data-input-path="reverse"]').check();await returned(lab);data=await read(lab);assert.equal(data.input.reverse,true);assertPlanarSelfQuery(data.output,data.input);
  const receipt=await lab.locator('.rcmg-result').textContent();await lab.getByRole('button',{name:'重置视角 / Reset view',exact:true}).click();await page.waitForTimeout(50);assert.equal(await lab.locator('.view-clipped').count(),0);assert.equal(await lab.locator('.rcmg-result').textContent(),receipt);
  item.actual_changes={control_polygon_changes_pixels:true,end_edit_removes_candidates:true,monotone_edit_proves_injectivity:true,tiny_scale:true,projected_Z:true,native_reverse:true,fit_preserves_result:true};
 });
}
