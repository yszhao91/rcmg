// 两个独立实验的真实编辑、精度反例和复制程序；不在页面补证书核。
import assert from 'node:assert/strict';
import {mkdir,writeFile}from'node:fs/promises';
import {resolve}from'node:path';
import {examplePath,scenarios}from'../example_routes.mjs';
import {executeCopiedJS}from'./browser_showcase.mjs';
import {assertCurveCertificate}from'../../../examples/showcase/curve-certificate-oracle.mjs';
export async function checkCurveCertificates({page,url,run,returned,pixels,output,catalog,requestClient}){
 await run('两独立曲线证书：八情形、精确别名反例、真实三态和JS/TS',async item=>{
  const ids=['curve-coincidence-proof','curve-planar-degeneracy'];const entries=catalog.examples.filter(e=>ids.includes(e.runtime?.case_id));assert.equal(entries.length,2);
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await(requestClient||page.request).get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());
  }
  const read=lab=>lab.locator('.rcmg-result').textContent().then(JSON.parse);item.cases=[];item.copied_js_executed=0;
  for(const entry of entries)for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);const data=await read(lab);assertCurveCertificate(data.output,data.input,entry.runtime.case_id);
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);item.copied_js_executed++;
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();await writeFile(resolve(types,entry.runtime.case_id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();if(['alias','loop','vertical'].includes(variant.id))await page.screenshot({path:resolve(output,entry.runtime.case_id+'-'+variant.id+'.png'),fullPage:true});
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);const generated=await read(lab);assertCurveCertificate(generated.output,generated.input,entry.runtime.case_id);assert.notDeepEqual(generated.input,data.input);item.cases.push({id:entry.runtime.case_id,scenario:variant.id,preset:data,generated});
  }
  const coincidence=entries.find(e=>e.runtime.case_id===ids[0]),degen=entries.find(e=>e.runtime.case_id===ids[1]);
  const open=async(entry,id)=>{await page.goto(url+examplePath(entry,scenarios(entry).find(s=>s.id===id)).slice(1));const lab=page.locator('[data-lab]');await returned(lab);return lab;};
  let lab=await open(coincidence,'same');const before=await pixels(lab);
  await lab.locator('[data-parameter="first_fraction"]').fill('0.25');await returned(lab);let data=await read(lab);assertCurveCertificate(data.output,data.input,ids[0]);assert.equal(data.output.summary.certificate,null);assert.notEqual(await pixels(lab),before);
  const raw=data.output.summary.other_samples_m;await lab.locator('[data-parameter="display_separation"]').fill('0');await returned(lab);data=await read(lab);assert.deepEqual(data.output.summary.other_samples_m,raw);
  lab=await open(coincidence,'different');const advanced=lab.locator('details.advanced-parameters');if(await advanced.getAttribute('open')===null)await advanced.locator(':scope > summary').click();
  await lab.locator('[data-parameter="second_bend"]').fill('1');await returned(lab);data=await read(lab);assertCurveCertificate(data.output,data.input,ids[0]);assert.equal(data.output.summary.certificate,true);
  lab=await open(coincidence,'alias');data=await read(lab);assert.equal(data.input.first_fraction,Number.MIN_VALUE);assert.equal(data.output.summary.certificate,null);assert.equal(data.output.summary.sampled_endpoints_alias,true);
  await lab.locator('[data-parameter="first_fraction"]').fill('0');await returned(lab);data=await read(lab);assertCurveCertificate(data.output,data.input,ids[0]);assert.equal(data.output.summary.certificate,true);
  lab=await open(degen,'line');data=await read(lab);assert.equal(data.output.summary.certificate,false);
  await lab.locator('[data-parameter="tolerance_ratio"]').fill('2');await returned(lab);data=await read(lab);assertCurveCertificate(data.output,data.input,ids[1]);assert.equal(data.output.summary.certificate,true);await lab.getByRole('button',{name:'重置视角 / Reset view',exact:true}).click();
  lab=await open(degen,'loop');data=await read(lab);assert.equal(data.output.summary.certificate,null);
  await lab.locator('[data-parameter="tolerance_ratio"]').fill('4');await returned(lab);data=await read(lab);assertCurveCertificate(data.output,data.input,ids[1]);assert.equal(data.output.summary.certificate,true);
  lab=await open(degen,'held');await lab.locator('[data-parameter="last_fraction"]').fill('0.1');await returned(lab);data=await read(lab);assertCurveCertificate(data.output,data.input,ids[1]);assert.equal(data.output.summary.certificate,null);
  item.actual_changes={range_changes_proof:true,display_gap_does_not_change_raw:true,nurbs_author_change:true,subnormal_parameter_preserved:true,rounded_alias_not_proof:true,line_false_to_true:true,loop_unknown_to_proven:true,arc_plateau_policy:true};
 });
}
