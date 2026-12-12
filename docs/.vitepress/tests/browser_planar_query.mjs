// 两个独立入口、11情形、真实复制JS/TS；参数编辑必须改变Owner输入/输出。
import assert from'node:assert/strict';import{mkdir,writeFile}from'node:fs/promises';import{resolve}from'node:path';
import{examplePath,scenarios}from'../example_routes.mjs';import{executeCopiedJS}from'./browser_showcase.mjs';import{assertPlanarQuery}from'../../../examples/showcase/planar-query-oracle.mjs';
export async function checkPlanarQuery({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('二维查询：11情形、原生覆盖、实际编辑、复制JS/TS',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());}
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  const open=async(cid,sid)=>{const entry=catalog.examples.find(e=>e.runtime?.case_id===cid);assert.ok(entry);await page.goto(url+examplePath(entry,scenarios(entry).find(s=>s.id===sid)).slice(1));const lab=page.locator('[data-lab]');await returned(lab);return lab;};
  for(const cid of['planar-line-query','planar-bezier-query']){
   const entry=catalog.examples.find(e=>e.runtime?.case_id===cid);
   for(const scenario of scenarios(entry)){
    const lab=await open(cid,scenario.id),data=await read(lab);assertPlanarQuery(data.output,data.input);assert.equal(await lab.locator('.view-clipped').count(),0);
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,cid+'-'+scenario.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(['tiny','overlap','resolution','three','outside'].includes(scenario.id))await page.screenshot({path:resolve(output,cid+'-'+scenario.id+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertPlanarQuery(generated.output,generated.input);assert.notDeepEqual(generated.input,data.input);item.cases.push({case:cid,scenario:scenario.id,preset:data,generated});
   }
  }
  let lab=await open('planar-line-query','crossing');const before=await pixels(lab);
  await lab.locator('[data-parameter="angle_degrees"]').fill('55');await returned(lab);let data=await read(lab);assertPlanarQuery(data.output,data.input);assert.notEqual(await pixels(lab),before);
  await lab.locator('[data-parameter="offset_y_ratio"]').fill('.3');await returned(lab);data=await read(lab);assert.equal(data.input.offset_y_ratio,.3);assertPlanarQuery(data.output,data.input);
  const lineAdvanced=lab.locator('details.advanced-parameters');if(await lineAdvanced.getAttribute('open')===null)await lineAdvanced.locator(':scope > summary').click();
  const previousT2=data.output.summary.intersections[0].t2;
  await lab.locator('[data-input-path="reverse"]').check();await returned(lab);data=await read(lab);assert.equal(data.input.reverse,true);assertPlanarQuery(data.output,data.input);assert.ok(Math.abs(data.output.summary.intersections[0].t2-(1-previousT2))<1e-6);
  lab=await open('planar-bezier-query','single');await lab.locator('[data-parameter="bend_ratio"]').fill('2');await returned(lab);data=await read(lab);assert.equal(data.output.summary.intersections.length,3);assertPlanarQuery(data.output,data.input);
  await lab.locator('[data-parameter="cut_x_ratio"]').fill('1.5');await returned(lab);data=await read(lab);assert.equal(data.output.summary.intersections.length,0);assert.equal(data.output.summary.complete_within_tolerance,false);assertPlanarQuery(data.output,data.input);
  const advanced=lab.locator('details.advanced-parameters');if(await advanced.getAttribute('open')===null)await advanced.locator(':scope > summary').click();
  await lab.locator('[data-parameter="scale_exponent"]').fill('-12');await returned(lab);data=await read(lab);assert.ok(data.output.summary.scale_m<1e-11);assertPlanarQuery(data.output,data.input);
  await lab.locator('[data-parameter="z_offset_ratio"]').fill('12');await returned(lab);data=await read(lab);assert.equal(data.input.z_offset_ratio,12);assertPlanarQuery(data.output,data.input);
  const receipt=await lab.locator('.rcmg-result').textContent();await lab.getByRole('button',{name:'重置视角 / Reset view',exact:true}).click();await page.waitForTimeout(50);assert.equal(await lab.locator('.view-clipped').count(),0);assert.equal(await lab.locator('.rcmg-result').textContent(),receipt);
  item.actual_changes={line_angle_changes_pixels:true,line_center_edit:true,line_reverse_preserves_native_parameters:true,bend_changes_root_candidates:true,empty_is_not_disjoint:true,tiny_source_scale_edit:true,original_z_edit:true,reset_preserves_result:true};
 });
}
