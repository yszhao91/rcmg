import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {randomInput} from '../components/random_inputs.mjs';
import {inputControls} from '../components/lab_controls.mjs';
import {spatialData} from '../components/view_data.mjs';
import {resultFacts} from '../components/lab_guides.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('three independent registration/odometry entries have actual editable and repeatable inputs',async()=>{
 for(const id of ['registration-icp','registration-ndt','odometry-rigid']){
  const entry=catalog.examples.find(e=>e.entry_selector===id),template=Object.values(entry.runtime.presets)[0];
  const controls=inputControls({entry},template);assert.ok(controls.length>=3);
  for(const c of controls)assert.ok(c.key in template);
  const a=await randomInput(id,42,template),b=await randomInput(id,42,template),c=await randomInput(id,43,template);
  assert.deepEqual(a,b);assert.notDeepEqual(a,c);assert.notDeepEqual(a,template);
 }
});
test('point cloud batches remain points even when there are more than sixteen samples',()=>{
 const p=Array.from({length:30},(_,i)=>[i,0,0]);
 const data=spatialData('registration-icp',{}, {scene:{dimension:3,lines:[{points:p,color:'#285ed0',points_only:true}],triangles:[]}});
 assert.equal(data.lines[0].points_only,true);assert.equal(data.lines[0].dots,true);
});
test('numeric odometry step count is not interpreted as an array of solver steps',()=>{
 assert.doesNotThrow(()=>resultFacts({steps:4,positions_m:[[0,0,0]]}));
});
