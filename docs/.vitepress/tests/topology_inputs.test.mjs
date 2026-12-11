import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {randomInput} from '../components/random_inputs.mjs';
import {parameterControls} from '../components/input_fields.mjs';
const {examples}=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('拓扑种子可重放，保留指定关联负控；作者JSON只显示真实生效的控件',async()=>{
 for(const entry of examples.filter(e=>['topo-manifold-check','topo-winding-check'].includes(e.runtime?.case_id))){
  for(const original of Object.values(entry.runtime.presets)){
   const before=structuredClone(original),a=await randomInput(entry.runtime.case_id,137,original,true),b=await randomInput(entry.runtime.case_id,137,original,true);
   assert.deepEqual(a,b);assert.deepEqual(original,before);assert.notEqual(a.height_m,original.height_m);
   for(const key of ['shape','reverse_second','split_vertex','edges','faces'])assert.deepEqual(a[key],original[key]);
  }
  const input={...Object.values(entry.runtime.presets)[0],vertices_m:[[0,0,0],[1,0,0],[0,1,0]],edges:[],faces:[]};
  assert.deepEqual(parameterControls({id:entry.runtime.case_id,entry,presets:entry.runtime.presets},input).map(c=>c.key),['normal_length_m']);
 }
});
test('合法边界坐标的随机作者变体仍留在公开Demo域内，不伪造索引或改写作者',async()=>{
 const entry=examples.find(e=>e.runtime?.case_id==='topo-manifold-check'),v={...Object.values(entry.runtime.presets)[0],vertices_m:[[-1000,1000,1000],[1000,-1000,0],[0,0,-1000]],edges:[{start:0,end:1}],faces:[]};
 for(const seed of [0,1,2,7,42,137,65535,4294967295]){
  const a=await randomInput(entry.runtime.case_id,seed,v,true);
  assert.ok(a.vertices_m.flat().every(x=>Number.isFinite(x)&&Math.abs(x)<=1000),`seed=${seed}`);
  assert.deepEqual(a.edges,v.edges);
 }
});
