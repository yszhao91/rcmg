import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {exampleDirectory} from '../components/example_directory.mjs';
import {inputControls} from '../components/lab_controls.mjs';
import {constraintObservations} from '../components/constraint_guides.mjs';
import {labGuide} from '../components/lab_guides.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));

test('专用曲线说明不被通用约束说明覆盖',()=>{
  const entry=catalog.examples.find(e=>e.id==='showcase-constraint-point-on-curve');
  const guide=labGuide({entry});
  assert.match(guide.observe,/parameter模式固定曲线和目标点/);
  assert.match(guide.experiment,/bspline-repeated/);
  const fallback=catalog.examples.find(e=>e.id==='showcase-constraint-parallel');
  if(fallback) assert.match(labGuide({entry:fallback}).observe,/平行/);
});
test('52 种原生约束均有专属观察说明，组合系统不冒充单个约束',()=>{
  const entries=catalog.examples.filter(e=>e.constraint_variants?.length===1);
  const variants=new Set(entries.flatMap(e=>e.constraint_variants));
  assert.equal(variants.size,52);
  assert.deepEqual(new Set(Object.keys(constraintObservations)),variants);
  for(const key of variants) assert.ok(constraintObservations[key],key);
});
test('全部示例按任务唯一归类，分类无空壳，过滤仍保留原归属',()=>{
  const groups=exampleDirectory(catalog),ids=groups.flatMap(g=>g.entries.map(e=>e.id));
  assert.equal(ids.length,catalog.examples.length);assert.equal(new Set(ids).size,ids.length);
  assert.equal(groups.length,11);
  const workflows=catalog.examples.filter(e=>e.presentation_tier==='workflow');
  assert.equal(workflows.length,6);assert.equal(new Set(workflows.map(e=>e.showcase_order)).size,6);
  const rect=catalog.examples.find(e=>e.id==='showcase-constraint-system-rectangle');
  assert.equal(exampleDirectory(catalog,[rect])[0].id,'constraints');
  assert.throws(()=>exampleDirectory({...catalog,examples:[{id:'missing'}]}),/Unclassified/);
});
test('参数控件按原合同分配，不为无关算子显示同名错误预算',()=>{
  const experiment={entry:{runtime:{case_id:'constraint-system-rectangle'}}};
  const value={iterations:200,angle:.8,target_width_m:3,target_height_m:1};
  assert.deepEqual(inputControls(experiment,value).map(c=>c.key),['target_width_m','target_height_m','iterations']);
  assert.deepEqual(inputControls({id:'loop-subdivision'},value),[]);
  const rect=catalog.examples.find(e=>e.id==='showcase-constraint-system-rectangle');
  const rectControls=inputControls({entry:rect},Object.values(rect.runtime.presets)[0]);
  assert.ok(rectControls.every(control=>!['branch','continuity','angle'].includes(control.key)));
  const cutter={entry:{runtime:{case_id:'boolean-exact-rotated'}}};
  const actual=inputControls(cutter,{angle:.4,cutters:2,relation:'overlap'});
  assert.deepEqual(actual.map(c=>c.key),['angle']);assert.equal(actual[0].max,1);
});
