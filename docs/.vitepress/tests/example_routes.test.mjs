import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {examplePath,legacyExample,scenarios,validateRoutes} from '../example_routes.mjs';
import {randomInput} from '../components/random_inputs.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('全部原入口和输入情形各有唯一页面，情形引用原预设，不另存输入或冒充新算法',()=>{
 const paths=validateRoutes(catalog),variants=catalog.examples.flatMap(scenarios);
 // 保住已验基线，新增入口不必修改写死的总数；每项身份与真实路由仍逐一核对。
 assert.ok(catalog.examples.length>=190);assert.ok(variants.length>=451);
 assert.equal(paths.size,catalog.examples.length+variants.length);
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

test('曲线偏移种子改变真实控制点和距离，但保留拒绝情形与原参数域',async()=>{
 const entries=catalog.examples.filter(e=>e.runtime?.case_id?.startsWith('curve-offset-'));
 for(const e of entries)for(const input of Object.values(e.runtime.presets)){
  const a=await randomInput(e.runtime.case_id,42,input),b=await randomInput(e.runtime.case_id,137,input);
  assert.deepEqual(a,await randomInput(e.runtime.case_id,42,input));assert.notDeepEqual(a.control_points_m,b.control_points_m);
  for(const key of ['native_domain','sampling','max_depth','max_output_points','max_evaluations'])assert.deepEqual(a[key],input[key]);
  if(e.runtime.case_id==='curve-offset-spatial'&&input.control_points_m.every(p=>p[0]===0&&p[1]===0))assert.ok(a.control_points_m.every(p=>p[0]===0&&p[1]===0));
 }
});
