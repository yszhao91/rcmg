// 独立残差/已知多根/线性代数Oracle，仅用于测试；网页计算仍只调用WASM。
import assert from 'node:assert/strict';
export function assertPlanarQuery(output,input){
 const s=output.summary;assert.ok(['planar-line-query','planar-bezier-query'].includes(s.demo));
 assert.equal(s.source_unchanged,true);assert.equal(s.precision,'f32');
 assert.equal(s.complete_within_tolerance,s.unresolved.length===0);assert.ok(s.scale_m>0&&Number.isFinite(s.tolerance_m));
 assert.equal(s.display_scale_m,s.scale_m);const e=s.tolerance_m/s.scale_m;
 const lerp=(a,b,t)=>a.map((x,i)=>x*(1-t)+b[i]*t);
 const evaluate=(points,t)=>{let q=points.map(p=>p.map(x=>x/s.scale_m));while(q.length>1)q=q.slice(0,-1).map((p,i)=>lerp(p,q[i+1],t));return q[0];};
 for(const hit of s.intersections){
  assert.ok(hit.t1>=0&&hit.t1<=1&&hit.t2>=0&&hit.t2<=1);assert.equal(hit.point_m[2],0);
  const p=hit.point_m.map(x=>x/s.scale_m),a=evaluate(s.first_control_points_m,hit.t1),b=evaluate(s.second_control_points_m,hit.t2);
  for(const q of[a,b])assert.ok(Math.hypot(p[0]-q[0],p[1]-q[1])<=e+256*2**-23,JSON.stringify({p,q,e}));
 }
 if(s.demo==='planar-line-query'){
  if(input.offset_x_ratio===0&&input.offset_y_ratio===0&&input.angle_degrees>0){
   assert.equal(s.complete_within_tolerance,true);assert.equal(s.intersections.length,1);
   const h=s.intersections[0];assert.equal(h.t1,.5);assert.equal(h.t2,.5);assert.equal(h.point_m[0],0);assert.equal(h.point_m[1],0);
  }
  if(input.angle_degrees===0&&input.offset_y_ratio!==0){assert.equal(s.complete_within_tolerance,true);assert.equal(s.intersections.length,0);}
  if(input.angle_degrees===0&&input.offset_y_ratio===0&&input.offset_x_ratio>0&&input.offset_x_ratio<1){
   assert.equal(s.complete_within_tolerance,false);assert.equal(s.intersections.length,2);assert.ok(s.intersections.every(h=>h.kind==='Overlap'));
  }
  if(input.angle_degrees===0&&input.offset_y_ratio===0&&input.offset_x_ratio===2){assert.equal(s.complete_within_tolerance,true);assert.equal(s.intersections.length,1);assert.equal(s.intersections[0].kind,'Tangent');}
 }
 if(s.demo==='planar-line-query'&&s.complete_within_tolerance){
  const [a,b]=s.first_control_points_m.map(p=>p.map(x=>x/s.scale_m)),[c,d]=s.second_control_points_m.map(p=>p.map(x=>x/s.scale_m));
  const sub=(a,b)=>a.map((x,i)=>x-b[i]),cross=(a,b)=>a[0]*b[1]-a[1]*b[0],u=sub(b,a),v=sub(d,c),w=sub(c,a),den=cross(u,v);
  if(den!==0){const t=cross(w,v)/den,r=cross(w,u)/den;const inside=t>=0&&t<=1&&r>=0&&r<=1;assert.equal(s.intersections.length,inside?1:0);
   if(inside){const h=s.intersections[0],p=lerp(a,b,t);assert.ok(Math.hypot(h.point_m[0]/s.scale_m-p[0],h.point_m[1]/s.scale_m-p[1])<=e+1e-12);}}
 }
 if(s.demo==='planar-bezier-query'){
  assert.equal(s.complete_within_tolerance,false);assert.ok(s.unresolved.every(r=>r.ranges.length===2));
  if(input.cut_x_ratio===0&&s.tolerance_m/s.scale_m>=9e-6){
   const b=input.bend_ratio,expected=b>1?3:1;assert.equal(s.intersections.length,expected);
   const native=s.intersections.map(h=>h.t1).sort((a,b)=>a-b),roots=b>1?[.5*(1-Math.sqrt(1-8/(2+6*b))),.5,.5*(1+Math.sqrt(1-8/(2+6*b)))]:[.5];
   for(let i=0;i<roots.length;i++)assert.ok(Math.abs(native[i]-roots[i])<.001);
  }
 }
 assert.ok(output.scene.lines.every(line=>line.points.every(p=>p.every(Number.isFinite))));
}
