import test from 'node:test';
import assert from 'node:assert/strict';
import { displayCoordinates, spatialData } from '../components/view_data.mjs';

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
