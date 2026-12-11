// 真实五情形、独立oracle、编辑/预算恢复与复制代码；不在页面补数学实现。
import assert from'node:assert/strict';import{mkdir,writeFile}from'node:fs/promises';import{resolve}from'node:path';
import{examplePath,scenarios}from'../example_routes.mjs';import{executeCopiedJS}from'./browser_showcase.mjs';import{assertPlaneSearch}from'../../../examples/showcase/plane-search-oracle.mjs';
export async function checkCurvePlane({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('曲线平面完整搜索：五情形、真实调参/未知恢复及JS/TS',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='curve-plane-search');assert.ok(entry);const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());}
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  const open=async id=>{await page.goto(url+examplePath(entry,scenarios(entry).find(s=>s.id===id)).slice(1));const lab=page.locator('[data-lab]');await returned(lab);return lab;};
  for(const variant of scenarios(entry)){
   const lab=await open(variant.id);const data=await read(lab);assertPlaneSearch(data.output,data.input);const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,'curve-plane-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();if(['crossings','tangent','budget'].includes(variant.id))await page.screenshot({path:resolve(output,'curve-plane-'+variant.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertPlaneSearch(generated.output,generated.input);assert.notDeepEqual(generated.input,data.input);item.cases.push({scenario:variant.id,preset:data,generated});
  }
  let lab=await open('crossings');let data=await read(lab);assert.equal(data.output.summary.candidate_count,2);const before=await pixels(lab);
  await lab.locator('[data-parameter="plane_height_ratio"]').fill('2');await returned(lab);data=await read(lab);assertPlaneSearch(data.output,data.input);assert.equal(data.output.summary.candidate_count,0);assert.equal(data.output.summary.complete_within_tolerance,true);assert.notEqual(await pixels(lab),before);
  await lab.locator('[data-parameter="plane_height_ratio"]').fill('0');await returned(lab);await lab.locator('[data-parameter="family"]').selectOption('nurbs');await returned(lab);data=await read(lab);assertPlaneSearch(data.output,data.input);assert.deepEqual(data.output.summary.source_domain,[2,5]);assert.ok(data.output.summary.intersections.every(h=>h.parameter>=2&&h.parameter<=5));
  lab=await open('budget');data=await read(lab);assert.equal(data.output.summary.complete_within_tolerance,false);await lab.locator('[data-parameter="maximum_regions"]').fill('4096');await returned(lab);data=await read(lab);assertPlaneSearch(data.output,data.input);assert.equal(data.output.summary.complete_within_tolerance,true);
  lab=await open('bounds');const advanced=lab.locator('details.advanced-parameters');if(await advanced.getAttribute('open')===null)await advanced.locator(':scope > summary').click();
  await lab.locator('[data-input-path="provide_bounds"]').check();await returned(lab);data=await read(lab);assertPlaneSearch(data.output,data.input);assert.equal(data.output.summary.complete_within_tolerance,true);
  await lab.locator('[data-parameter="parameter_resolution"]').fill('1');await returned(lab);data=await read(lab);assertPlaneSearch(data.output,data.input);assert.equal(data.output.summary.complete_within_tolerance,false);assert.ok(data.output.summary.unresolved.some(r=>r.reason==='ParameterResolution'));
  item.actual_changes={plane_changes_geometry:true,no_intersection_is_complete:true,native_parameter_domain:true,budget_recovery:true,bounds_recovery:true,parameter_limit_is_unknown:true};
 });
}
