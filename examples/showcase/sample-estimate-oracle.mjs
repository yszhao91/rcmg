// 仅验证Rust回执；不同均值累计与解析公式，不能作为网页运行时算法后端。
import assert from 'node:assert/strict';
export const sampleEstimateCases=['sampled-integral','pi-estimate'];
const near=(a,b)=>assert.ok(Number.isFinite(a)&&Math.abs(a-b)<=1e-11*Math.max(1,Math.abs(b)),`${a} != ${b}`);
export function assertSampleEstimate(output,input,id){
 const s=output.summary,points=s.source_points,n=points.length;assert.equal(s.demo,id);assert.equal(s.sample_count,n);assert.equal(s.max_samples,input.max_samples);assert.equal(s.error_estimate,null);
 if(Array.isArray(input.samples))assert.deepEqual(points,input.samples);
 else {
  assert.equal(n,input.count);
  if(n){const first=[input.seed/4294967296,((input.seed<<13|input.seed>>>19)>>>0)/4294967296];assert.deepEqual(points[0],id==='pi-estimate'?first.map(x=>2*x-1):first);}
 }
 let error=null,done=0,polls=0,callbacks=0,value=null;
 if(!n)error=id==='sampled-integral'?'InvalidInput':'EmptySamples';
 else if(n>input.max_samples)error=id==='sampled-integral'?'EvaluationBudget':'SampleBudget';
 else if(id==='sampled-integral'){
  if(points.some(p=>p[0]<0||p[0]>1))error='InvalidInput';
  else if(input.a===input.b)value=0;
  else {
   done=Math.min(n,input.cancel_after);callbacks=done+(done<n?1:0);
   if(done<n)error='Function("Cancelled")';
   const f=x=>input.function==='square'?x*x:Math.sin(x),mapped=points.slice(0,done).map(p=>input.a+p[0]*(input.b-input.a));
   assert.equal(s.evaluated_points.length,done);
   mapped.forEach((x,i)=>{near(s.evaluated_points[i][0],x);near(s.evaluated_points[i][1],f(x));});
   if(!error)value=(input.b-input.a)*mapped.reduce((sum,x)=>sum+f(x),0)/n;
  }
 }else{
  let inside=0;
  for(const [index,p] of points.entries()){
   polls++;
   if(index>=input.cancel_after){error='Cancelled';break;}
   if(p.some(x=>!Number.isFinite(x)||Math.abs(x)>1)){error=`InvalidSample { index: ${index} }`;break;}
   if(Math.hypot(...p)<=1)inside++;
  }
  if(!error)value=4*inside/n;
 }
 assert.equal(s.error_reason,error);assert.equal(s.status,error?'rejected':'estimated');
 if(error){assert.equal(s.value,null);assert.equal(s.absolute_difference,null);}
 else {near(s.value,value);near(s.absolute_difference,Math.abs(value-s.analytic));}
 if(id==='sampled-integral'){
  assert.equal(s.evaluations,done);assert.equal(s.callback_invocations,callbacks);
  near(s.analytic,input.function==='square'?(input.b**3-input.a**3)/3:Math.cos(input.a)-Math.cos(input.b));
 }else{assert.equal(s.cancel_polls,polls);near(s.analytic,Math.PI);}
}
