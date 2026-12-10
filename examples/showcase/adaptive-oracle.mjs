// 独立解析积分与明确失败状态，不在JS模拟自适应算法。
import assert from 'node:assert/strict';
export function assertAdaptive(output,input){
 const s=output.summary;
 const analytic=Math.exp(input.b)-Math.exp(input.a);
 assert.ok(Math.abs(s.analytic-analytic)<=Number.EPSILON*8*Math.max(1,Math.abs(analytic)));
 assert.equal(s.error_is_estimate_not_certificate,true);
 assert.ok(s.sampled_evaluations<=input.max_evaluations);
 assert.equal(s.displayed_evaluations,Math.min(1024,s.sampled_evaluations));
 assert.equal(output.scene.lines.length,2+s.displayed_evaluations);
 if(s.termination==='estimated_converged'){
  assert.equal(s.evaluations,s.sampled_evaluations);assert.ok(Number.isFinite(s.value));assert.ok(s.estimated_error<=input.epsilon*1.001);
  assert.ok(s.actual_error<=Math.max(1e-10,input.epsilon*4));assert.ok(s.evaluations<=input.max_evaluations);
 }else{assert.ok(['DepthLimit','EvaluationBudget','RoundoffLimit','ArithmeticRange'].includes(s.termination));assert.equal(s.value,null);}
 if(input.max_evaluations<3)assert.equal(s.termination,'EvaluationBudget');
}
