import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {randomInput} from '../components/random_inputs.mjs';
import {inputControls} from '../components/lab_controls.mjs';
import {exampleNavigation} from '../components/example_navigation.mjs';

test('工程装配独立入口保留所有米制尺寸、跨数与随机参数',async()=>{
 const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
 const group=exampleNavigation(catalog).groups.find(g=>g.id==='modeling');
 for(const id of ['civil-portal','civil-pier','civil-viaduct']){
  const entry=group.entries.find(e=>e.runtime?.case_id===id);
  assert.equal(entry.runtime.execution,'worker');
  const [input]=Object.values(entry.runtime.presets);
  const controls=inputControls({entry},input);
  assert.deepEqual(controls.map(x=>x.key).sort(),Object.keys(input).sort());
  for(let seed=0;seed<32;seed++){
   const sample=await randomInput(id,seed,input,true);
   assert.deepEqual(Object.keys(input).sort(),Object.keys(sample).sort());
   for(const c of controls){
    if(c.type==='select'){assert.ok(c.options.includes(sample[c.key]));continue;}
    assert.ok(sample[c.key]>=c.min&&sample[c.key]<=c.max,c.key);
    if(c.key==='span_count')assert.ok(Number.isInteger(sample[c.key]));
   }
  }
 }
});
