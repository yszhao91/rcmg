// 真实PCA页面；解析平面法线只作独立测试oracle，不进入生产网页。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
export async function checkNormal({page,url,run,returned,pixels,output,catalog,directory}){
 const entry=catalog.examples.find(e=>e.runtime?.case_id==='pointcloud-normal');assert.ok(entry);
 const copies=resolve(output,'normal-copies');await mkdir(resolve(copies,'showcase'),{recursive:true});
 for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/showcase',name),resolve(copies,'showcase',name));
 const receipt=async lab=>{
  await returned(lab);const r=JSON.parse(await lab.locator('.rcmg-result').textContent());
  const n=r.output.summary.normal,plane=[-r.input.slope_x,-r.input.slope_y,1];
  assert.equal(r.output.summary.sign,'undetermined');assert.ok(Math.abs(Math.hypot(...n)-1)<2e-5);
  const cosine=Math.abs(n.reduce((sum,x,i)=>sum+x*plane[i],0)/Math.hypot(...plane));assert.ok(Math.abs(cosine-1)<2e-5);
  assert.deepEqual(r.output.scene.lines.at(-1).points,[[0,0,0],n]);
  for(const p of r.output.scene.lines[0].points)assert.ok(Math.abs(p[2]-r.input.slope_x*p[0]-r.input.slope_y*p[1])<1e-6);
  return r;
 };
 await run('PCA水平/倾斜两情形：真实法线、坡度控件和复制JS/TS',async item=>{
  item.presets=[];
  for(const scenario of scenarios(entry)){
   await page.goto(url+examplePath(entry,scenario).slice(1));const lab=page.locator('[data-lab]');const r=await receipt(lab);
   await lab.getByRole('button',{name:'重置视角 / Reset view',exact:true}).click();
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,r.output);
   await writeFile(resolve(copies,scenario.id+'.mjs'),copied.js,'utf8');
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   await writeFile(resolve(copies,scenario.id+'.mts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   await lab.screenshot({path:resolve(output,'normal-'+scenario.id+'.png')});item.presets.push(r);
  }
  const lab=page.locator('[data-lab]'),before=await receipt(lab),image=await pixels(lab);
  await lab.locator('[data-parameter=slope_x]').fill('0.5');await lab.locator('[data-parameter=slope_y]').fill('1.5');
  await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();const changed=await receipt(lab);
  assert.notDeepEqual(changed.output.summary.normal,before.output.summary.normal);assert.notEqual(image,await pixels(lab));item.changed=changed;
  const replay=lab.locator('.rcmg-seed-replay');if(await replay.getAttribute('open')===null)await replay.locator('summary').click();
  item.generated=[];for(const seed of ['42','42','7']){
   await lab.getByLabel('随机种子 / Random seed',{exact:true}).fill(seed);await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();item.generated.push(await receipt(lab));
  }
  assert.deepEqual(item.generated[0].input,item.generated[1].input);assert.deepEqual(item.generated[0].output,item.generated[1].output);assert.notDeepEqual(item.generated[1].input,item.generated[2].input);
 });
}
