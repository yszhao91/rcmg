// 独立输入/数值 oracle；只做测试，不提供另一套页面几何实现。
import { createRequire } from "node:module";
import assert from "node:assert/strict";
import test from "node:test";
import { verify } from "./contract.mjs";
import { segmentPresets, polygonPresets, defaultTolerance, finiteNumber, segmentInput, polygonInput } from "./demo_inputs.mjs";

const binding = createRequire(import.meta.url)("./pkg-node/rcmg_ffi.js");
test("原独立验收与四类原核拒绝保持通过", () => {
  const result = verify(binding);
  assert.equal(result.status, "passed");
  assert.equal(result.triangles, 8);
  assert.equal(result.area, 12);
});

for (const [name, squaredDistance] of Object.entries({ parallel: 4, crossing: 0, skew: 4, point: 4 })) {
  test(`真实 WASM 线段预设：${name}`, () => {
    const points = segmentPresets[name].points;
    const input = segmentInput(points, defaultTolerance);
    const pair = binding.segmentClosestPair(input.endpoints, input.tolerance);
    assert.equal(pair.length, 11);
    assert.ok([...pair].every(Number.isFinite));
    assert.ok(pair[8] <= squaredDistance && pair[9] >= squaredDistance);
    for (let line = 0; line < 2; line++) {
      const t = pair[line];
      assert.ok(t >= 0 && t <= 1);
      for (let axis = 0; axis < 3; axis++) {
        const expected = points[line * 2][axis] * (1 - t) + points[line * 2 + 1][axis] * t;
        assert.ok(Math.abs(pair[2 + line * 3 + axis] - expected) <= pair[10] + 1e-12);
      }
    }
  });
}

for (const [name, [area, count]] of Object.entries({ convex: [24, 2], concave: [18, 4], hole: [32, 8], holes: [50, 14] })) {
  test(`真实 WASM 三角化预设：${name}`, () => {
    const input = polygonInput(JSON.stringify(polygonPresets[name].rings), "1e-9", "100000");
    const indices = binding.triangulatePolygon(input.coordinates, input.ringEnds, input.tolerance, input.maxWork);
    assert.equal(indices.length, count * 3);
    const points = input.rings.flat(), used = new Set();
    let actualArea = 0;
    for (let i = 0; i < indices.length; i += 3) {
      const [a, b, c] = [...indices.slice(i, i + 3)].map(index => {
        assert.ok(index < points.length);
        used.add(index);
        return points[index];
      });
      const signedArea = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2;
      assert.ok(signedArea > 0);
      actualArea += signedArea;
      const center = [(a[0] + b[0] + c[0]) / 3, (a[1] + b[1] + c[1]) / 3];
      for (const hole of input.rings.slice(1)) {
        const xs = hole.map(p => p[0]), ys = hole.map(p => p[1]);
        assert.ok(!(center[0] > Math.min(...xs) && center[0] < Math.max(...xs)
          && center[1] > Math.min(...ys) && center[1] < Math.max(...ys)), "三角形重心不得落在预设矩形孔内");
      }
    }
    assert.equal(actualArea, area);
    assert.equal(used.size, points.length);
  });
}

test("纯输入检查拒绝空白、非有限值、非数值对象和错误维数", () => {
  for (const value of ["", " ", "NaN", Infinity, null, true, {}, []]) {
    assert.throws(() => finiteNumber(value, "值"));
  }
  assert.equal(finiteNumber("1e-9", "值"), 1e-9);
  assert.throws(() => segmentInput([[0, 0, 0]], defaultTolerance));
  assert.throws(() => segmentInput(segmentPresets.skew.points, [-1, 1, 1, 1]));
  assert.throws(() => segmentInput(segmentPresets.skew.points, [1, 1, 1]));
});

test("纯JSON/环/容差/预算准入拒绝且不静默变换原输入", () => {
  for (const text of ["{", "[]", "null", "[[[0,0],[1,0]]]", '[[[0,0],[1,0],["2",1]]]', "[[[0,0],[1,0],[1e309,1]]]"]) {
    assert.throws(() => polygonInput(text, 1e-9, 100000));
  }
  const text = JSON.stringify(polygonPresets.convex.rings);
  for (const budget of ["", -1, 0.5, 1_000_001, 2 ** 32, Infinity]) {
    assert.throws(() => polygonInput(text, 1e-9, budget));
  }
  for (const tolerance of [0, -1, "", Infinity]) assert.throws(() => polygonInput(text, tolerance, 100000));
  assert.throws(() => polygonInput(JSON.stringify([Array.from({ length: 257 }, (_, i) => [i, i])]), 1e-9, 100000));
  const input = polygonInput(text, 1e-9, 100000);
  assert.deepEqual(input.rings, polygonPresets.convex.rings);
  assert.deepEqual([...input.ringEnds], [4]);
});

test("真实预算拒绝后仍可提高预算并成功重试", () => {
  const input = polygonInput(JSON.stringify(polygonPresets.holes.rings), 1e-9, 0);
  assert.throws(() => binding.triangulatePolygon(input.coordinates, input.ringEnds, input.tolerance, input.maxWork), /WorkBudgetExceeded/);
  assert.equal(binding.triangulatePolygon(input.coordinates, input.ringEnds, input.tolerance, 100000).length, 42);
});
