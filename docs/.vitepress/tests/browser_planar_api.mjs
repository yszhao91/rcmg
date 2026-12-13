// 正式API的四个独立页面；真实控件、复制调用、来源和画布，不以HTML存在签收。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
export async function checkPlanarAPI({page,url,run,returned,pixels,output,directory}){
 const copies=resolve(output,'planar-copies');await mkdir(resolve(copies,'pkg'),{recursive:true});
 for(const name of ['rcmg_ffi.d.ts','rcmg_ffi_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/pkg',name),resolve(copies,'pkg',name));
 let count=0;
 const receipt=async lab=>{await returned(lab);const record=JSON.parse(await lab.locator('.rcmg-result').textContent());
  assert.ok(Number.isFinite(record.output.estimatedAreaM2));assert.ok(Array.isArray(record.output.sourceEdges));return record;};
 const copy=async lab=>{
  const record=await receipt(lab);await lab.getByRole('tab',{name:'代码 / Code',exact:true}).click();
  await lab.locator('.rcmg-code-language select').selectOption('ts');
  await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
  const ts=await page.evaluate(()=>navigator.clipboard.readText());await writeFile(resolve(copies,`case-${count++}.mts`),ts,'utf8');
  const js=await executeCopiedJS(page,lab);assert.deepEqual(js.actual,record.output);
  await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();return record;
 };
 await run('正式多孔板布尔四个独立页面、来源和真实复制JS/TS',async item=>{
  item.records=[];
  for(const scenario of ['difference','union','intersection','xor']){
   await page.goto(url+`examples/web_planar_boolean/${scenario}.html`);
   const lab=page.locator(`[data-lab="planar-boolean-api--${scenario}"]`);await receipt(lab);
   await lab.locator('canvas[data-renderer="three@0.187.0"]').waitFor();
   assert.equal(await lab.locator('[data-input-path="operation"]').inputValue(),String({difference:2,union:0,intersection:1,xor:3}[scenario]));
   item.records.push(await copy(lab));await lab.screenshot({path:resolve(output,`planar-api-${scenario}.png`)});
  }
  assert.deepEqual(item.records.map(r=>r.output.regionEnds.length),[5,1,4,13]);
 });
 await run('孔数/数值枚举控件、可重放种子、视图和窄屏',async item=>{
  await page.goto(url+'examples/web_planar_boolean/difference.html');
  const lab=page.locator('[data-lab="planar-boolean-api--difference"]');const first=await receipt(lab);
  const before=await pixels(lab);
  await lab.locator('[data-input-path="columns"]').fill('3');await lab.locator('[data-input-path="columns"]').press('Tab');
  await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
  const changed=await receipt(lab);assert.equal(changed.input.columns,3);assert.notDeepEqual(changed.output,first.output);assert.notEqual(await pixels(lab),before);
  await lab.locator('[data-input-path="operation"]').selectOption('1');await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
  const selected=await copy(lab);assert.equal(selected.input.operation,1);assert.equal(typeof selected.input.operation,'number');
  const replay=lab.locator('.rcmg-seed-replay');if(await replay.getAttribute('open')===null)await replay.locator('summary').click();
  item.generated=[];
  for(const seed of ['42','42','7']){await lab.getByLabel('随机种子 / Random seed',{exact:true}).fill(seed);
   await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();item.generated.push(await receipt(lab));}
  assert.deepEqual(item.generated[0].input,item.generated[1].input);assert.deepEqual(item.generated[0].output,item.generated[1].output);
  assert.notDeepEqual(item.generated[1].input,item.generated[2].input);await copy(lab);
  await page.setViewportSize({width:390,height:844});assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
  await lab.screenshot({path:resolve(output,'planar-api-mobile.png')});await page.setViewportSize({width:1440,height:1080});
 });
 await writeFile(resolve(output,'planar-copied-code.json'),JSON.stringify({executed_js:count,strict_ts_pending:count},null,2),'utf8');
}
