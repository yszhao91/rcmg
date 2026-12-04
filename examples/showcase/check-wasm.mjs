// 原生与 WASM 执行同一目录中的每份预设；独立数值 oracle 在 Rust contracts 中。
import { readFile, writeFile } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { resolve, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';
import { compareResults } from './compare-results.mjs';
const here = dirname(fileURLToPath(import.meta.url)), args = {};
for (let i = 2; i < process.argv.length; i += 2) args[process.argv[i].slice(2)] = process.argv[i + 1];
if (!args.native || !args.report) throw new Error('Use --native <current CLI executable> --report <JSON>');
// 可指定本次构建产物，避免验收尚未完成就覆盖已发布的pkg。
const pkg = args.pkg ? resolve(args.pkg) : resolve(here, 'pkg');
const api = await import(pathToFileURL(resolve(pkg, 'rcmg_showcase.js')).href);
await api.default({ module_or_path: await readFile(resolve(pkg, 'rcmg_showcase_bg.wasm')) });
const catalog = JSON.parse(await readFile(resolve(here, '../../docs/examples/catalog.json'), 'utf8'));
const records = [];
for (const entry of catalog.examples.filter(entry => entry.runtime?.kind === 'showcase')) {
  for (const [preset, input] of Object.entries(entry.runtime.presets)) {
    const native = spawnSync(resolve(args.native), [entry.runtime.case_id, JSON.stringify(input)], { encoding: 'utf8' });
    assert.equal(native.status, 0, native.stderr);
    const expected = JSON.parse(native.stdout), actual = JSON.parse(api.runExample(entry.runtime.case_id, JSON.stringify(input)));
    compareResults(actual, expected, `${entry.id}/${preset}`);
    records.push({ id: entry.id, preset, input, native: expected, wasm: actual });
  }
}
assert.throws(() => api.runExample('solid-boolean', '{"operation":"unsupported"}'));
assert.throws(() => api.runExample('unknown-example', '{}'));
for(const ids of [[],[4294967297],[-1],[1.5]]) {
  const template=catalog.examples.find(e=>e.runtime?.case_id==='constraint-system-local-region');
  const input={...Object.values(template.runtime.presets)[0],affected_entities:ids};
  assert.throws(()=>api.runExample('constraint-system-local-region',JSON.stringify(input)));
}
assert.throws(() => api.runExample('integration', ' '.repeat(65537)));
// 物理错误合同必须穿过实际WASM边界，不能只有原生Rust负控。
const physics = catalog.examples.find(e => e.runtime?.case_id === 'physics-body-data');
for (const input of Object.values(physics.runtime.presets)) {
  const badRotation = structuredClone(input); badRotation.rotation_xyzw = [0,0,0,2];
  assert.throws(() => api.runExample('physics-body-data', JSON.stringify(badRotation)));
  if(input.kind === 'heightfield') {
    const badCount = structuredClone(input); badCount.heights.pop();
    assert.throws(() => api.runExample('physics-body-data', JSON.stringify(badCount)));
  }
  assert.doesNotThrow(() => api.runExample('physics-body-data', JSON.stringify(input)));
}
const registry = JSON.parse(api.capabilityCatalog());
for (const entry of catalog.examples) for (const id of entry.capability_ids || []) assert.ok(registry.some(row => row.id === id), `${entry.id}: ${id}`);
await writeFile(resolve(args.report), JSON.stringify({ status: 'passed',
  scope: 'All new catalog presets, native vs WASM; tolerances 1e-5, independent numerical tests remain separate',
  cases: new Set(records.map(record => record.id)).size, presets: records.length, registered_families: registry.length, records }, null, 2) + '\n', 'utf8');
console.log(JSON.stringify({ cases: new Set(records.map(record => record.id)).size, presets: records.length, status: 'passed' }));
