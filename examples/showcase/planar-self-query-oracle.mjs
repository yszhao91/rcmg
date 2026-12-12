// 独立Bezier Bernstein式/已知根与参数身份oracle；测试代码，不供页面计算几何。
import assert from 'node:assert/strict';
export function assertPlanarSelfQuery(output,input){
 const s=output.summary;assert.equal(s.demo,'planar-self-query');assert.equal(s.source_unchanged,true);assert.equal(s.precision,'f32');
 assert.ok(Number.isFinite(s.tolerance_m)&&s.tolerance_m>0);assert.equal(s.complete_within_tolerance,s.unresolved.length===0);
 const scale=s.display_scale_m,e=s.tolerance_m/scale,c=s.control_points_m.map(p=>p.map(x=>x/scale));
 const at=t=>[0,1].map(axis=>c[0][axis]*(1-t)**3+3*c[1][axis]*t*(1-t)**2+3*c[2][axis]*t*t*(1-t)+c[3][axis]*t**3);
 for(const hit of s.intersections){
  assert.ok(hit.t1>=0&&hit.t2<=1&&hit.t1<hit.t2);assert.equal(hit.point_m[2],0);
  const a=at(hit.t1),b=at(hit.t2),p=hit.point_m.map(x=>x/scale);
  assert.ok(Math.hypot(a[0]-b[0],a[1]-b[1])<=e,JSON.stringify({a,b,e,input}));
  for(const q of[a,b])assert.ok(Math.hypot(q[0]-p[0],q[1]-p[1])<=e);
 }
 if(input.return_x_ratio===13&&input.end_x_ratio>13){assert.equal(s.complete_within_tolerance,true);assert.equal(s.intersections.length,0);}
 else {assert.equal(s.complete_within_tolerance,false);assert.ok(s.unresolved.some(r=>r.reason==='SelfIntersectionCoverage'));}
 if(input.return_x_ratio===0&&input.end_x_ratio>0&&input.end_x_ratio<13){
  const k=input.end_x_ratio,d=Math.sqrt((39-3*k)/(39+k));
  assert.equal(s.intersections.length,1);assert.ok(Math.abs(s.intersections[0].t1-(1-d)/2)<1e-4);assert.ok(Math.abs(s.intersections[0].t2-(1+d)/2)<1e-4);
 }
 if(input.return_x_ratio===0&&(input.end_x_ratio>13||input.end_x_ratio===0))assert.equal(s.intersections.length,0);
 assert.ok(output.scene.lines.every(line=>line.points.every(p=>p.every(Number.isFinite))));
}
