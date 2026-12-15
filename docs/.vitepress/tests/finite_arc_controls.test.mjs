import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {parameterControls,replaceField} from '../components/input_fields.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
function experiment(id){
 const entry=catalog.examples.find(e=>e.runtime?.case_id===id);
 return {entry,presets:entry.runtime.presets};
}
test('切换大小弧联动扫角并保留原输入，方向分支不改扫角',()=>{
 for(const id of ['constraint-arc-length','constraint-arc-length-points','constraint-arc-sweep-angle-points']){
  const exp=experiment(id),initial=Object.values(exp.presets)[0];
  const reflex=replaceField(initial,['branch'],'reflex',exp);
  assert.ok(Math.abs(reflex.angle+initial.angle-2*Math.PI)<1e-12);
  assert.equal(initial.branch,'minor');
  assert.equal(parameterControls(exp,reflex).find(c=>c.key==='angle').min,Math.PI);
  assert.equal(replaceField(reflex,['branch'],'cw',exp).angle,reflex.angle);
  assert.ok(Math.abs(replaceField(reflex,['branch'],'minor',exp).angle-initial.angle)<1e-12);
 }
});
test('接头与距离控件只提供可求解的曲线组合',()=>{
 for(const [id,options] of [['constraint-curve-tangent',['bezier','arc-line','arc-arc']],['constraint-point-curve-distance',['line','circle','arc','ellipse','elliptic-arc','parabola','hyperbola','bezier','rational','bspline']]]){
  const exp=experiment(id);
  for(const input of Object.values(exp.presets)){
   const controls=parameterControls(exp,input);
   assert.deepEqual(controls.find(c=>c.key==='curve').options,options);
   assert.ok(options.includes(input.curve));
   assert.equal(controls.some(c=>c.key==='fraction'),id.endsWith('distance'));
  }
 }
});
test('长圆槽尺寸只在对应法兰预设中启用',()=>{
 const exp=experiment('boolean-flange');
 for(const input of Object.values(exp.presets)){
  const keys=parameterControls(exp,input).map(c=>c.key);
  assert.equal(keys.includes('slot_width_m'),'slot_width_m' in input);
  assert.equal(keys.includes('slot_pitch_m'),'slot_width_m' in input);
 }
});
test('弦长弓高与空间查询使用独立的米制输入',()=>{
 const exp=experiment('constraint-system-chord-sagitta');
 const input=Object.values(exp.presets)[0];
 const keys=parameterControls(exp,input).map(c=>c.key);
 assert.deepEqual(keys.sort(),Object.keys(input).sort());
 for(const key of ['chord_m','sagitta_m','probe_x_m','probe_y_m'])assert.ok(keys.includes(key));
});

test('自由配对预设同时开放十种原生曲线，编辑不改动原预设',()=>{
 const exp=experiment('constraint-curve-continuity');
 const input=Object.values(exp.presets).find(v=>v.curve_a==='arc' && v.curve_b==='bspline');
 const controls=parameterControls(exp,input);
 const visible=controls.filter(c=>!c.advanced&&c.key!=='iterations').slice(0,6).map(c=>c.key);
 for(const key of ['curve_a','curve_b','alignment','continuity'])assert.ok(visible.includes(key));
 for(const key of ['curve_a','curve_b']){
   const options=controls.find(c=>c.key===key).options;
   assert.equal(new Set(options).size,10);
   for(const curve of options)assert.equal(replaceField(input,[key],curve,exp)[key],curve);
 }
 assert.equal(input.curve_a,'arc');
 assert.equal(input.curve_b,'bspline');
});
