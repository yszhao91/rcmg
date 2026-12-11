// 独立三次Bernstein/解析导数oracle；仅测试，不参与页面结果计算。
import assert from 'node:assert/strict';
const add=(a,b)=>a.map((x,i)=>x+b[i]),sub=(a,b)=>a.map((x,i)=>x-b[i]),mul=(a,s)=>a.map(x=>x*s);
const dot=(a,b)=>a.reduce((s,x,i)=>s+x*b[i],0),norm=a=>Math.hypot(...a),unit=a=>{const scale=Math.max(...a.map(Math.abs));const reduced=a.map(x=>x/scale);return reduced.map(x=>x/norm(reduced));};
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
function expected(input,id,t){
 const u=(t-input.native_domain[0])/(input.native_domain[1]-input.native_domain[0]),v=1-u,c=input.control_points_m;
 let point=[0,0,0];for(const [i,w] of [v*v*v,3*v*v*u,3*v*u*u,u*u*u].entries())point=add(point,mul(c[i],w));
 const slope=id.endsWith('-variable')?input.distance_change_m:0,d=input.distance_m+slope*u;
 if(d===0)return point;
 const tangent=unit(add(add(mul(sub(c[1],c[0]),3*v*v),mul(sub(c[2],c[1]),6*v*u)),mul(sub(c[3],c[2]),3*u*u)));
 const axis=unit(input.reference_direction);
 const normal=unit(id.endsWith('-spatial')?cross(cross(tangent,axis),tangent):cross(axis,tangent));
 return add(point,mul(normal,d));
}
function segmentDistance(p,a,b){const v=sub(b,a),w=sub(p,a);const vv=dot(v,v);const t=vv===0?0:Math.max(0,Math.min(1,dot(w,v)/vv));return norm(sub(p,add(a,mul(v,t))));}
export function assertCurveOffset(output,input,id){
 const s=output.summary;assert.equal(s.demo,'curve-offset');assert.equal(s.case,id);
 let rejection;
 if(input.native_domain[0]===1e20)rejection='NumericResolution';
 else if(id.endsWith('-spatial')&&input.control_points_m.every(p=>p[0]===0&&p[1]===0)&&input.reference_direction[0]===0&&input.reference_direction[1]===0&&input.distance_m!==0)rejection='InvalidDirection';
 else if(input.sampling==='adaptive'&&input.max_depth===0)rejection='DepthLimit';
 else if(input.max_output_points===5)rejection='PointBudget';
 else if(input.max_evaluations===8)rejection='EvaluationBudget';
 if(rejection){assert.equal(s.status,'rejected');assert.equal(s.error_reason,rejection);assert.equal(s.output_points,0);assert.equal(output.scene.lines.some(l=>l.color==='#285ed0'),false);return;}
 assert.equal(s.status,'sampled');assert.equal(s.error_reason,null);assert.ok(s.evaluations<=input.max_evaluations);
 const points=output.scene.lines.find(l=>l.color==='#285ed0').points,ts=s.parameters;
 assert.equal(points.length,ts.length);assert.equal(points.length,s.output_points);assert.ok(points.length<=input.max_output_points);
 assert.equal(ts[0],input.native_domain[0]);assert.equal(ts.at(-1),input.native_domain[1]);
 for(let i=0;i<points.length;i++){assert.ok(points[i].every(Number.isFinite));assert.ok(norm(sub(points[i],expected(input,id,ts[i])))<1e-10);if(i)assert.ok(ts[i]>ts[i-1]);}
 if(input.sampling==='uniform'){assert.equal(points.length,input.sample_points);assert.equal(s.max_sampled_deviation_m,null);}
 else {
  assert.ok(s.max_sampled_deviation_m<=input.chord_tolerance_m);
  // 对这些有界三次B样条夹具另做密集检查；不是任意回调曲线的连续证书。
  for(let i=1;i<ts.length;i++)for(let k=1;k<32;k++){
   const t=ts[i-1]+(ts[i]-ts[i-1])*k/32;
   const deviation=segmentDistance(expected(input,id,t),points[i-1],points[i]);assert.ok(deviation<=input.chord_tolerance_m+1e-9,JSON.stringify({id,t,deviation,tolerance:input.chord_tolerance_m,ratio:deviation/input.chord_tolerance_m,interval:[ts[i-1],ts[i]]}));
  }
 }
}
