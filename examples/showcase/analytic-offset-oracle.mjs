// 独立测试oracle：线支持线的解析垂距、圆半径关系；不进入网页计算内核。
import assert from 'node:assert/strict';
export function assertAnalyticOffset(output,input){
 const s=output.summary,eps=input.precision==='f32'?2**-23:Number.EPSILON;
 assert.ok(['analytic-line-offset','analytic-circular-offset'].includes(s.demo));assert.equal(s.precision,input.precision);
 assert.equal(s.source_unchanged,true);assert.equal(s.display_scale_m,s.scale_m);assert.ok(s.scale_m>0&&Number.isFinite(s.scale_m));
 const close=(a,b,scale=s.scale_m)=>assert.ok(Number.isFinite(a)&&Math.abs(a-b)<=128*eps*Math.max(Math.abs(scale),Math.abs(b)),`${a} versus ${b}`);
 const raw=s.source_points_m,offset=s.offset_points_m;assert.equal(raw.length,input.segments+1);
 if(s.status==='offset'){assert.deepEqual(s.result_native_domain,s.native_domain);assert.deepEqual(s.result_metadata,s.source_metadata);}
 const [px,py]=s.pick_point_m;
 if(s.source_kind==='line'){
  assert.equal(s.status,'offset');assert.equal(s.result_kind,'line');assert.equal(offset.length,raw.length);
  const a=raw[0],b=raw.at(-1),dx=(b[0]-a[0])/s.scale_m,dy=(b[1]-a[1])/s.scale_m,len=Math.hypot(dx,dy),nx=-dy/len,ny=dx/len;
  const angle=input.angle_degrees*Math.PI/180,sign=input.reverse?1:-1;
  close(a[0],sign*s.scale_m*Math.cos(angle));close(a[1],sign*s.scale_m*Math.sin(angle));
  close(b[0],-sign*s.scale_m*Math.cos(angle));close(b[1],-sign*s.scale_m*Math.sin(angle));
  for(let n=0;n<raw.length;n++){close(offset[n][0],raw[n][0]+nx*s.distance_m);close(offset[n][1],raw[n][1]+ny*s.distance_m);assert.equal(offset[n][2],raw[n][2]);}
  close(s.picked_signed_distance_m,nx*(px-a[0])+ny*(py-a[1]));
  close(Math.hypot(a[0],a[1]),s.scale_m);close(Math.hypot(b[0],b[1]),s.scale_m);
 }else{
  assert.ok(['circle','arc'].includes(s.source_kind));
  assert.ok(s.source_metadata.normal[0]===0&&s.source_metadata.normal[1]===0&&s.source_metadata.normal[2]===(input.reverse?-1:1));
  close(raw[0][0],s.scale_m);close(raw[0][1],0);
  if(s.source_kind==='arc'){assert.equal(s.source_metadata.clockwise,input.clockwise);const angle=input.end_angle_degrees*Math.PI/180;close(raw.at(-1)[0],s.scale_m*Math.cos(angle));close(raw.at(-1)[1],s.scale_m*Math.sin(angle));}
  const sign=(input.reverse?-1:1)*(s.source_kind==='arc'&&input.clockwise?-1:1),radius=s.scale_m-sign*s.distance_m;
  for(const p of raw)close(Math.hypot(p[0],p[1]),s.scale_m);
  close(s.picked_signed_distance_m,-sign*(Math.hypot(px,py)-s.scale_m));
  if(radius<=0){assert.equal(s.status,'rejected');assert.equal(s.error,'InvalidDomain');assert.equal(offset,null);assert.equal(s.result_kind,null);}
  else{assert.equal(s.status,'offset');assert.equal(s.result_kind,s.source_kind);assert.equal(offset.length,raw.length);for(const p of offset)close(Math.hypot(p[0],p[1]),radius);}
 }
 assert.ok(output.scene.lines.every(l=>l.points.every(p=>p.every(Number.isFinite))));
}
