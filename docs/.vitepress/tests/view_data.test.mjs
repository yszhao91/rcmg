import test from 'node:test';
import assert from 'node:assert/strict';
import { displayCoordinates, spatialData } from '../components/view_data.mjs';

test('无界线的显示截断不是几何端点，只有Owner显式返回的点能成为点标记',()=>{
 for(const demo of ['linear-domains','curve-linear-query']){
  const output={summary:{demo},scene:{dimension:2,triangles:[],labels:[],lines:[
   {points:[[-3,0,0],[4,0,0]],color:'#2963c3'},
   {points:[[-3,0,0],[4,0,0]],color:'#d56b19'},
   {points:[[0,0,0]],color:'#d56b19',points_only:true}
  ]}};
  if(demo==='curve-linear-query')output.scene.labels=[{point:[0,0,0],text:'t=0'},{point:[1,0,0],text:'curve 0.2113 / line -0.5774'},{point:[4,0,0],text:'→ +∞'}];
  const before=structuredClone(output),data=spatialData(demo,{},output);
  assert.deepEqual(data.lines.map(line=>line.dots),[false,false,true]);
  if(demo==='curve-linear-query')assert.deepEqual(data.labels.map(label=>label.text),['t=0.2113','→ +∞']);
  assert.deepEqual(output,before);
 }
 const ordinary={scene:{dimension:2,triangles:[],labels:[],lines:[{points:[[0,0,0],[1,0,0]],color:'#000'}]}};
 assert.equal(spatialData('ordinary',{},ordinary).lines[0].dots,true);
});

test('机构驱动使用固定视域，不能随构型重新缩放而使固定杆看似伸缩',()=>{
  const frame={bounds:[[-3,-3,0],[7,3,0]],scale_field:'scale'};
  const scene=x=>({dimension:2,lines:[{color:'#000',points:[[0,0,0],[4,0,0],[x,2,0]]}],triangles:[],labels:[]});
  const a=spatialData('mechanism',{scale:1},{scene:scene(4.5)},frame),b=spatialData('mechanism',{scale:1},{scene:scene(5.5)},frame);
  assert.equal(a.frameKey,b.frameKey);
  assert.deepEqual(displayCoordinates(a.points)(a.lines[0].points[1]),displayCoordinates(b.points)(b.lines[0].points[1]));
  assert.throws(()=>spatialData('mechanism',{scale:NaN},{scene:scene(4)},frame),/display frame/);
});

test('叠加只读取原始快照，始终共用范围且不改写计算回执',()=>{
  const scene=x=>({dimension:2,lines:[{color:'#00a878',points:[[0,0,0],[x,0,0]]}],triangles:[],labels:[]});
  const before=scene(4),after=scene(2),output={scene:after,frames:[{scene:before},{scene:after}],overlay_scene:before};
  const original=structuredClone(output),data=spatialData('rectangle',{},output);
  assert.equal(data.lines.length,2);assert.equal(data.lines[0].color,'#b5bdcc');
  const position=displayCoordinates(data.points);
  assert.deepEqual(position(data.lines[1].points[1]),[.5,0,0]);assert.deepEqual(output,original);
});

test('原生操作步骤共用显示范围，切换前后不改原回执或掩盖大小变化',()=>{
  const scene=x=>({dimension:2,lines:[{color:'#000000',points:[[0,0,0],[x,0,0]]}],triangles:[],labels:[]});
  const output={scene:scene(2),frames:[{scene:scene(10)},{scene:scene(2)}]};
  const original=structuredClone(output);
  const a=spatialData('constraint-distance',{},output);
  const b=spatialData('constraint-distance',{}, {...output,scene:output.frames[0].scene});
  const pa=displayCoordinates(a.points),pb=displayCoordinates(b.points);
  assert.deepEqual(pa(a.lines[0].points[1]),[.2,0,0]);
  assert.deepEqual(pb(b.lines[0].points[1]),[1,0,0]);
  assert.deepEqual(output,original);
});

