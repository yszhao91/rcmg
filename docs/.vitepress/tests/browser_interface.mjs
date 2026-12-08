// 真实用户参数交互、显示尺度和所有入口的控件可达性；原WASM不替换、不注入几何答案。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {selectExample,choosePreset} from './browser_select.mjs';
export async function checkInterface({page,url,run,returned,pixels,output,catalog}){
 async function select(id){await selectExample(page,id);const entry=catalog.examples.find(e=>e.id===id);const lab=page.locator(`[data-lab="${entry.visual_url.split('#')[1]}"]`);await returned(lab);return lab;}
 async function receipt(lab,key,value){
  await page.waitForFunction(([id,key,value])=>{const root=document.querySelector(`[data-lab="${id}"]`);try{return root.dataset.state==='returned'&&JSON.parse(root.querySelector('.rcmg-result').textContent).input[key]===value;}catch{return false;}},[await lab.getAttribute('data-lab'),key,value]);
  return JSON.parse(await lab.locator('.rcmg-result').textContent());
 }
 await page.goto(url+'labs.html?debug=1');
 await run('全部交互入口有可访问的参数控件，切换不残留WebGL错误',async item=>{
  item.entries=[];
  for(const entry of catalog.examples.filter(e=>e.kind==='web_lab')){
   const lab=await select(entry.id);
   const fields=await lab.locator('[data-input-path]').count();assert.ok(fields>0,entry.id+' has no input controls');
   assert.ok(await lab.getByLabel('示例预设 / Preset',{exact:true}).isVisible());
   item.entries.push({id:entry.id,fields,state:await lab.getAttribute('data-state')});
  }
 });
 await run('偏移滑块直接改图，最后输入生效，空值不提交旧值',async item=>{
  const lab=await select('showcase-polygon-offset');await choosePreset(lab,0);await returned(lab);
  const before=await pixels(lab),anchor=await lab.locator('canvas').getAttribute('data-fixed-scale');
  await lab.locator('[data-parameter="distance_m"]').fill('1.25');
  await lab.locator('[data-parameter="distance_m"]').fill('1.75');
  await lab.locator('[data-parameter="distance_m"]').fill('2');
  item.result=await receipt(lab,'distance_m',2);assert.ok(Math.abs(item.result.output.summary.area_m2-140)<1e-7);
  assert.equal(await lab.locator('canvas').getAttribute('data-fixed-scale'),anchor);
  assert.notEqual(await pixels(lab),before);assert.ok(await lab.locator('.changed-input').isVisible());
  await lab.locator('[data-slider="distance_m"]').fill('.5');await receipt(lab,'distance_m',.5);
  await lab.locator('[data-parameter="distance_m"]').fill('');await lab.getByRole('alert').waitFor();
  await lab.locator('[data-parameter="distance_m"]').fill('1');await receipt(lab,'distance_m',1);
  await lab.screenshot({path:resolve(output,'clear-offset.png')});
 });
 await run('三维材质、坐标轴助手与真实拓扑线框保留原结果',async item=>{
  const lab=await select('showcase-boolean-exact-cylinder');
  const raw=await lab.locator('.rcmg-result').textContent(),solid=await pixels(lab);
  assert.equal(await lab.locator('canvas').getAttribute('data-presentation'),'studio');
  await lab.screenshot({path:resolve(output,'studio-cylinder.png')});
  await lab.getByRole('button',{name:'查看拓扑线框',exact:true}).click();assert.notEqual(await pixels(lab),solid);
  assert.equal(await lab.locator('canvas').getAttribute('data-surface-mode'),'topology');
  assert.equal(await lab.locator('.rcmg-result').textContent(),raw);await lab.screenshot({path:resolve(output,'topology-cylinder.png')});
  await lab.getByRole('button',{name:'显示实体表面',exact:true}).click();
  await lab.locator('.rcmg-visual-help details').filter({hasText:'视图方向'}).locator('summary').click();
  await lab.getByRole('button',{name:'俯视',exact:true}).click();assert.notEqual(await pixels(lab),solid);
  await lab.getByRole('button',{name:'立体',exact:true}).click();
  const canvas=lab.locator('canvas'),bounds=await canvas.boundingBox(),iso=await pixels(lab);
  await canvas.click({position:{x:bounds.width-64,y:bounds.height-86}});assert.notEqual(await pixels(lab),iso,'坐标轴助手点击必须改变视角');
  const aligned=await pixels(lab);await canvas.hover({position:{x:bounds.width*.4,y:bounds.height*.5}});await page.mouse.down();await page.mouse.move(bounds.x+bounds.width*.55,bounds.y+bounds.height*.6,{steps:5});await page.mouse.up();assert.notEqual(await pixels(lab),aligned);
  const orbit=await pixels(lab);await page.mouse.wheel(0,-120);assert.notEqual(await pixels(lab),orbit);
  const frames=await canvas.getAttribute('data-frames');await page.waitForTimeout(200);assert.equal(await canvas.getAttribute('data-frames'),frames,'静止画面不能持续重绘');
  assert.equal(await lab.locator('.rcmg-result').textContent(),raw);
  item.summary=JSON.parse(raw).output.summary;
 });
 await run('底板尺寸、约束和坐标编辑有实际数值与画面变化',async item=>{
  let lab=await select('showcase-project-parametric-plate');const before=await pixels(lab);
  await lab.locator('[data-parameter="width_m"]').fill('1.2');item.plate=await receipt(lab,'width_m',1.2);assert.notEqual(await pixels(lab),before);
  await lab.screenshot({path:resolve(output,'clear-plate.png')});
  lab=await select('showcase-constraint-system-rectangle');await lab.locator('[data-parameter="target_width_m"]').fill('3');
  item.rectangle=await receipt(lab,'target_width_m',3);assert.equal(item.rectangle.output.summary.converged,true);
  lab=await select('web_segment_pair');const old=JSON.parse(await lab.locator('.rcmg-result').textContent());
  const coordinate=lab.locator('[data-input-path="points.0.1"]');assert.ok(await coordinate.isVisible());
  await coordinate.fill(String(old.input.points[0][1]+.25));
  await page.waitForFunction(()=>{const p=document.querySelector('[data-lab="segments"]');return p.dataset.state==='returned'&&p.querySelector('.changed-input');});
  item.coordinate=JSON.parse(await lab.locator('.rcmg-result').textContent()).input.points[0];assert.notDeepEqual(item.coordinate,old.input.points[0]);
 });
 await run('输入草稿跨缓存淘汰恢复，窄屏参数在画面之前',async item=>{
  const lab=await select('showcase-constraint-system-rectangle');await lab.locator('[data-parameter="target_width_m"]').fill('3.25');await receipt(lab,'target_width_m',3.25);
  for(const entry of catalog.examples.filter(e=>e.kind==='web_lab'&&e.id!=='showcase-constraint-system-rectangle').slice(0,10))await select(entry.id);
  const restored=await select('showcase-constraint-system-rectangle');assert.equal(await restored.locator('[data-parameter="target_width_m"]').inputValue(),'3.25');
  await page.setViewportSize({width:390,height:844});
  const size=await page.evaluate(()=>({width:innerWidth,scroll:document.documentElement.scrollWidth}));assert.ok(size.scroll<=size.width+1);
  const a=await restored.locator('.lab-parameters').boundingBox(),b=await restored.locator('.rcmg-lab-output').boundingBox();assert.ok(a.y<b.y);
  await restored.screenshot({path:resolve(output,'clear-mobile.png')});item.mobile=size;await page.setViewportSize({width:1440,height:1080});
 });
}
