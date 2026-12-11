// 只作验收：读实际原端点及解析多项式，不在demo/SDK复制求解器。
import assert from 'node:assert/strict';
export function assertCurveAD(output,input,id){
 const s=output.summary;
 if(id==='curve-differentiation'){
  assert.equal(s.demo,id);assert.equal(s.source_unchanged,true);
  assert.equal(output.scene.lines.length,3);assert.equal(output.scene.labels.length,3);
  const interior=input.fraction>1e-7&&input.fraction<1-1e-7;
  if(interior)assert.ok(s.max_derivative_difference<1e-8*Math.max(1,input.scale_m),JSON.stringify({input,s}));
  if(input.family==='bspline')assert.deepEqual(s.native_domain,[2,5]);
  if(input.family==='parabola'){
   assert.ok(Math.abs(s.first_m_per_parameter[0]-input.scale_m)<1e-12*Math.max(1,input.scale_m));
   assert.ok(Math.abs(s.second_m_per_parameter2[1]-2*input.scale_m)<1e-12*Math.max(1,input.scale_m));
  }
 }else if(id==='constraint-curve-length'){
  const p=s.after_parameters[0];const actual=Math.hypot(p[3]-p[0],p[4]-p[1],p[5]-p[2]);
  assert.ok(Math.abs(actual-s.actual_endpoint_distance_m)<1e-12);
  assert.equal(s.converged,input.expected_converged??true);
  if(s.converged)assert.ok(Math.abs(actual-s.target_length_m)<1e-5*Math.max(1,s.target_length_m));
 }
}
