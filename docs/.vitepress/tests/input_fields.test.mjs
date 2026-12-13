import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {parameterControls,replaceField,inputChanges,sliderBounds,advancedControl} from '../components/input_fields.mjs';
import {exampleCode} from '../components/code_examples.mjs';

test('正式笔划闭线隐藏端帽、非尖角隐藏尖长比，不由通用字段扫描重新加回',()=>{
 const controls=parameterControls({id:'planar-stroke-api',presets:{}},{shape:'rectangle',width_m:8,height_m:5,closed:true,cap:2,join:1,miter_limit:2,half_width_m:.5,tolerance_m:1e-9});
 assert.ok(!controls.some(c=>['cap','miter_limit','shape'].includes(c.key)));
 assert.ok(controls.some(c=>c.key==='closed'&&c.type==='checkbox'));
 assert.ok(controls.some(c=>c.key==='join'&&c.optionLabels[1]==='斜角 Bevel'));
});
test('正式自定义复制接口保JSON枚举/布尔，但非有限数不能静默序列化为null',()=>{
 const experiment={code:JSON.stringify},input={shape:'rectangle',closed:true,half_width_m:.5};
 assert.equal(exampleCode(experiment,input),JSON.stringify(input));
 assert.throws(()=>exampleCode(experiment,{...input,half_width_m:Infinity}),/Finite JSON/);
});
test('点、矩阵嵌套编辑只改选定值，不改预设或邻居数据、不窄化f64',()=>{
 const input={points:[[1e9+.125,0,0],[2,3,4]],matrix:[1,0,0,1]};const before=structuredClone(input);
 const next=replaceField(input,['points','0','1'],.1234567890123456);
 assert.deepEqual(input,before);assert.equal(next.points[0][1],.1234567890123456);assert.deepEqual(next.points[1],input.points[1]);
 assert.deepEqual(inputChanges(input,next).map(row=>row.path),['points.0.1']);
});
test('所有当前showcase预设都有普通或结构化参数入口，条件隐藏不重复冒出',async()=>{
 const {examples}=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
 let cases=0,presets=0;
 for(const entry of examples.filter(e=>e.runtime?.kind==='showcase')){
  for(const input of Object.values(entry.runtime.presets)){
   const controls=parameterControls({id:entry.id,entry,presets:entry.runtime.presets},input);
   assert.equal(new Set(controls.map(c=>c.key)).size,controls.length,entry.id);
   assert.ok(controls.length||Object.values(input).some(v=>v&&typeof v==='object'),entry.id);presets++;
   if(entry.runtime.case_id==='polygon-offset'&&input.mode!=='open-stroke')assert.ok(!controls.some(c=>c.key==='cap'));
  }cases++;
 }
 const expected=examples.filter(e=>e.runtime?.kind==='showcase');
 assert.ok(cases>=170);assert.ok(presets>=502);
 assert.equal(cases,expected.length);
 assert.equal(presets,expected.reduce((n,e)=>n+Object.keys(e.runtime.presets).length,0));
});
test('滑块只使用明确的案例参数范围，不为未知字段编造合法域',()=>{
 assert.equal(sliderBounds({key:'custom'},3),null);
 assert.equal(sliderBounds({key:'max_work',min:1,max:1e7,step:1},100),null);
 assert.deepEqual(sliderBounds({key:'distance_m',min:-5,max:5,step:.05},1),{min:-5,max:5,step:.05});
});
test('三维圆柱案例不显示其它布尔案例专用的角度、刀具数与位置关系',()=>{
 const controls=parameterControls({id:'boolean-exact-cylinder',presets:{}},{scale:1,radius:.3,operation:'difference',angle:.4,cutters:2,relation:'overlap'});
 assert.deepEqual(controls.map(c=>c.key),['scale','radius','operation']);
});

test('曲线偏移切换策略时隐藏不适用参数，实际结构和随机输入仍可编辑',async()=>{
 const {examples}=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
 const entry=examples.find(e=>e.id==='showcase-curve-offset-planar'),input=structuredClone(Object.values(entry.runtime.presets)[0]);input.sampling='uniform';
 const controls=parameterControls({id:entry.id,entry,presets:entry.runtime.presets},input);
 for(const key of ['chord_tolerance_m','initial_segments','max_depth'])assert.ok(!controls.some(c=>c.key===key));
 assert.ok(controls.some(c=>c.key==='sample_points'));
});

test('偏移主面板只保留距离/采样/弦差，资源和深度归高级；其它控件沿原规则',async()=>{
 const {examples}=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));const entry=examples.find(e=>e.id==='showcase-curve-offset-planar');const input=Object.values(entry.runtime.presets)[0];
 const controls=parameterControls({id:entry.id,entry,presets:entry.runtime.presets},input);
 assert.deepEqual(controls.filter(c=>!advancedControl(c)).map(c=>c.key),['distance_m','sampling','chord_tolerance_m']);
 assert.equal(sliderBounds(controls.find(c=>c.key==='max_output_points'),input.max_output_points),null);
 assert.ok(sliderBounds(controls.find(c=>c.key==='chord_tolerance_m'),input.chord_tolerance_m));
 assert.equal(advancedControl({key:'iterations'}),true);
});
