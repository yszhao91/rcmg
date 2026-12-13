// 正式偏移/笔划独立页、可变参数/种子与Worker取消，不以静态HTML签收。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
export async function checkPlanarOffset({page,url,run,returned,pixels,output,directory}){
 const copies=resolve(output,'offset-copies');await mkdir(resolve(copies,'pkg'),{recursive:true});
 for(const n of ['rcmg_ffi.d.ts','rcmg_ffi_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/pkg',n),resolve(copies,'pkg',n));
 let count=0;
 const receipt=async lab=>{await returned(lab);const r=JSON.parse(await lab.locator('.rcmg-result').textContent());assert.ok(Number.isFinite(r.output.material.estimatedAreaM2));return r;};
 async function copy(lab){
  const r=await receipt(lab);await lab.getByRole('tab',{name:'代码 / Code',exact:true}).click();await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
  await writeFile(resolve(copies,`copy-${count++}.mts`),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
  const actual=(await executeCopiedJS(page,lab)).actual;
  const {scene,frames,summary,...expected}=r.output;assert.deepEqual(actual,expected);
  await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();return r;
 }
 await run('五材料偏移/四笔划独立页，净材料/来源/复制JS',async item=>{
  item.records=[];
  for(const [kind,scenario] of [['offset','holes'],['offset','neck-split'],['offset','island-merge'],['offset','collapse'],['offset','corner-joins'],['stroke','end-caps'],['stroke','corner-joins'],['stroke','crossing'],['stroke','closed-band']]){
   await page.goto(url+`examples/web_planar_${kind}/${scenario}.html`);const lab=page.locator(`[data-lab="planar-${kind}-api--${scenario}"]`);const r=await copy(lab);
   await lab.locator('canvas[data-renderer="three@0.187.0"]').waitFor();
   const m=r.output.material;
   if(scenario==='holes')assert.equal(m.ringEnds.length-m.regionEnds.length,24);
   if(scenario==='neck-split')assert.equal(m.regionEnds.length,2);
   if(scenario==='island-merge')assert.equal(m.regionEnds.length,1);
   if(scenario==='collapse')assert.equal(m.coordinates.length,0);
   if(scenario==='closed-band')assert.equal(m.ringEnds.length,2);
   if(['neck-split','holes','crossing','closed-band'].includes(scenario))await lab.screenshot({path:resolve(output,`formal-${scenario}.png`)});
   item.records.push({kind,scenario,regions:m.regionEnds.length,holes:m.ringEnds.length-m.regionEnds.length,area_m2:m.estimatedAreaM2});
  }
 });
 await run('材料偏移滑块/连接、种子精确重放、端帽与闭线参数',async item=>{
  await page.goto(url+'examples/web_planar_offset/holes.html');let lab=page.locator('[data-lab="planar-offset-api--holes"]');const before=await receipt(lab);const image=await pixels(lab);
  await lab.locator('[data-input-path="distance_m"]').fill('.6');await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();const changed=await copy(lab);
  assert.equal(changed.output.material.ringEnds.length,1);assert.notEqual(await pixels(lab),image);assert.notDeepEqual(changed.output.material,before.output.material);
  const replay=lab.locator('.rcmg-seed-replay');await replay.locator('summary').click();const results=[];
  for(const seed of ['71','71','19']){await lab.getByLabel('随机种子 / Random seed',{exact:true}).fill(seed);await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();results.push(await receipt(lab));}
  assert.deepEqual(results[0].input,results[1].input);assert.deepEqual(results[0].output,results[1].output);assert.notDeepEqual(results[1].input,results[2].input);await copy(lab);
  await page.goto(url+'examples/web_planar_stroke/end-caps.html');lab=page.locator('[data-lab="planar-stroke-api--end-caps"]');const round=await receipt(lab);
  await lab.locator('[data-input-path="cap"]').selectOption('0');await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();const butt=await copy(lab);assert.ok(round.output.material.estimatedAreaM2>butt.output.material.estimatedAreaM2);
  await lab.locator('[data-input-path="closed"]').check();await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();const closed=await receipt(lab);assert.equal(closed.input.closed,true);assert.equal(await lab.locator('[data-input-path="cap"]').count(),0);
  // 实际按钮事件：Vue本轮更新后立即停止已发送的Worker请求，不调用内核捷径。
  const stopped=await page.evaluate(async()=>{
   const lab=document.querySelector('[data-lab="planar-stroke-api--end-caps"]');
   [...lab.querySelectorAll('button')].find(b=>b.textContent.trim()==='更新结果 / Run').click();
   await Promise.resolve();const stop=lab.querySelector('.rcmg-stop');if(!stop)return false;stop.click();return true;
  });
  assert.equal(stopped,true);assert.equal(await lab.getAttribute('data-state'),'cancelled');
  await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();const recovered=await copy(lab);assert.deepEqual(recovered.output,closed.output);item.worker_stop_recovery=true;
  await page.setViewportSize({width:390,height:844});assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));await lab.screenshot({path:resolve(output,'formal-offset-mobile.png')});
  item.changed_area_m2=changed.output.material.estimatedAreaM2;item.seed_replay=true;
 });
 await writeFile(resolve(output,'offset-copied-code.json'),JSON.stringify({executed_js:count,strict_ts_pending:count},null,2),'utf8');
}
