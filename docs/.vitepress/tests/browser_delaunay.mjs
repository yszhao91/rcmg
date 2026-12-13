// 真实Worker、正式WASM及鼠标编辑；不把直接调用算法当作交互通过。
import assert from 'node:assert/strict';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {resolve} from 'node:path';
export async function checkDelaunay({page,url,run,output,directory}){
 const copies=resolve(output,'delaunay-copies');await mkdir(resolve(copies,'pkg'),{recursive:true});
 for(const n of ['rcmg_ffi.d.ts','rcmg_ffi_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/pkg',n),resolve(copies,'pkg',n));
 let count=0;
 async function ready(lab){await lab.locator('canvas').waitFor();await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"]`)?.dataset.state==='returned',await lab.getAttribute('data-lab'));}
 async function data(lab){await ready(lab);await lab.getByRole('tab',{name:'结果 / Result',exact:true}).click();const r=JSON.parse(await lab.locator('.rcmg-result').textContent());await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();return r;}
 async function copy(lab){const expected=await data(lab);await lab.getByRole('tab',{name:'代码 / Code',exact:true}).click();await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();const code=await page.evaluate(()=>navigator.clipboard.readText());await writeFile(resolve(copies,`copy-${count++}.mts`),code,'utf8');
  const actual=await page.evaluate(async text=>{const source=text.replace('"./pkg/rcmg_ffi.js"',JSON.stringify(location.origin+'/rcmg/demos/pkg/rcmg_ffi.js'));const blob=URL.createObjectURL(new Blob([source+'\nexport {result};'],{type:'text/javascript'}));try{return (await import(blob)).result;}finally{URL.revokeObjectURL(blob);}},code);
  assert.deepEqual(actual,expected.snapshot);await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();return expected;
 }
 await run('Delaunay六独立情形、Worker维数、来源和复制重放',async item=>{
  item.presets=[];
  for(const [scenario,dimension] of [['editing',3],['collinear',2],['cocircular',3],['near-line',3],['duplicate',3],['large-translation',3]]){
   await page.goto(url+`examples/web_delaunay_edit/${scenario}.html`);const lab=page.locator(`[data-lab="delaunay-edit--${scenario}"]`);const r=await copy(lab);
   assert.equal(r.snapshot.dimension,dimension);assert.ok(r.worker.epoch>0);
   if(scenario==='duplicate'||scenario==='cocircular')assert.ok(r.snapshot.sourceIds.length>r.snapshot.coordinates.length/2);
   item.presets.push({scenario,sites:r.snapshot.coordinates.length/2,sources:r.snapshot.sourceIds.length,dimension});
  }
 });
 await run('鼠标加点/hover/缩放后命中/拖点/Delete及原生修订',async item=>{
  await page.goto(url+'examples/web_delaunay_edit/editing.html');const lab=page.locator('[data-lab="delaunay-edit--editing"]');let before=await data(lab);
  const canvas=lab.locator('canvas'),box=await canvas.boundingBox();const x=box.x+box.width/2,y=box.y+box.height/2;
  await page.mouse.click(x,y);await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"] canvas`)?.dataset.revision==='1',await lab.getAttribute('data-lab'));
  let after=await data(lab);assert.equal(after.snapshot.coordinates.length,before.snapshot.coordinates.length+2);const selected=await canvas.getAttribute('data-selected-source');assert.ok(selected);
  await page.mouse.wheel(0,-400);await page.mouse.move(x+30,y);await page.mouse.move(x,y);
  await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"] canvas`)?.dataset.hitSource!==''&&document.querySelector(`[data-lab="${id}"] canvas`)?.dataset.hitSource===document.querySelector(`[data-lab="${id}"] canvas`)?.dataset.selectedSource,await lab.getAttribute('data-lab'));
  await page.mouse.down();await page.mouse.move(x+40,y+25,{steps:8});await page.mouse.up();
  await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"] canvas`)?.dataset.revision==='2',await lab.getAttribute('data-lab'));
  const moved=await copy(lab);assert.equal(moved.update.mode,2);assert.notDeepEqual(moved.snapshot.coordinates,after.snapshot.coordinates);assert.ok(moved.snapshot.sourceIds.includes(selected));
  await canvas.press('Delete');await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"] canvas`)?.dataset.revision==='3',await lab.getAttribute('data-lab'));
  const removed=await copy(lab);assert.equal(removed.snapshot.sourceIds.length,before.snapshot.sourceIds.length);assert.ok(!removed.snapshot.sourceIds.includes(selected));
  item.revisions=['1','2','3'];item.source=selected;await lab.screenshot({path:resolve(output,'delaunay-mouse-edited.png')});
 });
 await run('参数种子重放、取消恢复、明确重建与移动端',async item=>{
  const lab=page.locator('[data-lab="delaunay-edit--editing"]');await lab.getByLabel('点数',{exact:true}).fill('48');await lab.getByLabel('随机种子',{exact:true}).fill('137');
  await lab.getByRole('button',{name:'按参数生成 / Generate',exact:true}).click();let first=await data(lab);assert.equal(first.snapshot.sourceIds.length,48);
  await lab.getByRole('button',{name:'按参数生成 / Generate',exact:true}).click();assert.deepEqual((await data(lab)).snapshot,first.snapshot);
  const originalBox=await lab.locator('canvas').boundingBox(),cx=originalBox.x+originalBox.width/2,cy=originalBox.y+originalBox.height/2;
  await page.mouse.click(cx,cy);await page.waitForFunction(()=>document.querySelector('.rcmg-delaunay canvas')?.dataset.revision==='1');
  const accepted=await data(lab);assert.equal(accepted.snapshot.sourceIds.length,49);
  await lab.getByLabel('点数',{exact:true}).fill('512');await lab.getByRole('button',{name:'按参数生成 / Generate',exact:true}).click();await lab.getByRole('button',{name:'停止 / Stop',exact:true}).click();assert.deepEqual((await data(lab)).snapshot,accepted.snapshot);
  // 不手动重新生成：下次真实拖点必须重放已接纳的加点，继续原图内修订1->2。
  await page.mouse.move(cx,cy);await page.mouse.down();await page.mouse.move(cx+24,cy+12,{steps:6});await page.mouse.up();await page.waitForFunction(()=>document.querySelector('.rcmg-delaunay canvas')?.dataset.revision==='2');
  const resumed=await copy(lab);assert.equal(resumed.snapshot.sourceIds.length,49);assert.equal(resumed.update.before,'1');assert.equal(resumed.update.after,'2');assert.ok(resumed.worker.epoch>accepted.worker.epoch);item.cancel_replay={before:'1',after:'2',preserved_sources:49,new_epoch:resumed.worker.epoch};
  await lab.getByLabel('点数',{exact:true}).fill('48');await lab.locator('.dt-options summary').click();await lab.getByLabel('局部删除度上限',{exact:true}).fill('0');await lab.getByRole('button',{name:'按参数生成 / Generate',exact:true}).click();await ready(lab);
  // 中心新站点的第一次拖动删除真实旧站点；阈值0要求显式重建。
  const canvas=lab.locator('canvas'),b=await canvas.boundingBox(),x=b.x+b.width/2,y=b.y+b.height/2;
  await page.mouse.click(x,y);await page.waitForFunction(()=>document.querySelector('.rcmg-delaunay canvas')?.dataset.revision==='1');
  await page.mouse.move(x,y);await page.mouse.down();await page.mouse.move(x+32,y+16,{steps:8});await page.mouse.up();await page.waitForFunction(()=>document.querySelector('.rcmg-delaunay canvas')?.dataset.revision==='2');
  const r=await copy(lab);assert.equal(r.update.mode,3);assert.ok(r.update.old_degree>0);item.rebuild=r.update;
  await page.setViewportSize({width:390,height:844});assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));await lab.screenshot({path:resolve(output,'delaunay-mobile.png')});await page.setViewportSize({width:1400,height:1000});
 });
 await writeFile(resolve(output,'delaunay-copied-code.json'),JSON.stringify({executed_js:count,strict_ts_pending:count},null,2),'utf8');
}
