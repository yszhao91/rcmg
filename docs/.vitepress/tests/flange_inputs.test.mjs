import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {randomInput} from '../components/random_inputs.mjs';
import {inputControls} from '../components/lab_controls.mjs';
import {exampleNavigation} from '../components/example_navigation.mjs';

test('复杂法兰在建模目录首位，独立入口可调参数并按原操作重放',async()=>{
 const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
 const group=exampleNavigation(catalog).groups.find(g=>g.id==='modeling');
 const entry=group.entries[0],id=entry.runtime.case_id;
 assert.equal(id,'boolean-flange');
 assert.equal(entry.runtime.execution,'worker');
 assert.ok(group.entries.some(e=>e.runtime?.case_id==='solid-boolean'));
 const templates=Object.values(entry.runtime.presets);
 assert.deepEqual(templates.map(x=>[x.operation,'slot_width_m' in x]),[
  ['difference',false],['intersection',false],['union',false],['difference',true]
 ]);
 for(const input of templates){
  const controls=inputControls({entry},input);
  assert.deepEqual(controls.map(x=>x.key).sort(),Object.keys(input).sort());
  const sample=await randomInput(id,42,input,true);
  assert.deepEqual(sample,await randomInput(id,42,input,true));
  assert.equal(sample.operation,input.operation);
  for(const {key,min,max} of controls.filter(c=>c.type==='number'))assert.ok(sample[key]>=min&&sample[key]<=max);
 }
});
