import test from 'node:test';
import assert from 'node:assert/strict';
import {resultFacts,labGuide} from '../components/lab_guides.mjs';

test('固定积分可切换函数，说明不能仍把每张图称为y=x²',()=>{
 const description=labGuide({id:'integration'});
 assert.match(description.observe,/原函数/);
 assert.match(description.experiment,/零分区/);
 assert.doesNotMatch(description.observe,/y=x²/);
});
test('未产生原回执时诊断为空；圆角拒绝不显示为已圆整',()=>{
 assert.deepEqual(resultFacts(undefined),[]);
 const facts=resultFacts({demo:'polyline-fillet',status:'rejected',error_reason:'SampleBudget',output_points:0,max_output_points:3,radius_m:.2,chord_tolerance_m:.001});
 assert.match(facts[0].value,/SampleBudget/);assert.equal(facts[1].value,'0/3');
});

test('偏移拒绝保留原状态，均匀采样不伪造误差证书',()=>{
 const rejected=resultFacts({demo:'curve-offset',status:'rejected',error_reason:'NumericResolution',source_preview:'authored_control_polygon_only'});
 assert.match(rejected[0].value,/Rejected/);assert.equal(rejected[1].value,'NumericResolution');assert.match(rejected.at(-1).value,/仅作者/);
 const uniform=resultFacts({demo:'curve-offset',status:'sampled',output_points:8,evaluations:8,max_sampled_deviation_m:null,source_preview:'source_curve'});
 assert.match(uniform[3].value,/无误差估计/);
});
