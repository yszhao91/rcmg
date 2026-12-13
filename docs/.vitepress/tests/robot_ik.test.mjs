import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {randomInput} from '../components/random_inputs.mjs';
import {parameterControls} from '../components/input_fields.mjs';
import {labGuide,resultFacts} from '../components/lab_guides.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
const entry=catalog.examples.find(e=>e.id==='showcase-robot-position-ik');
test('位置IK目标控件与真实求解预算，独立情形不混淆不可达与停滞',()=>{
 const presets=entry.runtime.presets;
 const controls=parameterControls({entry,presets},Object.values(presets)[0]);
 assert.ok(controls.some(c=>c.key==='target_x_m'&&c.min===-3));
 assert.ok(controls.some(c=>c.key==='max_iterations'&&c.advanced));
 assert.equal(entry.input_scenarios.length,6);assert.match(labGuide({id:'robot-position-ik'}).experiment,/不代表无解/);
 const facts=resultFacts({demo:'robot-position-ik',status:'unresolved',position_residual_m:null,initial_residual_m:.5,outer_reach_m:2.5,outside_outer_reach:false});
 assert.match(facts[0].value,/Unresolved/);assert.match(facts[3].value,/不保证可达/);
});
test('IK随机种子可重放并保留奇异初值/外部超界的原关系',async()=>{
 for(const input of Object.values(entry.runtime.presets)){
  const a=await randomInput('robot-position-ik',42,input,true),b=await randomInput('robot-position-ik',42,input,true),other=await randomInput('robot-position-ik',7,input,true);
  assert.deepEqual(a,b);assert.notDeepEqual(a,other);assert.deepEqual(a.initial_angles_rad,input.initial_angles_rad);
  const outside=v=>Math.hypot(v.target_x_m,v.target_y_m)>v.lengths_m.reduce((a,b)=>a+b,0);
  assert.equal(outside(a),outside(input));assert.equal(a.max_iterations,input.max_iterations);assert.equal(a.tolerance_m,input.tolerance_m);
 }
});
