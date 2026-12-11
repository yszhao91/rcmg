// 参数域/精度/周期终点的真实交互，不以截图替代Owner数值断言。
import assert from'node:assert/strict';import{mkdir,writeFile}from'node:fs/promises';import{resolve}from'node:path';
import{examplePath,scenarios}from'../example_routes.mjs';import{executeCopiedJS}from'./browser_showcase.mjs';import{assertNativeDomain}from'../../../examples/showcase/native-domain-oracle.mjs';
export async function checkNativeDomain({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('原生参数保真：五情形/精度/周期终点与JS/TS',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='native-domain-mapping');assert.ok(entry);const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());}
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  const open=async id=>{await page.goto(url+examplePath(entry,scenarios(entry).find(s=>s.id===id)).slice(1));const lab=page.locator('[data-lab]');await returned(lab);return lab;};
  for(const scenario of scenarios(entry)){
   const lab=await open(scenario.id),data=await read(lab);assertNativeDomain(data.output,data.input);const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,'native-domain-'+scenario.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();if(['wide64','seam'].includes(scenario.id))await page.screenshot({path:resolve(output,'native-domain-'+scenario.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertNativeDomain(generated.output,generated.input);assert.notDeepEqual(generated.input,data.input);item.cases.push({scenario:scenario.id,preset:data,generated});
  }
  const lab=await open('wide64');const original=await read(lab);assert.equal(original.output.summary.actual_native_parameter,4);assert.ok(Math.abs(original.output.summary.point_x_m-5.4)<1e-14);const before=await pixels(lab);
  await lab.locator('[data-parameter="last_x_m"]').fill('8');await returned(lab);let data=await read(lab);assertNativeDomain(data.output,data.input);assert.notEqual(await pixels(lab),before);
  await lab.locator('[data-parameter="native_parameter"]').fill('5');await returned(lab);data=await read(lab);assert.equal(data.output.summary.point_x_m,0);
  await lab.locator('[data-input-path="closed"]').uncheck();await returned(lab);data=await read(lab);assertNativeDomain(data.output,data.input);assert.equal(data.output.summary.point_x_m,8);
  await lab.locator('[data-parameter="precision"]').selectOption('f32');await lab.locator('[data-parameter="native_parameter"]').fill('4');await lab.locator('[data-input-path="closed"]').check();await returned(lab);data=await read(lab);assertNativeDomain(data.output,data.input);
  const advanced=lab.locator('details.advanced-parameters');if(await advanced.getAttribute('open')===null)await advanced.locator(':scope > summary').click();await lab.locator('[data-parameter="start_exponent"]').fill('8');await returned(lab);data=await read(lab);assertNativeDomain(data.output,data.input);assert.deepEqual(data.output.summary.source_domain,[-100000000,5]);
  item.actual_changes={native_value_kept:true,author_control_changes_graph:true,period_end_maps_to_start:true,open_end_remains_actual_end:true,precision_choice_explicit:true,wide_domain_edit_preserved:true};
 });
}
