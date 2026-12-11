import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {parameterControls,advancedControl} from '../components/input_fields.mjs';
import {randomInput} from '../components/random_inputs.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('切分和截取分别有独立页面和原生参数，种子变化真实可重放',async()=>{
 for(const id of ['curve-split','curve-trim']){
  const entry=catalog.examples.find(e=>e.runtime?.case_id===id);assert.equal(entry.input_scenarios.length,4);
  for(const input of Object.values(entry.runtime.presets)){
   const keys=parameterControls({entry,presets:entry.runtime.presets},input).filter(c=>!advancedControl(c)).map(c=>c.key);
   for(const key of ['family','first_fraction','origin_m','scale_m'])assert.ok(keys.includes(key),key);
   if(id==='curve-trim'||input.family==='circle')assert.ok(keys.includes('second_fraction'));
   else assert.ok(!keys.includes('second_fraction'));
   if(id==='curve-trim')assert.ok(!keys.includes('display_separation'));
   const a=await randomInput(id,42,input),b=await randomInput(id,137,input);assert.deepEqual(a,await randomInput(id,42,input));assert.notDeepEqual(a,b);assert.equal(a.family,input.family);assert.ok(a.first_fraction<a.second_fraction);
  }
 }
});
