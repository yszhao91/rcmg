// 真实圆柱差集的WASM回执、默认图像、诊断切换和原始拓扑保留；不在JS重建孔壁。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
export async function checkCylinderSeam({page,url,catalog,run,returned,pixels,output}){
 await run('圆柱开孔是一张周期内壁，接缝默认不画，孔口真实边保留',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='boolean-exact-cylinder');
  const scenario=scenarios(entry).find(s=>entry.runtime.presets[s.preset].operation==='difference');
  await page.goto(url+examplePath(entry,scenario).replace(/^\//,''));
  const lab=page.locator('[data-lab]');await returned(lab);
  const raw=await lab.locator('.rcmg-result').textContent(),value=JSON.parse(raw),step=value.output.summary.steps[0];
  assert.equal(step.faces,7);assert.equal(step.cylindrical_faces,1);assert.equal(step.periodic_parameter_seams,1);
  assert.equal(value.output.scene.lines.length,15);assert.equal(value.output.scene.lines.filter(e=>e.parameter_seam).length,1);
  assert.equal(value.output.scene.lines.filter(e=>!e.parameter_seam&&e.points.length>2).length,2);
  const canvas=lab.locator('canvas');assert.equal(await canvas.getAttribute('data-displayed-lines'),'14');
  await lab.getByRole('button',{name:'查看拓扑线框',exact:true}).click();
  const without=await pixels(lab);await lab.getByText('周期曲面拓扑诊断',{exact:true}).click();
  await lab.getByLabel('显示参数接缝（诊断）',{exact:true}).check();
  await page.waitForFunction(()=>document.querySelector('[data-lab] canvas')?.dataset.displayedLines==='15');
  const withSeam=await pixels(lab);assert.notEqual(withSeam,without,'诊断切换必须真正改变图像');
  await page.screenshot({path:resolve(output,'cylinder-parameter-seam-diagnostic.png'),fullPage:true});
  await lab.getByLabel('显示参数接缝（诊断）',{exact:true}).uncheck();
  await page.waitForFunction(()=>document.querySelector('[data-lab] canvas')?.dataset.displayedLines==='14');
  assert.equal(await pixels(lab),without);assert.equal(await lab.locator('.rcmg-result').textContent(),raw);
  await lab.getByRole('button',{name:'显示实体表面',exact:true}).click();
  await page.screenshot({path:resolve(output,'cylinder-continuous-wall.png'),fullPage:true});
  const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,value.output);
  item.receipt=value;item.line_counts={original:15,default:14,diagnostic:15};item.pixel_hashes={without,withSeam};
 });
}
