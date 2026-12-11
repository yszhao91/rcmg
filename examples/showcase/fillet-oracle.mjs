// 独立圆方程、切距及弦高检查；不生成演示答案。
import assert from 'node:assert/strict';
const sub=(a,b)=>a.map((x,i)=>x-b[i]),add=(a,b)=>a.map((x,i)=>x+b[i]),mul=(a,s)=>a.map(x=>x*s);
const dot=(a,b)=>a.reduce((s,x,i)=>s+x*b[i],0),norm=a=>Math.hypot(...a),unit=a=>mul(a,1/norm(a));
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
export function assertPolylineFillet(output,input){
 const s=output.summary,r=input.radius_m,tol=input.chord_tolerance_m,points=input.points_m;
 assert.equal(s.demo,'polyline-fillet');assert.equal(s.input_points,points.length);
 assert.ok(s.output_points<=input.max_output_points);
 const circles=[];let last=0,overlap=false,upper=points.length;
 for(let i=1;i+1<points.length;i++){
  const a=sub(points[i-1],points[i]),b=sub(points[i+1],points[i]);
  const u=unit(a),v=unit(b),angle=Math.acos(Math.max(-1,Math.min(1,dot(u,v))));
  if(Math.abs(angle-Math.PI)<1e-10){last=0;continue;}
  const distance=r/Math.tan(angle/2),center=add(points[i],mul(unit(add(u,v)),r/Math.sin(angle/2)));
  overlap ||= distance>Math.min(norm(a),norm(b))+1e-9 || last+distance>norm(a)+1e-9;last=distance;
  circles.push({center,normal:unit(cross(u,v)),start:add(points[i],mul(u,distance)),end:add(points[i],mul(v,distance))});
  const step=2*Math.acos(Math.max(-1,Math.min(1,1-tol/r)));
  upper+=2*Math.max(1,Math.ceil((Math.PI-angle)/step));
 }
 if(s.status==='rejected'){
  assert.ok(s.error_reason);assert.equal(s.output_points,0);
  if(!overlap&&r>0&&tol>0&&input.max_output_points>=upper)assert.fail('Feasible independently bounded fillets were rejected');
  return;
 }
 assert.equal(s.status,'rounded');assert.ok(!overlap);assert.equal(s.error_reason,null);
 const result=output.scene.lines.find(l=>l.color==='#285ed0').points;
 assert.equal(result.length,s.output_points);assert.deepEqual(result[0],points[0]);assert.deepEqual(result.at(-1),points.at(-1));
 const epsilon=1e-9*Math.max(1,...points.flat().map(Math.abs),Math.abs(r));
 const on=(p,c)=>Math.abs(norm(sub(p,c.center))-r)<epsilon&&Math.abs(dot(sub(p,c.center),c.normal))<epsilon;
 for(const p of result)assert.ok(circles.some(c=>on(p,c))||points.some(q=>norm(sub(p,q))<epsilon));
 for(const c of circles){
  assert.ok(result.some(p=>norm(sub(p,c.start))<epsilon));assert.ok(result.some(p=>norm(sub(p,c.end))<epsilon));
  for(let i=1;i<result.length;i++)if(on(result[i-1],c)&&on(result[i],c)){
   const midpoint=mul(add(result[i-1],result[i]),.5);assert.ok(r-norm(sub(midpoint,c.center))<=tol+epsilon);
  }
 }
}
