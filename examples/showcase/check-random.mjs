import {assertRegistration} from './registration-oracle.mjs';
import {assertSampling,samplingCases} from './sampling-oracle.mjs';
import {assertGjk} from './gjk-oracle.mjs';
import {assertEuler} from './euler-oracle.mjs';
import {assertAdaptive} from './adaptive-oracle.mjs';
import {assertSobol} from './sobol-oracle.mjs';
import {assertParametricNative} from './parametric-oracle.mjs';
import {assertMidpoint} from './midpoint-oracle.mjs';
// 同一网页输入生成器驱动真实 Rust/WASM，并保留种子和失败输入；不生成伪造结果。
import { randomInput } from '../../docs/.vitepress/components/random_inputs.mjs';
import { readFile, writeFile } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { resolve, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';
import { compareResults } from './compare-results.mjs';
import { comparePolygonOffset } from './offset-oracle.mjs';
import { assertAnalyticPrecision } from './analytic-oracle.mjs';
const here = dirname(fileURLToPath(import.meta.url)), args = {};
for (let i = 2; i < process.argv.length; i += 2) args[process.argv[i].slice(2)] = process.argv[i + 1];
if (!args.native || !args.report) throw new Error('Use --native <CLI executable> --report <JSON>');
const pkg = args.pkg ? resolve(args.pkg) : resolve(here, 'pkg');
const api = await import(pathToFileURL(resolve(pkg, 'rcmg_showcase.js')).href);
await api.default({ module_or_path: await readFile(resolve(pkg, 'rcmg_showcase_bg.wasm')) });
const catalog = JSON.parse(await readFile(resolve(here, '../../docs/examples/catalog.json'), 'utf8'));
const records = [], seeds = [0,1,2,7,42,137,65535,4294967295];
const report = { status: 'running', seeds, records, limitations: ['Bounded debug input domain, not fuzzing or full numerical certification'] };
try {
  for (const entry of catalog.examples.filter(entry => entry.kind === 'web_lab')) {
    const template = Object.values(entry.runtime?.presets || {})[0];
    // 正式六类由真实浏览器使用原 preset/适配核验，这里只执行原生共用消费者。
    if (!template) continue;
    const outputs = new Set();
    for (const seed of seeds) {
      const id = entry.runtime.case_id, input = await randomInput(id, seed, template);
      assert.deepEqual(input, await randomInput(id, seed, template), `${id}: seed replay`);
      const record = { id: entry.id, seed, input }; records.push(record);
      const native = spawnSync(resolve(args.native), [id, JSON.stringify(input)], { encoding: 'utf8' });
      assert.equal(native.status, 0, `${id}/${seed}: ${native.stderr}`);
      const actual = JSON.parse(api.runExample(id, JSON.stringify(input))), expected = JSON.parse(native.stdout);
      if(id==='polygon-offset')record.comparison=comparePolygonOffset(actual,expected,input);
      else compareResults(actual,expected,`${id}/${seed}`);
      if(id==='analytic-precision')assertAnalyticPrecision(actual,input);
      if(id==='parametric-native')assertParametricNative(actual,input);
      if(id==='interval-midpoint')assertMidpoint(actual,input);
      if(id.startsWith('topo-'))assertEuler(actual,input,id);
      if(id==='adaptive-integration')assertAdaptive(actual,input);
    if(id.startsWith('gjk-'))assertGjk(actual,input);
    if(id.startsWith('registration-')||id==='odometry-rigid')assertRegistration(actual,input,id);
      if(samplingCases.includes(id))assertSampling(actual,input,id);
      if(id==='sobol-2d')assertSobol(actual,input);
      record.summary = actual.summary; record.status = 'passed';
      if(id==='inner-boundary-assignment') {
        assert.deepEqual(actual.summary.captured_loop_ids,input.separator_uv[0]<input.point_uv[0]?[1,2]:[1]);
        assert.equal(actual.summary.raw_inner_boundary_count,2);
        assert.equal(actual.summary.material_hole_count,1);
        assert.equal(actual.summary.source_unchanged,true);
      }
      if(id.startsWith('constraint-')) assert.equal(actual.summary.converged,input.expected_converged??true,`${id}/${seed}: solver feasibility`);
      outputs.add(JSON.stringify(input));
    }
    assert.ok(outputs.size > 1, `${entry.id}: random input must vary`);
  }
  report.status = 'passed';
} catch (error) { report.status = 'failed'; report.error = String(error.stack || error); process.exitCode = 1; }
await writeFile(resolve(args.report), JSON.stringify(report,null,2)+'\n','utf8');
console.log(JSON.stringify({status:report.status,cases:new Set(records.map(record=>record.id)).size,inputs:records.length,error:report.error}));
