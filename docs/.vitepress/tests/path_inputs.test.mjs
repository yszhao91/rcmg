// 路径网页输入必须可重放、不污染预设，并保持解析夹具的米制区间；不复制站位算法。
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { randomInput } from '../components/random_inputs.mjs';

const catalog = JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
const presets = catalog.examples.find(entry => entry.id === 'showcase-polyline-stationing').runtime.presets;

test('路径种子输入可重放，默认夹具和距离区间保持有效',async () => {
  for (const [name,input] of Object.entries(presets)) {
    const original = structuredClone(input);
    const a = await randomInput('polyline-stationing',42,input);
    assert.deepEqual(a,await randomInput('polyline-stationing',42,input));
    assert.notDeepEqual(a,await randomInput('polyline-stationing',43,input));
    assert.deepEqual(input,original);
    assert.notDeepEqual(a.points_m,input.points_m);
    // 原始x或y方向差就是此解析夹具的一条整段，不靠求解器结果倒推期望。
    const axis = name === 'Bent path' ? 0 : 1;
    const scale = (a.points_m[axis+3]-a.points_m[axis])/3;
    const total = (name === 'Bent path' ? 7 : 17)*scale;
    assert.ok(scale >= .5 && scale <= 4);
    assert.ok(a.start_m >= 0 && a.start_m < a.end_m && a.end_m <= total);
    assert.ok(Math.abs(a.start_m/input.start_m-scale) < 1e-12);
    assert.ok(Math.abs(a.end_m/input.end_m-scale) < 1e-12);
    assert.ok(Number.isInteger(a.segments) && a.segments >= 3 && a.segments <= 64);
  }
});
