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
import {selectCases} from './case-selection.mjs';
import {assertRegistration} from './registration-oracle.mjs';
import {assertSampling,samplingCases} from './sampling-oracle.mjs';
import {assertBoolean} from './boolean-oracle.mjs';
import {assertHousing} from './housing-oracle.mjs';
import {compareHousingOutputs} from './housing-mesh-oracle.mjs';
import {housingRegressions} from './housing-regression.mjs';
import {assertRobotIK} from './robot-ik-oracle.mjs';
import {assertPolylineFillet} from './fillet-oracle.mjs';
import {assertGjk} from './gjk-oracle.mjs';
import {assertEuler} from './euler-oracle.mjs';
import {assertParametricNative} from './parametric-oracle.mjs';
import {assertMidpoint} from './midpoint-oracle.mjs';
import {assertSobol} from './sobol-oracle.mjs';
import {assertAdaptive} from './adaptive-oracle.mjs';
// 原生与 WASM 执行同一目录中的每份预设；独立数值 oracle 在 Rust contracts 中。
import { readFile, writeFile } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import {isDeepStrictEqual} from 'node:util';
import { resolve, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';
import { compareResults } from './compare-results.mjs';
import { comparePolygonOffset } from './offset-oracle.mjs';
import { assertAnalyticPrecision } from './analytic-oracle.mjs';
const here = dirname(fileURLToPath(import.meta.url)), args = {};
for (let i = 2; i < process.argv.length; i += 2) args[process.argv[i].slice(2)] = process.argv[i + 1];
if (!args.native || !args.report) throw new Error('Use --native <current CLI executable> --report <JSON>');
// 可指定本次构建产物，避免验收尚未完成就覆盖已发布的pkg。
const pkg = args.pkg ? resolve(args.pkg) : resolve(here, 'pkg');
const api = await import(pathToFileURL(resolve(pkg, 'rcmg_showcase.js')).href);
await api.default({ module_or_path: await readFile(resolve(pkg, 'rcmg_showcase_bg.wasm')) });
const catalog = JSON.parse(await readFile(resolve(here, '../../docs/examples/catalog.json'), 'utf8'));
const records = [];
let currentCase;
try {
for (const entry of selectCases(catalog.examples.filter(entry => entry.runtime?.kind === 'showcase'),args.case)) {
  for (const [preset, input] of Object.entries(entry.runtime.presets)) {
    currentCase={id:entry.id,preset,input};
    // 完整逐步模型可超过Node默认1MiB输出；16MiB是宿主传输预算，不是内核内存上限。
    const native = spawnSync(resolve(args.native), [entry.runtime.case_id, JSON.stringify(input)], { encoding: 'utf8',maxBuffer:16*1024*1024,timeout:60000 });
    currentCase.native={status:native.status,signal:native.signal,error:String(native.error||''),stderr:native.stderr};
    assert.equal(native.status, 0, native.stderr||String(native.error||''));
    const expected = JSON.parse(native.stdout), actual = JSON.parse(api.runExample(entry.runtime.case_id, JSON.stringify(input)));
    currentCase.native_output=expected;currentCase.wasm_output=actual;
    if(['linear-domains','curve-linear-query'].includes(entry.runtime.case_id))assertLinearQuery(actual,input);
    if(entry.runtime.case_id==='planar-self-query')assertPlanarSelfQuery(actual,input);
    if(['planar-line-query','planar-bezier-query'].includes(entry.runtime.case_id))assertPlanarQuery(actual,input);
    if(['analytic-line-offset','analytic-circular-offset'].includes(entry.runtime.case_id))assertAnalyticOffset(actual,input);
    if(entry.runtime.case_id==='native-domain-mapping')assertNativeDomain(actual,input);
    if(entry.runtime.case_id==='curve-plane-search')assertPlaneSearch(actual,input);
    if(['polyline-turns','mesh-displacement'].includes(entry.runtime.case_id))assertDisplacement(actual,input,entry.runtime.case_id);
    if(['curve-coincidence-proof','curve-planar-degeneracy'].includes(entry.runtime.case_id))assertCurveCertificate(actual,input,entry.runtime.case_id);
    if(entry.runtime.case_id==='atan2-differentiation')assertAngleAD(actual,input);
    if(entry.runtime.case_id==='cubic-offset-fit')assertCubicOffset(actual,input);
    if(['curve-split','curve-trim'].includes(entry.runtime.case_id))assertCurveEdit(actual,input,entry.runtime.case_id);
    if(['curve-differentiation','constraint-curve-length'].includes(entry.runtime.case_id))assertCurveAD(actual,input,entry.runtime.case_id);
    if(entry.runtime.case_id==='integration')assertFixedQuadrature(actual,input);
    if(sampleEstimateCases.includes(entry.runtime.case_id))assertSampleEstimate(actual,input,entry.runtime.case_id);
    if(measurementCases.includes(entry.runtime.case_id))assertMeasurement(actual,input,entry.runtime.case_id);
    if(topologyValidationCases.includes(entry.runtime.case_id))assertTopologyValidation(actual,input,entry.runtime.case_id);
    if(entry.runtime.case_id==='sample-displacement')assertSampleDisplacement(actual,input);
    if(entry.runtime.case_id.startsWith('curve-offset-'))assertCurveOffset(actual,input,entry.runtime.case_id);
    if(entry.runtime.case_id==='polyline-fillet')assertPolylineFillet(actual,input);
    if(entry.runtime.case_id==='polygon-offset')comparePolygonOffset(actual,expected,input);
    else if(entry.runtime.case_id==='boolean-housing')compareHousingOutputs(actual,expected,input);
    else compareResults(actual, expected, `${entry.id}/${preset}`);
    if(entry.runtime.case_id==='analytic-precision')assertAnalyticPrecision(actual,input);
    if(entry.runtime.case_id==='parametric-native')assertParametricNative(actual,input);
    if(entry.runtime.case_id==='interval-midpoint')assertMidpoint(actual,input);
    if(['topo-delete-leaf','topo-split-edge','topo-join-faces','topo-join-edges'].includes(entry.runtime.case_id))assertEuler(actual,input,entry.runtime.case_id);
    if(entry.runtime.case_id==='sobol-2d')assertSobol(actual,input);
    if(entry.runtime.case_id==='adaptive-integration')assertAdaptive(actual,input);
    if(entry.runtime.case_id.startsWith('gjk-'))assertGjk(actual,input);
    if(entry.runtime.case_id.startsWith('registration-')||entry.runtime.case_id==='odometry-rigid')assertRegistration(actual,input,entry.runtime.case_id);
    if(samplingCases.includes(entry.runtime.case_id))assertSampling(actual,input,entry.runtime.case_id);
    if(['boolean-copy-array','boolean-precision'].includes(entry.runtime.case_id))assertBoolean(actual,input,entry.runtime.case_id);
    if(entry.runtime.case_id==='boolean-housing'){assertHousing(actual,input);assertHousing(expected,input);}
    if(entry.runtime.case_id==='robot-position-ik')assertRobotIK(actual,input);
    if (entry.runtime.case_id === 'inner-boundary-assignment') {
      const summary = actual.summary;
      assert.deepEqual(summary.captured_loop_ids, input.separator_uv[0] < input.point_uv[0] ? [1,2] : [1]);
      assert.equal(summary.raw_inner_boundary_count, 2);
      assert.equal(summary.material_hole_count, 1);
      assert.equal(summary.source_unchanged, true);
      assert.deepEqual(summary.boundaries[0], {loop_id:1,kind:'material'});
      assert.equal(summary.boundaries[1].vertex_id, 8);
      summary.boundaries[1].parameter_point.forEach((value,i) => assert.ok(Math.abs(value-input.point_uv[i])<1e-6));
    }
    if (entry.runtime.case_id === 'segment-distance-2d' && preset === 'Survey f64') {
      // 普通1e-5图示容差不足以查出1e8原点附近的f32窄化；独立轴线解析式核对。
      const distances = actual.summary.distances_squared_m2;
      input.queries_m.forEach(([x,y],i) => {
        const oracle = Math.min(...input.segments_m.map(([a,b,c,d]) => {
          assert.equal(a,c);
          return (x-a)**2 + Math.max(b-y,0,y-d)**2;
        }));
        assert.ok(distances[i]>0);
        assert.ok(Math.abs(distances[i]-oracle) <= oracle*1e-12, 'f64 survey precision lost at WASM boundary');
      });
    }
    records.push({ id: entry.id, preset, input, native: expected, wasm: actual });
  }
}
}catch(error){
 // 原回执保持不动；同一原始输入额外请求Owner的受限诊断，便于核查仅在CI平台出现的差异。
 if(currentCase?.native_output&&currentCase?.wasm_output){
  const entry=catalog.examples.find(e=>e.id===currentCase.id);
  const replay=spawnSync(resolve(args.native),[entry.runtime.case_id,JSON.stringify(currentCase.input)],{
   encoding:'utf8',maxBuffer:16*1024*1024,timeout:60000,env:{...process.env,RCMG_TRACE_PERIODIC_SEAM:'1'}});
  currentCase.diagnostic_replay={status:replay.status,error:String(replay.error||''),stderr:replay.stderr};
  try {currentCase.diagnostic_replay.result_matches_original=replay.status===0&&isDeepStrictEqual(JSON.parse(replay.stdout),currentCase.native_output);}
  catch(diagnosticError){currentCase.diagnostic_replay.result_matches_original=false;currentCase.diagnostic_replay.parse_error=String(diagnosticError);}
 }
 await writeFile(resolve(args.report),JSON.stringify({status:'failed',current:currentCase,completed:records.length,error:String(error.stack||error)},null,2)+'\n','utf8');
 throw error;
}
assert.throws(() => api.runExample('solid-boolean', '{"operation":"unsupported"}'));
assert.throws(() => api.runExample('unknown-example', '{}'));
// 合法范围及精度拒绝合同也穿过真正WASM入口。
for(const input of [
  {precision:'f16',scale_m:1}, {precision:'f64',scale_m:0},
  {precision:'f32',scale_m:1e100}, {precision:'f64',scale_m:1,wrong_unit_cm:true},
]) assert.throws(()=>api.runExample('analytic-precision',JSON.stringify(input)));
for(const ids of [[],[4294967297],[-1],[1.5]]) {
  const template=catalog.examples.find(e=>e.runtime?.case_id==='constraint-system-local-region');
  const input={...Object.values(template.runtime.presets)[0],affected_entities:ids};
  assert.throws(()=>api.runExample('constraint-system-local-region',JSON.stringify(input)));
}
assert.throws(() => api.runExample('integration', ' '.repeat(65537)));
// 二维距离的空集不是失败；数值范围失败也不能在WASM边界被吞成null。
const segmentCase = 'segment-distance-2d';
assert.deepEqual(JSON.parse(api.runExample(segmentCase,JSON.stringify({segments_m:[],queries_m:[[0,0]]}))).summary.distances_squared_m2,[null]);
for(const input of [
  {segments_m:[],queries_m:[],leaf_capacity:0},
  {segments_m:[],queries_m:[],degenerate_length_squared_m2:-1},
  {segments_m:[[-1e200,0,1e200,0]],queries_m:[[0,1]]},
]) assert.throws(()=>api.runExample(segmentCase,JSON.stringify(input)));
const wide=JSON.parse(api.runExample(segmentCase,JSON.stringify({segments_m:[[1e40,0,2e40,0]],queries_m:[[1.5e40,3e39]]})));
assert.ok(Math.abs(wide.summary.distances_squared_m2[0]/9e78-1)<1e-14);
// 已声明点在分隔环容差带内不能被WASM序列化成成功归属。
const boundaryTemplate = Object.values(catalog.examples.find(e=>e.runtime?.case_id==='inner-boundary-assignment').runtime.presets)[0];
const ambiguousBoundary = structuredClone(boundaryTemplate);
ambiguousBoundary.separator_uv[0] = ambiguousBoundary.point_uv[0];
assert.throws(()=>api.runExample('inner-boundary-assignment',JSON.stringify(ambiguousBoundary)));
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
// 目录预设不代替既有裸输入消费者；新增控件缺省值同样穿过真正Native/WASM。
const defaultConsumerChecks=[];
if(!args.case||args.case==='integration')for(const input of [{a:0,b:1,intervals:16},{a:-1,b:2,intervals:32}]){
 const native=spawnSync(resolve(args.native),['integration',JSON.stringify(input)],{encoding:'utf8',maxBuffer:16*1024*1024,timeout:60000});
 assert.equal(native.status,0,native.stderr||String(native.error||''));
 const actual=JSON.parse(api.runExample('integration',JSON.stringify(input))),expected=JSON.parse(native.stdout);
 compareResults(actual,expected,'original integration consumer');
 assertFixedQuadrature(actual,{...input,function:'square',max_evaluations:8192});
 defaultConsumerChecks.push({input,summary:actual.summary});
}
const registry = JSON.parse(api.capabilityCatalog());
const housingRegressionChecks=[];
if(!args.case||args.case==='boolean-housing'){
 try{housingRegressionChecks.push(...await housingRegressions(api,args.native));}
 catch(error){await writeFile(resolve(args.report),JSON.stringify({status:'failed',scope:'Frozen original housing input',error:String(error.stack||error),current:error.receipt},null,2)+'\n','utf8');throw error;}
}
for (const entry of catalog.examples) for (const id of entry.capability_ids || []) assert.ok(registry.some(row => row.id === id), `${entry.id}: ${id}`);
await writeFile(resolve(args.report), JSON.stringify({ status: 'passed',
  selection:args.case||'all', scope: args.case?'Selected case presets plus original global negative controls':'All catalog presets, native vs WASM; independent numerical tests remain separate',
  cases: new Set(records.map(record => record.id)).size, presets: records.length, registered_families: registry.length, defaultConsumerChecks, housingRegressionChecks, records }, null, 2) + '\n', 'utf8');
console.log(JSON.stringify({ cases: new Set(records.map(record => record.id)).size, presets: records.length, regressions:housingRegressionChecks.length, status: 'passed' }));
