// 独立解析 oracle：执行生成的真实 WASM；这里不提供第二套演示算法。
import assert from 'node:assert/strict';
import test from 'node:test';
import { createRequire } from 'node:module';
import './check-planar.mjs';
import './check-delaunay.mjs';
import {checkVoronoi} from './check-voronoi.mjs';
import {checkOffset} from './check-offset.mjs';

const api = createRequire(import.meta.url)('./pkg-node/rcmg_ffi.js');
checkVoronoi(api,test);
checkOffset(api,test);
const array = values => new Float64Array(values);
const identity = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const controls = [0, 0, 0, 0, 4, 2, 4, 4, 2, 4, 0, 0];
const boxes = [-3, 0, 0, -1, 1, 1, 0, 0, 0, 1, 1, 1, 4, 0, 0, 5, 1, 1];
const query = [1, 0, 0, 4, 1, 1];
const tolerance = array([1e-10, 1e-12, 0]);
const finite = values => assert.ok([...values].every(Number.isFinite));
const close = (actual, expected, tolerance = 1e-9) => assert.ok(Math.abs(actual - expected) <= tolerance,
  `${actual} != ${expected} ± ${tolerance}`);

test('五个新增导出保留原两个接口', () => {
  for (const name of ['transformPoints4', 'sampleBezier3', 'queryBvh', 'isolatePolynomialRoots',
    'samplePolynomial', 'segmentClosestPair', 'triangulatePolygon']) assert.equal(typeof api[name], 'function', name);
});

test('矩阵列布局、位置/方向和反向新输入：真实 f64 TypedArray', () => {
  const matrix = array([2, 0, 0, 0, 0, 3, 0, 0, 0, 0, 4, 0, 5, -7, 11, 1]);
  const points = array([1, 2, 3, 1, 1, 2, 3, 0]);
  const before = [...points];
  const original = api.transformPoints4(matrix, points, 34);
  assert.ok(original instanceof Float64Array);
  assert.deepEqual([...original], [7, -1, 23, 1, 2, 6, 12, 0]);
  matrix[12] = -5;
  const changed = api.transformPoints4(matrix, points, 34);
  assert.deepEqual([...changed], [-3, -1, 23, 1, 2, 6, 12, 0]);
  assert.equal(original[0], 7, '后续WASM调用不得改写已返回数组');
  assert.deepEqual([...points], before, '输入数组不得被写入');
  assert.deepEqual([...api.transformPoints4(array(identity), changed, 34)], [...changed]);
});

test('矩阵非法/预算拒绝后恢复，溢出不伪装有限结果', () => {
  const point = array([1, 2, 3, 1]);
  assert.throws(() => api.transformPoints4(array(identity), point, 0), /WorkBudgetExceeded/);
  assert.throws(() => api.transformPoints4(array(identity.slice(1)), point, 100), /ExpectedMatrix4/);
  assert.throws(() => api.transformPoints4(array(identity), array([NaN, 0, 0, 1]), 100), /NonFiniteData/);
  const overflow = [...identity]; overflow[0] = Number.MAX_VALUE;
  assert.throws(() => api.transformPoints4(array(overflow), array([2, 0, 0, 1]), 100), /NonFiniteData/);
  assert.deepEqual([...api.transformPoints4(array(identity), point, 100)], [...point]);
});

test('三次曲线解析点、端点、反向控制点和大坐标 f64 精度', () => {
  const parameters = array([0, 0.25, 0.5, 1]);
  const original = api.sampleBezier3(array(controls), parameters, 100);
  assert.deepEqual([...original], [0, 0, 0, 0.625, 2.25, 1.125, 2, 3, 1.5, 4, 0, 0]);
  const reverse = controls.slice(9).concat(controls.slice(6, 9), controls.slice(3, 6), controls.slice(0, 3));
  assert.deepEqual([...api.sampleBezier3(array(reverse), array([0, 1]), 100)], [4, 0, 0, 0, 0, 0]);
  const translated = controls.map((value, index) => value + (index % 3 === 0 ? 33_554_433 : 0));
  assert.deepEqual([...api.sampleBezier3(array(translated), array([0.5]), 100)], [33_554_435, 3, 1.5]);
  assert.equal(original[3], 0.625);
});

test('曲线非法域、非有限/样本数量/预算拒绝后重试', () => {
  assert.throws(() => api.sampleBezier3(array(controls), array([-0.1]), 100), /OutsideDomain/);
  assert.throws(() => api.sampleBezier3(array(controls), array([Infinity]), 100), /NonFiniteData/);
  assert.throws(() => api.sampleBezier3(array(controls), new Float64Array(65537), 1_000_000), /SampleCapacity/);
  assert.throws(() => api.sampleBezier3(array(controls), array([0.5]), 0), /WorkBudgetExceeded/);
  assert.deepEqual([...api.sampleBezier3(array(controls), array([0.5]), 100)], [2, 3, 1.5]);
});

