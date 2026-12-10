// 独立BigInt有理数与球面不变量只核对Rust回执，不参与网页答案或生成采样点。
import assert from 'node:assert/strict';
export const samplingCases=['radical-inverse','halton-2d','halton-3d','hammersley-2d','hammersley-hemisphere'];
function rationalInverse(index,base){
 let n=BigInt(index),b=BigInt(base),numerator=0n,denominator=1n;
 while(n){numerator=numerator*b+n%b;denominator*=b;n/=b;}
 return Number(numerator)/Number(denominator);
}
const close=(a,b)=>assert.ok(Math.abs(a-b)<=3e-14,`${a} != ${b}`);
export function assertSampling(output,input,id){
 const s=output.summary,finite=id.startsWith('hammersley-');
 let error;
 if(id==='radical-inverse'&&input.base<2)error='InvalidBase';
 else if(finite&&(input.set_size===0||input.set_size>2**32))error='InvalidCount';
 else if(input.start_index+input.count-1>2**32-1)error='IndexRange';
 else if(finite&&input.start_index+input.count>input.set_size)error='IndexOutsideSet';
 if(error){assert.equal(s.status,'rejected');assert.equal(s.error,error);assert.ok(!s.points);return;}
 assert.equal(s.status,'returned');assert.equal(s.points.length,input.count);
 const displayed=output.scene.lines.filter(p=>p.points_only).flatMap(p=>p.points);
 assert.deepEqual(displayed,s.points,'显示点必须逐点来自Owner结果');
 for(let i=0;i<s.points.length;i++){
  const p=s.points[i],index=input.start_index+i;
  assert.equal(p.length,3);assert.ok(p.every(Number.isFinite));
  if(id==='hammersley-hemisphere'){
   close(p.reduce((sum,x)=>sum+x*x,0),1);close(p[2],1-index/input.set_size);
   if(Math.hypot(p[0],p[1])>1e-14){
    const phase=2*Math.PI*rationalInverse(index,2);
    close(Math.atan2(p[1],p[0]),Math.atan2(Math.sin(phase),Math.cos(phase)));
   }
  }else{
   close(p[0],finite?index/input.set_size:rationalInverse(index,id==='radical-inverse'?input.base:2));
   close(p[1],id==='radical-inverse'?0:rationalInverse(index,finite?2:3));
   close(p[2],id==='halton-3d'?rationalInverse(index,5):0);
   assert.ok(p.every(x=>x>=0&&x<1));
  }
 }
}