test('显示坐标保留大平移下的可表示差值，接受跨指数和全重合输入', () => {
  const base = 2 ** 60, step = 256;
  const points = [[base, base, base], [base + step, base + 2 * step, base]];
  const original = structuredClone(points), position = displayCoordinates(points);
  assert.deepEqual(position(points[0]), [0, 0, 0]);
  assert.deepEqual(position(points[1]), [0.5, 1, 0]);
  assert.deepEqual(points, original);
  for (const sample of [ [[-1e308, 0, 0], [1e308, 0, 0]], [[0, 0, 0]],
    [[0, 0, 0], [Number.MIN_VALUE, 0, 0]] ]) {
    const project = displayCoordinates(sample);
    for (const point of sample) assert.ok(project(point).every(Number.isFinite));
  }
});

test('三维展示沿原回执拆点，保留 Z/W，不补算最近点或矩阵结果', () => {
  const input = { points: [[0, 0, 2], [1, 0, 2], [0, 2, 3], [1, 2, 3]] };
  const output = [0.3, 0.4, 10, 20, 30, 40, 50, 60, 0, 0];
  const data = spatialData('segments', input, output);
  assert.deepEqual(data.lines[2].points, [[10, 20, 30], [40, 50, 60]]);
  const transformed = spatialData('transform', { points: [2, 4, 6, 2] }, [4, 8, 12, 4]);
  assert.deepEqual(transformed.lines[1].points, [[4, 8, 12]]);
  assert.throws(() => spatialData('segments', input, [0, 0, NaN, 0, 0, 0, 0, 0]), /有限/);
});

test('BVH 展示使用原索引命中与三维节点，拒绝损坏的回执布局', () => {
  const input = { bounds: [0, 0, 5, 1, 1, 6], query: [0, 0, 5, 2, 2, 6] };
  const output = [1, 1, 0, 0, 0, 0, 5, 1, 1, 6, -1, -1, -1, 0];
  const original = structuredClone({ input, output });
  const data = spatialData('bvh', input, output);
  assert.equal(data.boxes.length, 3);
  assert.deepEqual(data.boxes[0].points, [[0, 0, 5], [1, 1, 6]]);
  assert.equal(data.boxes[1].color, '#bd3657');
  assert.deepEqual({ input, output }, original);
  assert.throws(() => spatialData('bvh', input, output.slice(0, -1)), /布局/);
});

test('同案例尺寸和平移变化保持原显示标尺，不能被重新归一化抵消',()=>{
 const reference=[[0,0,0],[2,1,0]],changed=[[0,0,0],[4,2,0],[1,0,0]];
 const display=displayCoordinates(changed,reference);
 assert.deepEqual(display(changed[1]),[2,1,0]);assert.deepEqual(display(changed[2]),[.5,0,0]);
 assert.deepEqual(displayCoordinates(changed)(changed[1]),[1,.5,0]);
});

test('大点集及跨指数参考框不超过JS实参数量上限',()=>{
 const points=Array.from({length:160000},(_,i)=>[i,0,i%2]);
 const before=points[159999].slice(),project=displayCoordinates(points);
 assert.deepEqual(project(points[159999]),[1,0,1/159999]);assert.deepEqual(points[159999],before);
 const wide=Array.from({length:160000},(_,i)=>[i%2?1e308:-1e308,0,0]);
 const scaled=displayCoordinates(wide);assert.deepEqual(scaled(wide[0]),[0,0,0]);assert.deepEqual(scaled(wide[1]),[1,0,0]);
});
test('编辑取点反向映射保持同一参考原点/尺度和作者数据',()=>{
 for(const points of [[[1e12,1e12,0],[1e12+0.25,1e12+1,0]],[[-1e308,0,0],[1e308,0,0]],[[0,0,0],[2,3,0]]]){
  const original=structuredClone(points),project=displayCoordinates(points);
  for(const point of points)assert.deepEqual(project.inverse(project(point)),point);
  assert.deepEqual(points,original);
 }
});
