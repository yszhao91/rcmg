import test from 'node:test';
import assert from 'node:assert/strict';
import {resultFacts} from '../components/lab_guides.mjs';
test('未产生原回执时诊断为空；圆角拒绝不显示为已圆整',()=>{
 assert.deepEqual(resultFacts(undefined),[]);
 const facts=resultFacts({demo:'polyline-fillet',status:'rejected',error_reason:'SampleBudget',output_points:0,max_output_points:3,radius_m:.2,chord_tolerance_m:.001});
 assert.match(facts[0].value,/SampleBudget/);assert.equal(facts[1].value,'0/3');
});
