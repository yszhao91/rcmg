import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {parameterControls,advancedControl} from '../components/input_fields.mjs';
import {randomInput} from '../components/random_inputs.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('三次偏移具有四独立情形，形状/容差可编辑，累计预算放高级区',async()=>{
 const entry=catalog.examples.find(e=>e.runtime?.case_id==='cubic-offset-fit');assert.equal(entry.input_scenarios.length,4);
 for(const input of Object.values(entry.runtime.presets)){
  const controls=parameterControls({entry,presets:entry.runtime.presets},input),primary=controls.filter(c=>!advancedControl(c)).map(c=>c.key);
  for(const key of ['family','distance_m','tolerance_m','show_controls'])assert.ok(primary.includes(key),key);
  for(const key of ['origin_m','segments','max_output_points','max_evaluations','max_depth'])assert.ok(controls.find(c=>c.key===key&&advancedControl(c)),key);
  assert.ok(!controls.some(c=>c.key==='weight'));if(input.family==='circle')assert.ok(!controls.some(c=>c.key==='shape_ratio'));
  const a=await randomInput('cubic-offset-fit',42,input),b=await randomInput('cubic-offset-fit',137,input);assert.deepEqual(a,await randomInput('cubic-offset-fit',42,input));assert.notDeepEqual(a,b);assert.equal(a.family,input.family);assert.equal(a.max_evaluations,input.max_evaluations);
 }
});
