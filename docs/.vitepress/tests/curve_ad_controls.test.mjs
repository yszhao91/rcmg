import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {parameterControls,advancedControl} from '../components/input_fields.mjs';
import {randomInput} from '../components/random_inputs.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('曲线微分和长度约束有真实可编辑参数，随机输入保留预设性质且可重放',async()=>{
 for(const id of ['curve-differentiation','constraint-curve-length']){
  const entry=catalog.examples.find(e=>e.runtime?.case_id===id);
  for(const template of Object.values(entry.runtime.presets)){
   const input=structuredClone(template);
   const controls=parameterControls({entry,presets:entry.runtime.presets},input);
   const keys=controls.filter(c=>!advancedControl(c)).map(c=>c.key);
   for(const key of id==='curve-differentiation'?['family','fraction','scale_m','arrow_scale']:['initial_length_m','target_length_m','fixed_source'])assert.ok(keys.includes(key));
   const a=await randomInput(id,42,input),b=await randomInput(id,137,input);
   assert.deepEqual(a,await randomInput(id,42,input));assert.notDeepEqual(a,b);assert.deepEqual(input,template);
   if(id==='curve-differentiation')assert.equal(a.family,input.family);
   else {assert.equal(a.fixed_source,input.fixed_source);assert.equal(a.expected_converged,input.expected_converged);}
  }
 }
});
