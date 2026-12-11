// 只验收返回数据；圆/斜线解析关系独立，未在前端实现偏移/拟合。
import assert from 'node:assert/strict';
export function assertCubicOffset(output,input,{expectedError=null}={}){
 const s=output.summary;assert.equal(s.demo,'cubic-offset-fit');assert.equal(s.source_unchanged,true);
 if(expectedError){assert.equal(s.accepted,false);assert.equal(s.error_code,expectedError);assert.ok(s.owner_error.length);return;}
 assert.equal(s.accepted,true,JSON.stringify({input,s}));assert.equal(s.pieces.length,s.segments);assert.equal(s.control_points,s.segments*4);
 assert.ok(s.control_points<=input.max_output_points);assert.ok(s.evaluations<=input.max_evaluations);assert.ok(s.max_sampled_error_m<=input.tolerance_m);
 let previous=s.source_native_domain[0];
 for(const part of s.pieces){assert.equal(part.control_points_m.length,4);assert.equal(part.source_range[0],previous);assert.ok(part.source_range[0]<part.source_range[1]);previous=part.source_range[1];
  assert.ok(part.control_points_m.flat().every(Number.isFinite));
  for(const[index,t]of[[0,part.source_range[0]],[3,part.source_range[1]]]){
   const p=part.control_points_m[index];const tol=256*Number.EPSILON*Math.max(1,Math.abs(input.origin_m),input.scale_m);
   if(input.family==='sloped-line'){
    const expected=[input.origin_m+2*input.scale_m*t,input.distance_m,2*input.scale_m*input.shape_ratio*t];p.forEach((v,i)=>assert.ok(Math.abs(v-expected[i])<=tol));
   }
   if(input.family==='circle'){
    const r=input.scale_m-input.distance_m;const expected=[input.origin_m+r*Math.cos(t),r*Math.sin(t),0];p.forEach((v,i)=>assert.ok(Math.abs(v-expected[i])<=tol));
   }
  }
 }
 assert.equal(previous,s.source_native_domain[1]);
}
