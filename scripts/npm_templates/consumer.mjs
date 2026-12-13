// 从已离线安装的tgz消费；独立解析预期，不引用仓内源码或其他演示运行时。
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import * as esm from '@PACKAGE@';
import * as explicitNode from '@PACKAGE@/node';
import init, * as web from '@PACKAGE@/web';
import {verifyRelease2} from './release2_checks.mjs';
const require = createRequire(import.meta.url), cjs = require('@PACKAGE@');
const f = values => new Float64Array(values);
const names = @API_NAMES@;
for (const name of names) {
  assert.equal(esm[name], cjs[name], 'ESM/CJS必须复用同一函数和WASM实例');
  assert.equal(esm[name], explicitNode[name]);
}
assert.deepEqual(Object.keys(esm).sort(), [...names].sort());
await init({ module_or_path: readFileSync(require.resolve('@PACKAGE@/web/rcmg_ffi_bg.wasm')) });
function verify(api) {
  assert.deepEqual([...api.samplePolynomial(f([1, 2]), f([3]), 32)], [7]);
  const pair = api.segmentClosestPair(f([0,0,0,1,0,0,0,2,0,1,2,0]), f([1e-6,1e-12,1e-8,1e-10]));
  assert.ok(pair[8] <= 4 && pair[9] >= 4);
  const triangles = api.triangulatePolygon(f([0,0,2,0,2,2,0,2]), new Uint32Array([4]), 1e-9, 10000);
  assert.equal(triangles.length, 6); assert.deepEqual([...new Set(triangles)].sort(), [0,1,2,3]);
  assert.deepEqual([...api.transformPoints4(f([1,0,0,0,0,1,0,0,0,0,1,0,2,3,4,1]), f([1,2,3,1]), 100)], [3,5,7,1]);
  assert.deepEqual([...api.sampleBezier3(f([0,0,0,0,4,2,4,4,2,4,0,0]), f([0.5]), 100)], [2,3,1.5]);
  const bvh = api.queryBvh(f([0,0,0,1,1,1,4,0,0,5,1,1]), f([1,0,0,2,1,1]), 100,100);
  assert.deepEqual([...bvh.slice(4 + bvh[0] * 9)], [0]);
  const roots = api.isolatePolynomialRoots(f([-2,0,1]), f([0,2]), f([1e-10,1e-12,0]), 128);
  assert.equal(roots[0], 0); assert.ok(Math.abs(roots[6] - Math.SQRT2) < 1e-9);
  assert.equal(api.isolatePolynomialRoots(f([-2,0,1]), f([0,2]), f([1e-10,1e-12,0]), 1)[0], 1);
  assert.throws(() => api.samplePolynomial(f([1,2]), f([3]), 0), /WorkBudgetExceeded/);
  assert.deepEqual([...api.samplePolynomial(f([1,2]), f([-3]), 32)], [-5]);
}
verify(esm); verify(cjs); verify(web);
const release2=names.includes('DelaunayGraph')?[esm,cjs,web].map(verifyRelease2):[];
console.log(JSON.stringify({status:'passed', apis:names.length, modes:['node-esm','node-cjs','web-explicit-bytes'],
  release2,package_json:require.resolve('@PACKAGE@/package.json'), wasm:require.resolve('@PACKAGE@/web/rcmg_ffi_bg.wasm')}));
