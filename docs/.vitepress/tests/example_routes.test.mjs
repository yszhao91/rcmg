import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {examplePath,legacyExample,scenarios,validateRoutes} from '../example_routes.mjs';
import {randomInput} from '../components/random_inputs.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('148原入口和231输入情形各有唯一页面，情形引用原预设，不另存输入或冒充新算法',()=>{
 const paths=validateRoutes(catalog);assert.equal(catalog.examples.length,148);assert.equal(paths.size,379);
 assert.equal(catalog.examples.flatMap(scenarios).length,231);
 for(const entry of catalog.examples){
  assert.ok(paths.has(examplePath(entry)));
  for(const scenario of scenarios(entry)){assert.ok(!Object.hasOwn(scenario,'input'));assert.ok(Object.hasOwn(entry.runtime.presets,scenario.preset));}
 }
 const original=legacyExample(catalog,'#segments');assert.equal(original.id,'web_segment_pair');assert.equal(examplePath(original),'/examples/web_segment_pair.html');
 const bad=structuredClone(catalog);bad.examples.find(e=>scenarios(e).length).input_scenarios.pop();assert.throws(()=>validateRoutes(bad),/Every preset/);
});
test('偏移情形随机化保留模式、正负距离、原路径结构和连接方式，并能按种子复现',async()=>{
 const entry=catalog.examples.find(e=>e.runtime?.case_id==='polygon-offset');
 for(const template of Object.values(entry.runtime.presets)){
  const a=await randomInput('polygon-offset',42,template,true),b=await randomInput('polygon-offset',42,template,true),other=await randomInput('polygon-offset',137,template,true);
  assert.deepEqual(a,b);assert.notDeepEqual(a,other);
  for(const key of ['mode','join','cap','fill_rule'])assert.equal(a[key],template[key]);
  assert.equal(Math.sign(a.distance_m),Math.sign(template.distance_m));assert.deepEqual(a.paths_m.map(p=>p.length),template.paths_m.map(p=>p.length));
 }
});
test('材料操作和曲线族页面随机化不切换到另一种算法选项',async()=>{
 for(const id of ['polygon-material','parametric-native']){
  const entry=catalog.examples.find(e=>e.runtime?.case_id===id);
  for(const template of Object.values(entry.runtime.presets)){
   const value=await randomInput(id,7,template,true);
   if(id==='polygon-material'){assert.equal(value.operation,template.operation);assert.equal(value.fill_rule,template.fill_rule);assert.deepEqual(value.subject.map(p=>p.length),template.subject.map(p=>p.length));}
   else{assert.equal(value.family,template.family);assert.equal(value.origin_m,template.origin_m);}
  }
 }
});
