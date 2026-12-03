// 仅用于跨目标回执核对；独立数学 oracle 仍在 Rust 契约测试中。
import assert from 'node:assert/strict';
export function compareResults(actual, expected, path = '') {
  if (typeof expected === 'number') {
    assert.ok(Number.isFinite(actual) && Math.abs(actual - expected) <= 1e-5 * Math.max(1, Math.abs(expected)), `${path}: ${actual} != ${expected}`);
  } else if (expected && typeof expected === 'object') {
    assert.deepEqual(Object.keys(actual), Object.keys(expected), path);
    for (const key of Object.keys(expected)) compareResults(actual[key], expected[key], `${path}/${key}`);
  } else assert.equal(actual, expected, path);
}
