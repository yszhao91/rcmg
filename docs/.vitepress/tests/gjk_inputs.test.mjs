import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {randomInput} from '../components/random_inputs.mjs';
import {parameterControls,sliderBounds} from '../components/input_fields.mjs';
import {resultFacts} from '../components/lab_guides.mjs';
const {examples}=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('GJK预览直接显示三态、解析间隙与预算原因，不能只隐藏在JSON里',()=>{
 for(const status of ['within_tolerance','separated','unresolved']){
  const facts=resultFacts({shapes:{kind:'sphere'},analytic_within_tolerance:false,status,analytic_gap_m:2,iterations:1,stop_reason:status==='unresolved'?'IterationLimit':null});
  assert.equal(facts[0].label,'接近状态 / Proximity');assert.ok(facts[0].value);
  assert.equal(facts[1].value,2);assert.equal(facts[2].value,1);
  if(status==='unresolved')assert.match(facts[3].value,/预算耗尽/);
 }
});
test('球/盒独立入口有位置、尺寸、预算和退化维度控件，滑块有真实合法域',()=>{
 for(const id of ['gjk-spheres','gjk-boxes']){
  const entry=examples.find(e=>e.runtime?.case_id===id),input=Object.values(entry.runtime.presets)[0];
  const controls=parameterControls({entry,presets:entry.runtime.presets},input);
  assert.equal(new Set(controls.map(c=>c.key)).size,controls.length);
  for(const key of ['offset_x_m','offset_y_m','offset_z_m','size_m'])assert.ok(sliderBounds(controls.find(c=>c.key===key),input[key]));
  const budget=controls.find(c=>c.key==='maximum_iterations');assert.equal(budget.min,0);assert.equal(budget.max,256);
  assert.equal(controls.some(c=>c.key==='thickness_ratio'),id==='gjk-boxes');
 }
});
test('GJK随机输入真正变化位置与尺寸，可重放且不偷偷提高失败场景的预算',async()=>{
 for(const id of ['gjk-spheres','gjk-boxes']){
  const entry=examples.find(e=>e.runtime?.case_id===id);
  for(const input of Object.values(entry.runtime.presets)){
   const a=await randomInput(id,42,input,true),b=await randomInput(id,42,input,true),c=await randomInput(id,137,input,true);
   assert.deepEqual(a,b);assert.notEqual(a.offset_x_m,c.offset_x_m);assert.notEqual(a.size_m,c.size_m);
   assert.equal(a.maximum_iterations,input.maximum_iterations);assert.equal(a.thickness_ratio,input.thickness_ratio);
  }
 }
});
