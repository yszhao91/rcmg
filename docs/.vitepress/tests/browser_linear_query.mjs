// 两个独立能力页；真实控件编辑、生成输入、复制JS和类型制品。
import assert from'node:assert/strict';import{mkdir,writeFile}from'node:fs/promises';import{resolve}from'node:path';
import{examplePath,scenarios}from'../example_routes.mjs';import{executeCopiedJS}from'./browser_showcase.mjs';import{assertLinearQuery}from'../../../examples/showcase/linear-query-oracle.mjs';
export async function checkLinearQuery({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('线性域与曲线求交：两独立页、14情形、参数和复制代码',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const r=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());}
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  const open=async(cid,sid)=>{const entry=catalog.examples.find(e=>e.runtime?.case_id===cid);assert.ok(entry);await page.goto(url+examplePath(entry,scenarios(entry).find(s=>s.id===sid)).slice(1));const lab=page.locator('[data-lab]');await returned(lab);return lab;};
  for(const cid of['linear-domains','curve-linear-query'])for(const scenario of scenarios(catalog.examples.find(e=>e.runtime?.case_id===cid))){
   const lab=await open(cid,scenario.id),data=await read(lab);assertLinearQuery(data.output,data.input);assert.equal(await lab.locator('.view-clipped').count(),0);
   await lab.getByText('显示尺度 m/单位',{exact:true}).waitFor();
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,cid+'-'+scenario.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   if(['crossing','whole','bounded','two','ray','tangent'].includes(scenario.id))await page.screenshot({path:resolve(output,cid+'-'+scenario.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertLinearQuery(generated.output,generated.input);assert.notDeepEqual(generated.input,data.input);item.cases.push({case:cid,scenario:scenario.id,preset:data,generated});
  }
  let lab=await open('linear-domains','crossing');let before=await pixels(lab);
  await lab.locator('[data-parameter="angle_degrees"]').fill('55');await returned(lab);let data=await read(lab);assertLinearQuery(data.output,data.input);assert.notEqual(await pixels(lab),before);
  await lab.locator('[data-parameter="origin_x_ratio"]').fill('-1.5');await returned(lab);data=await read(lab);assert.equal(data.output.summary.relation,'disjoint');assertLinearQuery(data.output,data.input);
  await lab.locator('[data-parameter="first_domain"]').selectOption('infinite');await returned(lab);data=await read(lab);assert.equal(data.input.first_domain,'infinite');assert.equal(data.output.summary.relation,'point');assertLinearQuery(data.output,data.input);
  lab=await open('curve-linear-query','two');await lab.locator('[data-parameter="domain"]').selectOption('ray');await returned(lab);data=await read(lab);assert.equal(data.output.summary.intersections.length,1);assertLinearQuery(data.output,data.input);
  await lab.locator('[data-parameter="line_height_ratio"]').fill('2');await returned(lab);data=await read(lab);assert.equal(data.output.summary.intersections.length,0);assert.equal(data.output.summary.complete_within_tolerance,false);
  const advanced=lab.locator('details.advanced-parameters');if(await advanced.getAttribute('open')===null)await advanced.locator(':scope > summary').click();
  await lab.locator('[data-parameter="scale_exponent"]').fill('-12');await returned(lab);data=await read(lab);assertLinearQuery(data.output,data.input);
  const receipt=await lab.locator('.rcmg-result').textContent();await lab.getByRole('button',{name:'重置视角 / Reset view',exact:true}).click();await page.waitForTimeout(50);assert.equal(await lab.locator('.view-clipped').count(),0);assert.equal(await lab.locator('.rcmg-result').textContent(),receipt);
  item.actual_changes={direction_changes_pixels:true,origin_edit:true,linear_domain_switch:true,curve_domain_filters_root:true,empty_retains_unknown:true,tiny_scale:true,fit_preserves_result:true};
 });
}
