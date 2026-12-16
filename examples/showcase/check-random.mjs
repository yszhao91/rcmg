import {assertLinearQuery} from './linear-query-oracle.mjs';
import {assertPlanarSelfQuery} from './planar-self-query-oracle.mjs';
import {assertPlanarQuery} from './planar-query-oracle.mjs';
import {assertAnalyticOffset} from './analytic-offset-oracle.mjs';
import {assertNativeDomain} from './native-domain-oracle.mjs';
import {assertPlaneSearch} from './plane-search-oracle.mjs';
import {assertCurveCertificate} from './curve-certificate-oracle.mjs';
import {assertAngleAD} from './atan2-oracle.mjs';
import {assertCubicOffset} from './cubic-offset-oracle.mjs';
import {assertCurveEdit} from './curve-edit-oracle.mjs';
import {assertMeasurement,measurementCases} from './measurement-oracle.mjs';
import {assertTopologyValidation,topologyValidationCases} from './topology-validation-oracle.mjs';
import {assertCurveAD} from './curve-ad-oracle.mjs';
import {assertSampleEstimate,sampleEstimateCases} from './sample-estimate-oracle.mjs';
import {assertFixedQuadrature} from './fixed-quadrature-oracle.mjs';
import {assertDisplacement} from './displacement-oracle.mjs';
import {assertSampleDisplacement} from './sample-displacement-oracle.mjs';
import {assertCurveOffset} from './curve-offset-oracle.mjs';
import {selectShowcaseCases} from './case-selection.mjs';
import {assertRegistration} from './registration-oracle.mjs';
import {assertSampling,samplingCases} from './sampling-oracle.mjs';
import {assertBoolean} from './boolean-oracle.mjs';
import {assertRobotIK} from './robot-ik-oracle.mjs';
import {assertHousing} from './housing-oracle.mjs';
import {compareHousingOutputs} from './housing-mesh-oracle.mjs';
import {assertPolylineFillet} from './fillet-oracle.mjs';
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
const report = { status: 'running', selection:args.case||'all', seeds, records, limitations: ['Bounded debug input domain, not fuzzing or full numerical certification'] };
// 正常回执只留有限摘要；首错保留两端原输出，不能仅凭三角索引差异猜测结果。
let current;
try {
  for (const entry of selectShowcaseCases(catalog.examples,args.case)) {
    const booleanCase=['boolean-copy-array','boolean-precision'].includes(entry.runtime?.case_id);
    const preserveScenario=['boolean-housing','boolean-flange','constraint-curve-tangent','constraint-point-curve-distance','robot-position-ik'].includes(entry.runtime?.case_id);
    const allVariants=['terrain-vector-clip','planet-tiles','terrain-earthwork'].includes(entry.runtime?.case_id)||topologyValidationCases.includes(entry.runtime?.case_id)||measurementCases.includes(entry.runtime?.case_id)||['linear-domains','curve-linear-query','planar-self-query','planar-line-query','planar-bezier-query','analytic-line-offset','analytic-circular-offset','native-domain-mapping','curve-plane-search','curve-coincidence-proof','curve-planar-degeneracy','atan2-differentiation','cubic-offset-fit','curve-split','curve-trim','curve-differentiation','constraint-curve-length','sampled-integral','pi-estimate','integration','polyline-turns','mesh-displacement','sample-displacement'].includes(entry.runtime?.case_id)||booleanCase||entry.runtime?.case_id==='polygon-offset'||entry.runtime?.case_id?.startsWith('curve-offset-');
    const templates = Object.entries(entry.runtime?.presets || {});
    // 正式六类由真实浏览器使用原 preset/适配核验，这里只执行原生共用消费者。
    if (!templates.length) continue;
    const outputs = new Set();
    // 布尔必须覆盖全部拓扑/精度情形；首个模板的随机值不足以验证大原点和薄交体。
    for(const [preset,template] of (allVariants||preserveScenario?templates:templates.slice(0,1)))
    for (const seed of (booleanCase?[...seeds,3]:seeds)) {
      const id = entry.runtime.case_id, input = await randomInput(id, seed, template,preserveScenario);
      current={id,preset,seed,input};
      assert.deepEqual(input, await randomInput(id, seed, template,preserveScenario), `${id}: seed replay`);
      const record = { id: entry.id, preset, seed, input }; records.push(record);
      const native = spawnSync(resolve(args.native), [id, JSON.stringify(input)], { encoding: 'utf8',maxBuffer:16*1024*1024,timeout:60000 });
      assert.equal(native.status, 0, `${id}/${seed}: ${native.stderr||String(native.error||'')}`);
      const actual = JSON.parse(api.runExample(id, JSON.stringify(input))), expected = JSON.parse(native.stdout);
      current={id,preset,seed,input,native_output:expected,wasm_output:actual};
      if(['linear-domains','curve-linear-query'].includes(id))assertLinearQuery(actual,input);
      if(id==='planar-self-query')assertPlanarSelfQuery(actual,input);
      if(['planar-line-query','planar-bezier-query'].includes(id))assertPlanarQuery(actual,input);
      if(['analytic-line-offset','analytic-circular-offset'].includes(id))assertAnalyticOffset(actual,input);
      if(id==='native-domain-mapping')assertNativeDomain(actual,input);
      if(id==='curve-plane-search')assertPlaneSearch(actual,input);
      if(['polyline-turns','mesh-displacement'].includes(id))assertDisplacement(actual,input,id);
    if(['curve-coincidence-proof','curve-planar-degeneracy'].includes(entry.runtime.case_id))assertCurveCertificate(actual,input,entry.runtime.case_id);
    if(entry.runtime.case_id==='atan2-differentiation')assertAngleAD(actual,input);
      if(id==='cubic-offset-fit')assertCubicOffset(actual,input);
      if(['curve-split','curve-trim'].includes(id))assertCurveEdit(actual,input,id);
      if(['curve-differentiation','constraint-curve-length'].includes(id))assertCurveAD(actual,input,id);
      if(id==='integration')assertFixedQuadrature(actual,input);
      if(sampleEstimateCases.includes(id))assertSampleEstimate(actual,input,id);
      if(measurementCases.includes(id))assertMeasurement(actual,input,id);
      if(topologyValidationCases.includes(id))assertTopologyValidation(actual,input,id);
      if(id==='sample-displacement')assertSampleDisplacement(actual,input);
      if(id.startsWith('curve-offset-'))assertCurveOffset(actual,input,id);
      if(id==='polyline-fillet')assertPolylineFillet(actual,input);
      if(id==='polygon-offset')record.comparison=comparePolygonOffset(actual,expected,input);
      else if(id==='boolean-housing')record.comparison=compareHousingOutputs(actual,expected,input);
      else compareResults(actual,expected,`${id}/${seed}`);
      if(id==='analytic-precision')assertAnalyticPrecision(actual,input);
      if(id==='parametric-native')assertParametricNative(actual,input);
      if(id==='interval-midpoint')assertMidpoint(actual,input);
      if(['topo-delete-leaf','topo-split-edge','topo-join-faces','topo-join-edges'].includes(id))assertEuler(actual,input,id);
      if(id==='adaptive-integration')assertAdaptive(actual,input);
    if(id.startsWith('gjk-'))assertGjk(actual,input);
    if(id.startsWith('registration-')||id==='odometry-rigid')assertRegistration(actual,input,id);
      if(samplingCases.includes(id))assertSampling(actual,input,id);
      if(['boolean-copy-array','boolean-precision'].includes(id))assertBoolean(actual,input,id);
      if(id==='robot-position-ik')assertRobotIK(actual,input);
      if(id==='boolean-housing'){assertHousing(actual,input);assertHousing(expected,input);}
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
} catch (error) { report.status = 'failed'; report.error = String(error.stack || error); report.current=current; process.exitCode = 1; }
await writeFile(resolve(args.report), JSON.stringify(report,null,2)+'\n','utf8');
console.log(JSON.stringify({status:report.status,cases:new Set(records.map(record=>record.id)).size,inputs:records.length,error:report.error}));
