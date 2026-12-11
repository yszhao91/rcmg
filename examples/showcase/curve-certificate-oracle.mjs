// 仅独立测试：IEEE位解码整数oracle，不进入网页生产算法或替代RCMG证书。
import assert from 'node:assert/strict';
const quantum=1n<<1074n;
function units(x){
 assert.ok(Number.isFinite(x));const view=new DataView(new ArrayBuffer(8));view.setFloat64(0,x,true);const b=view.getBigUint64(0,true),e=Number((b>>52n)&2047n),m=(b&((1n<<52n)-1n))|(e?1n<<52n:0n);const v=m<<BigInt(e?e-1:0);return b>>63n?-v:v;
}
const complement=(a,b)=>units(a)+units(b)===quantum;
export function assertCurveCertificate(output,input,id){
 const s=output.summary;assert.equal(s.demo,id);assert.equal(s.source_unchanged,true);assert.ok(s.certificate===true||s.certificate===false||s.certificate===null);
 const d=s.source_domain,r=[d[0]+(d[1]-d[0])*input.first_fraction,d[0]+(d[1]-d[0])*input.last_fraction];assert.deepEqual(s.source_range,r);
 if(id==='curve-coincidence-proof'){
  const od=s.other_domain,b=[od[0]+(od[1]-od[0])*input.other_first_fraction,od[0]+(od[1]-od[0])*input.other_last_fraction];assert.deepEqual(s.other_range,b);
  const sameRanges=(r[0]===b[0]&&r[1]===b[1])||(r[0]===b[1]&&r[1]===b[0]);
  const line=['reverse-line','rounded-alias'].includes(input.kind);
  const sameSource=input.kind==='same-bezier'||(input.kind==='different-nurbs'&&2*input.scale_m===2*input.scale_m*input.second_bend)||(line&&input.origin_m+input.scale_m===input.origin_m);
  const opposite=line&&((complement(r[0],b[0])&&complement(r[1],b[1]))||(complement(r[0],b[1])&&complement(r[1],b[0])));
  const expected=r[0]!==r[1]&&b[0]!==b[1]&&((sameSource&&sameRanges)||opposite)?true:null;
  assert.equal(s.certificate,expected,JSON.stringify({input,s}));assert.equal(s.display_separation_only,true);
  for(const key of['first_samples_m','other_samples_m'])assert.ok(s[key].flat().every(Number.isFinite));
 }else{
  assert.equal(s.XY_projection_only,true);assert.ok(Number.isFinite(s.tolerance_m)&&s.tolerance_m>0);assert.ok(s.selected_samples_m.flat().every(Number.isFinite));
  if(r[0]===r[1]){assert.equal(s.certificate,null);return;}
  if(input.kind==='line'){
   const delta=units(input.last_fraction)-units(input.first_fraction),dist=units(s.nominal_scale_m)*(delta<0n?-delta:delta),tol=units(s.tolerance_m)*quantum;
   if(s.certificate===true)assert.ok(dist<=tol);if(s.certificate===false)assert.ok(dist>tol);
   if(Math.abs(input.last_fraction-input.first_fraction)>input.tolerance_ratio*1.000001)assert.equal(s.certificate,false);
   if(Math.abs(input.last_fraction-input.first_fraction)<input.tolerance_ratio*.999999)assert.equal(s.certificate,true);
  }else if(input.kind==='vertical-nurbs')assert.equal(s.certificate,true);
  else if(input.kind==='held-arc'){
   const endpoint=t=>t<=Number.EPSILON?'start':t>=1-Number.EPSILON?'end':null;
   assert.equal(s.certificate,endpoint(r[0])&&endpoint(r[0])===endpoint(r[1])?true:null);
  }else{
   assert.notEqual(s.certificate,false); // 原正证书策略：宽盒不能推断非退化。
   if(s.certificate===true)for(const a of s.selected_samples_m)for(const b of s.selected_samples_m)assert.ok(Math.hypot(a[0]-b[0],a[1]-b[1])<=s.tolerance_m*(1+1e-12));
  }
 }
}
