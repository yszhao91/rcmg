// 独立解析值、已知多项式公式/三角恒等式及确定性拒绝策略；不参与演示计算。
import assert from 'node:assert/strict';
const near=(a,b,scale=1)=>assert.ok(Math.abs(a-b)<2e-11*Math.max(1,Math.abs(b),scale),`${a} != ${b}`);
export function assertFixedQuadrature(output,input){
 const s=output.summary;assert.equal(s.demo,'fixed-quadrature');assert.equal(s.error_estimate,null);
 assert.equal(s.status,s.rules.some(r=>r.status==='rejected')?'contains_rejections':'evaluated');
 const a=input.a,b=input.b,n=input.intervals,width=b-a;
 const primitive=x=>input.function==='degree8'?x**9/9:input.function==='sin'?-Math.cos(x):x**3/3;
 const analytic=primitive(b)-primitive(a);near(s.analytic,analytic);
 assert.deepEqual(s.rules.map(r=>r.method),['trapezoid','simpson','gauss5']);
 for(const r of s.rules){
  const invalid=r.method!=='gauss5'&&(n===0||r.method==='simpson'&&n%2!==0);
  const count=width===0?0:r.method==='gauss5'?5:n+1;
  const failure=invalid?'InvalidInput':count>input.max_evaluations?'EvaluationBudget':null;
  if(failure){assert.equal(r.status,'rejected');assert.equal(r.error_reason,failure);assert.equal(r.value,null);assert.equal(r.evaluations,0);assert.equal(s[r.method],null);continue;}
  assert.equal(r.status,'evaluated');assert.equal(r.error_reason,null);assert.equal(r.evaluations,count);
  assert.equal(s[r.method],r.value);near(s[r.method+'_error'],Math.abs(r.value-analytic));
  if(width===0){assert.equal(r.value,0);continue;}
  if(input.function==='square')near(r.value,r.method==='trapezoid'?analytic+width**3/(6*n*n):analytic);
  else if(input.function==='sin'){
   const trapezoid=steps=>{const t=width/(2*steps);return analytic*t/Math.tan(t);};
   const expected=r.method==='trapezoid'?trapezoid(n):r.method==='simpson'?(4*trapezoid(n)-trapezoid(n/2))/3:analytic;
   // 五点Gauss对sin不是恒等精确；使用Gauss余项的独立上界。
   if(r.method==='gauss5')assert.ok(Math.abs(r.value-analytic)<=Math.abs(width)**11*1e-12+2e-11);
   else near(r.value,expected);
  }else if(r.method==='gauss5')near(r.value,analytic);
  else {
   // x^8复合规则的独立导数余项界；单位n=4另有Owner精确有理数回归。
   const m=Math.max(Math.abs(a),Math.abs(b));
   const bound=r.method==='trapezoid'?Math.abs(width)**3/(12*n*n)*56*m**6:Math.abs(width)**5/(180*n**4)*1680*m**4;
   assert.ok(Math.abs(r.value-analytic)<=bound+1e-10*Math.max(1,Math.abs(analytic)));
  }
 }
}
