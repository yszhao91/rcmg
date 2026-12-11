// 两个独立入口/九情形，真实Owner回执、参数变化、复制代码；拒绝不是空成功。
import assert from'node:assert/strict';import{mkdir,writeFile}from'node:fs/promises';import{resolve}from'node:path';
import{examplePath,scenarios}from'../example_routes.mjs';import{executeCopiedJS}from'./browser_showcase.mjs';import{assertAnalyticOffset}from'../../../examples/showcase/analytic-offset-oracle.mjs';
export async function checkAnalyticOffset({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('解析保型：直线/圆弧独立页面、九情形与JS/TS',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());}
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  const open=async(cid,sid)=>{const entry=catalog.examples.find(e=>e.runtime?.case_id===cid);assert.ok(entry);await page.goto(url+examplePath(entry,scenarios(entry).find(s=>s.id===sid)).slice(1));const lab=page.locator('[data-lab]');await returned(lab);return lab;};
  for(const cid of['analytic-line-offset','analytic-circular-offset']){
   const entry=catalog.examples.find(e=>e.runtime?.case_id===cid);
   for(const scenario of scenarios(entry)){
    const lab=await open(cid,scenario.id),data=await read(lab);assertAnalyticOffset(data.output,data.input);assert.equal(await lab.locator('.view-clipped').count(),0,'默认取景须完整显示当前几何');
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,cid+'-'+scenario.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();if(['tiny32','collapse','cw'].includes(scenario.id))await page.screenshot({path:resolve(output,cid+'-'+scenario.id+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertAnalyticOffset(generated.output,generated.input);assert.notDeepEqual(generated.input,data.input);item.cases.push({case:cid,scenario:scenario.id,preset:data,generated});
   }
  }
  let lab=await open('analytic-line-offset','ordinary');const before=await pixels(lab);
  await lab.locator('[data-parameter="distance_ratio"]').fill('.65');await returned(lab);let data=await read(lab);assertAnalyticOffset(data.output,data.input);assert.notEqual(await pixels(lab),before);const shifted=await pixels(lab);
  await lab.locator('[data-input-path="reverse"]').check();await returned(lab);data=await read(lab);assertAnalyticOffset(data.output,data.input);assert.notEqual(await pixels(lab),shifted);
  await lab.locator('[data-parameter="angle_degrees"]').fill('70');await returned(lab);data=await read(lab);assert.equal(data.input.angle_degrees,70);assertAnalyticOffset(data.output,data.input);
  lab=await open('analytic-circular-offset','inward');await lab.locator('[data-parameter="distance_ratio"]').fill('1.2');await returned(lab);data=await read(lab);assert.equal(data.output.summary.status,'rejected');assert.equal(data.output.summary.error,'InvalidDomain');assertAnalyticOffset(data.output,data.input);
  await lab.locator('[data-parameter="family"]').selectOption('arc');await lab.locator('[data-input-path="clockwise"]').check();await returned(lab);data=await read(lab);assert.equal(data.input.family,'arc');assert.equal(data.input.clockwise,true);assert.equal(data.output.summary.result_kind,'arc');assertAnalyticOffset(data.output,data.input);
  await lab.locator('[data-parameter="end_angle_degrees"]').fill('240');await returned(lab);data=await read(lab);assert.equal(data.input.end_angle_degrees,240);assertAnalyticOffset(data.output,data.input);
  const receipt=await lab.locator('.rcmg-result').textContent();await lab.getByRole('button',{name:'重置视角 / Reset view',exact:true}).click();await page.waitForTimeout(50);assert.equal(await lab.locator('.view-clipped').count(),0);assert.equal(await lab.locator('.rcmg-result').textContent(),receipt);
  const advanced=lab.locator('details.advanced-parameters');if(await advanced.getAttribute('open')===null)await advanced.locator(':scope > summary').click();
  await lab.locator('[data-parameter="precision"]').selectOption('f32');await lab.locator('[data-parameter="scale_exponent"]').fill('-12');await returned(lab);data=await read(lab);assert.equal(data.input.precision,'f32');assert.equal(data.input.scale_exponent,-12);assertAnalyticOffset(data.output,data.input);assert.ok(data.output.summary.scale_m<1e-11);
  await lab.locator('[data-parameter="pick_x_ratio"]').fill('2');await returned(lab);data=await read(lab);assert.equal(data.input.pick_x_ratio,2);assertAnalyticOffset(data.output,data.input);
  item.actual_changes={line_distance_changes_pixels:true,line_reverse_changes_pixels:true,line_angle_edit:true,circular_collapse_explicit:true,clockwise_arc_preserves_type:true,arc_endpoint_edit:true,native_precision_edit:true,tiny_physical_scale_visible:true,probe_point_edit:true};
 });
}
