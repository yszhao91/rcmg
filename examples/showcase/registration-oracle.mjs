// 仅测试：独立复算公开矩阵、最近点RMS、高斯似然和刚体组合，不用于页面求解。
import assert from 'node:assert/strict';
const close=(a,b,eps=1e-8)=>assert.ok(Number.isFinite(a)&&Math.abs(a-b)<=eps*Math.max(1,Math.abs(b)),`${a} != ${b}`);
const apply=(m,p)=>[0,1,2].map(r=>m[3][r]+p.reduce((s,x,c)=>s+x*m[c][r],0));
const norm=p=>Math.hypot(...p),delta=(a,b)=>a.map((x,i)=>x-b[i]);
function inverse(a){
 const [x,y,z]=a, cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
 const rows=[cross(y,z),cross(z,x),cross(x,y)],det=x.reduce((s,v,i)=>s+v*rows[0][i],0);
 assert.ok(det>0);return rows.map(row=>row.map(v=>v/det));
}
export function assertRegistration(output,input,id){
 const s=output.summary;
 if(id==='odometry-rigid'){
  let p=[0,0,0],yaw=0;assert.equal(s.positions_m.length,input.steps+1);
  for(let i=0;i<input.steps;i++){
   p=[p[0]+Math.cos(yaw)*input.forward_m,p[1]+Math.sin(yaw)*input.forward_m,0];yaw+=input.turn_rad;
   p.forEach((v,j)=>close(s.positions_m[i+1][j],v));
  }
  const heading=apply(s.final_transform,[1,0,0]);close(heading[0],p[0]+Math.cos(yaw));close(heading[1],p[1]+Math.sin(yaw));return;
 }
 const {source_m:source,target_m:target}=s.inputs;
 assert.equal(source.length,target.length);assert.equal(source.length,input.shape==='room'?3*(input.layers+1)**2:30*input.layers);
 assert.equal(output.scene.lines.length,2);assert.ok(output.scene.lines.every(l=>l.points_only));
 if(s.status==='rejected'){
  assert.ok(['NoCorrespondences','NoDistributions','InsufficientCorrespondences'].includes(s.error));
  assert.equal(output.frames.length,1);return;
 }
 assert.equal(s.status,'candidate');assert.ok(s.iterations<=input.maximum_iterations);
 const m=s.transform;assert.equal(m.length,4);assert.deepEqual(m.map(c=>c[3]),[0,0,0,1]);
 for(let a=0;a<3;a++)for(let b=0;b<3;b++)close(m[a].slice(0,3).reduce((n,x,i)=>n+x*m[b][i],0),a===b?1:0);
 const points=source.map(p=>apply(m,p));
 close(s.known_pair_rms_m,Math.sqrt(points.reduce((n,p,i)=>n+norm(delta(p,target[i]))**2,0)/points.length));
 assert.equal(output.frames.length,2);
 const displayed=output.scene.lines[1].points;points.forEach((p,i)=>p.forEach((v,j)=>close(displayed[i][j],v)));
 if(id==='registration-icp'){
  const distances=points.map(p=>Math.min(...target.map(q=>norm(delta(p,q))))).filter(d=>d<=input.gate_m);
  assert.equal(s.matched_points,distances.length);
  close(s.rms_m,Math.sqrt(distances.reduce((n,d)=>n+d*d,0)/distances.length));
 }else{
  const origin=[0,1,2].map(i=>Math.min(...target.map(p=>p[i]))),res=input.resolution_m;
  const ratio=.55,c1=10*(1-ratio),c2=ratio/(res**3),d1=-Math.log(c1+c2)+Math.log(c2);
  const width=-2*Math.log((-Math.log(c1*Math.exp(-.5)+c2)+Math.log(c2))/d1);
  const models=s.gaussian_cells.map(c=>({...c,inverse:inverse(c.covariance_m2)}));
  let total=0,covered=0;
  for(const p of points){
   const key=p.map((x,i)=>Math.floor((x-origin[i])/res));let hit=false;
   for(const c of models){
    if(!key.every((k,i)=>Math.abs(k-c.key[i])<=1))continue;
    hit=true;const d=delta(p,c.mean_m),q=c.inverse.map(row=>row.reduce((n,x,i)=>n+x*d[i],0));
    total+=Math.exp(-.5*width*d.reduce((n,x,i)=>n+x*q[i],0));
   }
   covered+=Number(hit);
  }
  close(s.mean_response,total/points.length,1e-7);assert.equal(s.matched_points,covered);
  close(s.cost,.5*points.length*(27-s.mean_response),1e-7);
 }
}