test('BVH节点结构/原点源及包含接触的命中，改查询不能沿用旧命中', () => {
  const output = api.queryBvh(array(boxes), array(query), 100, 100);
  finite(output);
  assert.equal(output[0], 5); assert.equal(output[1], 2);
  assert.deepEqual([...output.slice(4, 10)], [-3, 0, 0, 5, 1, 1]);
  const leafIds = [];
  for (let i = 0; i < output[0]; i++) {
    const node = output.slice(4 + i * 9, 13 + i * 9);
    if (node[8] >= 0) {
      leafIds.push(node[8]);
      assert.deepEqual([...node.slice(0, 6)], boxes.slice(node[8] * 6, node[8] * 6 + 6));
      assert.deepEqual([...node.slice(6, 8)], [-1, -1]);
    } else for (const child of node.slice(6, 8)) assert.ok(Number.isInteger(child) && child > i && child < output[0]);
  }
  assert.deepEqual(leafIds.sort((a, b) => a - b), [0, 1, 2]);
  assert.deepEqual([...output.slice(49)], [1, 2]);
  const changed = api.queryBvh(array(boxes), array([20, 20, 20, 21, 21, 21]), 100, 100);
  assert.equal(changed[1], 0); assert.equal(changed.length, 49);
  assert.deepEqual([...output.slice(49)], [1, 2]);
});

test('BVH不静默窄化、不截断预算，拒绝后与空索引均真实恢复', () => {
  const invalid = [...boxes]; invalid[0] = 0.1;
  assert.throws(() => api.queryBvh(array(invalid), array(query), 100, 100), /ExactBoundedF32/);
  assert.throws(() => api.queryBvh(array(boxes), array(query), 0, 100), /Nodes/);
  assert.throws(() => api.queryBvh(array(boxes), array(query), 100, 1), /Candidates/);
  assert.throws(() => api.queryBvh(array([]), array([NaN, 0, 0, 1, 1, 1]), 0, 0), /ExactBoundedF32/);
  assert.deepEqual([...api.queryBvh(array([]), array(query), 0, 0)], [0, 0, 0, 0]);
  assert.equal(api.queryBvh(array(boxes), array(query), 100, 100)[1], 2);
});

test('多项式采样/隔离三个已知根，改为无根后不残留旧区间', () => {
  const coefficients = array([-6, 11, -6, 1]);
  assert.deepEqual([...api.samplePolynomial(coefficients, array([0, 1, 1.5, 2, 3, 4]), 100)], [-6, 0, 0.375, 0, 0, 6]);
  const output = api.isolatePolynomialRoots(coefficients, array([0, 4]), tolerance, 128);
  assert.equal(output[0], 0); assert.equal(output[1], 3); assert.equal(output[3], 3);
  for (let i = 0; i < 3; i++) {
    const [lo, hi, estimate, residual, multiplicity] = output.slice(4 + 5 * i, 9 + 5 * i);
    assert.ok(lo <= i + 1 && hi >= i + 1); close(estimate, i + 1);
    assert.ok(residual <= 1e-9); assert.equal(multiplicity, 1);
  }
  const empty = api.isolatePolynomialRoots(array([1, 0, 1]), array([-2, 2]), tolerance, 128);
  assert.deepEqual([...empty], [0, 0, 0, 0]);
  assert.equal(output[1], 3);
});

test('根深度限制明确不收敛，合法提高深度后恢复', () => {
  const limited = api.isolatePolynomialRoots(array([-2, 0, 1]), array([0, 2]), tolerance, 1);
  assert.equal(limited[0], 1); assert.equal(limited[1], 1);
  assert.ok(limited[5] - limited[4] > tolerance[0]);
  const complete = api.isolatePolynomialRoots(array([-2, 0, 1]), array([0, 2]), tolerance, 128);
  assert.equal(complete[0], 0); close(complete[6], Math.SQRT2);
  assert.equal(limited[0], 1);
});

test('求根非法、零多项式和采样溢出/预算不转换为空根成功', () => {
  assert.throws(() => api.isolatePolynomialRoots(array([0]), array([0, 2]), tolerance, 128), /ZeroPolynomial/);
  assert.throws(() => api.isolatePolynomialRoots(array([1, 1]), array([2, 0]), tolerance, 128), /InvalidInterval/);
  assert.throws(() => api.isolatePolynomialRoots(array([1, 1]), array([0, 2]), tolerance, 0), /RootDepthCapacity/);
  assert.throws(() => api.samplePolynomial(array([Number.MAX_VALUE, Number.MAX_VALUE]), array([2]), 100), /NonFiniteData/);
  assert.throws(() => api.samplePolynomial(array([1, 1]), array([2]), 0), /WorkBudgetExceeded/);
  assert.deepEqual([...api.samplePolynomial(array([1, 1]), array([2]), 100)], [3]);
});
