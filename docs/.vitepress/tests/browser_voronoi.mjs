// 真实Worker/WASM、独立情形、鼠标和复制调用；不在测试层实现另一个Voronoi。
import assert from 'node:assert/strict';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {resolve} from 'node:path';
export async function checkVoronoi({page,url,run,output,directory}){
 const copies=resolve(output,'voronoi-copies');await mkdir(resolve(copies,'pkg'),{recursive:true});
 for(const n of ['rcmg_ffi.d.ts','rcmg_ffi_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/pkg',n),resolve(copies,'pkg',n));
 let copied=0;
 async function data(lab){await page.waitForFunction(id=>document.querySelector(`[data-lab="${id}"]`)?.dataset.state==='returned',await lab.getAttribute('data-lab'));await lab.getByRole('tab',{name:'结果 / Result',exact:true}).click();const r=JSON.parse(await lab.locator('.rcmg-result').textContent());await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();return r;}
 async function copy(lab){
  const expected=await data(lab);await lab.getByRole('tab',{name:'代码 / Code',exact:true}).click();await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();const code=await page.evaluate(()=>navigator.clipboard.readText());await writeFile(resolve(copies,`copy-${copied++}.mts`),code,'utf8');
  const actual=await page.evaluate(async text=>{const source=text.replace('"./pkg/rcmg_ffi.js"',JSON.stringify(location.origin+'/rcmg/demos/pkg/rcmg_ffi.js'));const blob=URL.createObjectURL(new Blob([source+'\nexport {result,voronoi};'+(text.includes('const cells=[];')?'\nexport {cells};':'' )],{type:'text/javascript'}));try{const m=await import(blob);return {result:m.result,voronoi:m.voronoi,cells:m.cells};}finally{URL.revokeObjectURL(blob);}},code);
  const {voronoi,presentation,cells,clipTotals,...primal}=expected.snapshot;assert.deepEqual(actual.result,primal);
  // 页面原始回执已经经过JSON，派生方向的-0同样按JSON合同比较；不改写作者坐标。
  for(const key of Object.keys(actual.voronoi))assert.deepEqual(JSON.parse(JSON.stringify(actual.voronoi[key])),voronoi[key]);
  if(presentation.mode===1)assert.deepEqual(actual.cells,cells.map(c=>({sourceId:c.sourceId,coordinates:c.coordinates,ringEnds:c.ringEnds,regionEnds:c.regionEnds,area_m2:c.area_m2,error_m:c.error_m})));
  await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();return expected;
 }
 await run('八个独立Voronoi页、真实孔/分片/域外站点和复制调用',async item=>{
  item.scenarios=[];
  for(const scenario of ['dual','cocircular','collinear','box','hole','disconnected','outside-sites','precision']){
   await page.goto(url+`examples/web_voronoi_cells/${scenario}.html`);const lab=page.locator(`[data-lab="voronoi-cells--${scenario}"]`),r=await copy(lab),s=r.snapshot;
   assert.equal(s.voronoi.edgeKinds.length,s.edges.length/2);
   if(scenario==='cocircular')assert.ok(s.voronoi.zeroLengths.some(Boolean));
   if(scenario==='collinear')assert.ok(s.voronoi.edgeKinds.every(k=>k===2));
   if(scenario==='box'||scenario==='precision'||scenario==='outside-sites')assert.ok(Math.abs(s.clipTotals.area_m2-400)<1e-3);
   if(scenario==='hole')assert.ok(Math.abs(s.clipTotals.area_m2-364)<1e-6);
   if(scenario==='disconnected'){assert.equal(s.cells[0].regionEnds.length,2);assert.ok(Math.abs(s.cells[0].area_m2-12)<1e-8);}
   if(scenario==='outside-sites')assert.equal(s.cells[0].regionEnds.length,0);
   if(['dual','hole','disconnected'].includes(scenario))await lab.screenshot({path:resolve(output,`voronoi-${scenario}.png`)});
   item.scenarios.push({scenario,sites:s.coordinates.length/2,zero:s.voronoi.zeroLengths.filter(Boolean).length,area:s.clipTotals?.area_m2});
  }
 });
 await run('可变点数/种子/域尺寸与鼠标编辑重算所有相关单元',async item=>{
  await page.goto(url+'examples/web_voronoi_cells/box.html');const lab=page.locator('[data-lab="voronoi-cells--box"]');await data(lab);
  await lab.getByLabel('点数',{exact:true}).fill('28');await lab.getByLabel('随机种子',{exact:true}).fill('151');await lab.locator('summary').click();await lab.getByLabel('域半宽',{exact:true}).fill('8');
  await lab.getByRole('button',{name:'按参数生成 / Generate',exact:true}).click();const generated=await copy(lab);assert.equal(generated.snapshot.sourceIds.length,28);assert.ok(Math.abs(generated.snapshot.clipTotals.area_m2-256)<1e-6);
  const canvas=lab.locator('canvas'),b=await canvas.boundingBox(),x=b.x+b.width/2,y=b.y+b.height/2;
  await page.mouse.click(x,y);await page.waitForFunction(()=>document.querySelector('[data-lab="voronoi-cells--box"] canvas')?.dataset.revision==='1');
  await page.mouse.move(x+30,y);await page.mouse.move(x,y);await page.waitForFunction(()=>document.querySelector('[data-lab="voronoi-cells--box"] canvas')?.dataset.hitSource!=='');
  await page.mouse.down();await page.mouse.move(x+35,y+22,{steps:6});await page.mouse.up();await page.waitForFunction(()=>document.querySelector('[data-lab="voronoi-cells--box"] canvas')?.dataset.revision==='2');
  const moved=await copy(lab);assert.equal(moved.snapshot.cells.length,29);assert.ok(Math.abs(moved.snapshot.clipTotals.area_m2-256)<1e-6);
  await canvas.press('Delete');await page.waitForFunction(()=>document.querySelector('[data-lab="voronoi-cells--box"] canvas')?.dataset.revision==='3');const removed=await copy(lab);assert.equal(removed.snapshot.cells.length,28);
  item.revisions=['1','2','3'];await lab.screenshot({path:resolve(output,'voronoi-edited.png')});
  await page.setViewportSize({width:390,height:844});assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));await lab.screenshot({path:resolve(output,'voronoi-mobile.png')});
 });
 await writeFile(resolve(output,'voronoi-copied-code.json'),JSON.stringify({executed_js:copied,strict_ts_pending:copied},null,2),'utf8');
}
