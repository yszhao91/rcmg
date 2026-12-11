// 测试侧独立解析关系：不参与网页计算，不作为第二套生产内核。
import assert from 'node:assert/strict';
const near=(a,b)=>assert.ok(Math.abs(a-b)<=2e-12*Math.max(1,Math.abs(b)),`${a} != ${b}`);
const unit=a=>{const n=Math.hypot(...a);return a.map(x=>x/n);};
const sub=(a,b)=>a.map((x,i)=>x-b[i]);
export function assertDisplacement(output,input,id){
 const s=output.summary;assert.equal(s.demo,id);assert.equal(s.source_unchanged,true);
 if(id==='mesh-displacement'){
  const vertices=input.vertices_m,faces=input.faces;
  let failure=null;
  if(vertices.length>input.max_vertices||faces.length>input.max_faces||faces.reduce((n,f)=>n+f.length,0)>input.max_corners||faces.some(f=>f.length>input.max_face_corners))failure='BudgetExceeded';
  else if(faces.some(f=>f.some(i=>i>=vertices.length)))failure='InvalidIndex';
  else if(input.distance_m!==0&&faces.length===2)failure='AmbiguousVertexNormal';
  if(failure){assert.equal(s.status,'rejected');assert.ok(s.error_reason.startsWith(failure),s.error_reason);assert.equal(s.result_vertices_m,null);return;}
  assert.equal(s.status,'displaced');assert.deepEqual(s.faces,faces);assert.equal(s.result_vertices_m.length,vertices.length);
  const attached=new Set(faces.flat());
  for(let i=0;i<vertices.length;i++)for(let axis=0;axis<3;axis++){
   // 独立已知形状：六正交面的立方体，每轴d/√3；凹面/孤立点沿+Z或不动。
   const shift=input.distance_m===0||!attached.has(i)?0:faces.length===6?Math.sign(vertices[i][axis]-(Math.min(...vertices.map(p=>p[axis]))+Math.max(...vertices.map(p=>p[axis])))/2)*input.distance_m/Math.sqrt(3):axis===2?input.distance_m:0;
   near(s.result_vertices_m[i][axis],vertices[i][axis]+shift);
  }
  if(s.preview_diagnostics.length)throw new Error('Valid fixture must have filled polygon preview: '+JSON.stringify(s.preview_diagnostics));
  return;
 }
 const p=input.points_m,closed=p.length>2&&p[0].every((x,k)=>x===p.at(-1)[k]),n=closed?p.length-1:p.length;
 if(p.length>input.max_output_points){assert.equal(s.error_reason,'PointBudget');return;}
 if(closed&&n===2&&input.distance_m!==0){assert.equal(s.error_reason,'InvalidDirection');return;}
 assert.equal(s.status,'displaced');assert.equal(s.result_points_m.length,p.length);
 for(let i=0;i<p.length;i++){
  const k=closed?i%n:i;
  const incoming=unit(sub(p[k],p[k===0?closed?n-1:0:k-1]));
  const outgoing=unit(sub(p[k===n-1?closed?0:k:k+1],p[k]));
  const a=!closed&&k===0?outgoing:incoming,b=!closed&&k===n-1?incoming:outgoing;
  const d=input.distance_m*(1+input.turn_gain*Math.hypot(...sub(b,a)));
  if(d===0){assert.deepEqual(s.result_points_m[i],p[i]);continue;}
  const tangent=unit(a.map((x,j)=>x+b[j])),r=unit(input.reference_direction);
  const dot=tangent.reduce((x,v,j)=>x+v*r[j],0);
  const normal=unit(input.normal_policy==='projected'?r.map((x,j)=>x-dot*tangent[j]):[r[1]*tangent[2]-r[2]*tangent[1],r[2]*tangent[0]-r[0]*tangent[2],r[0]*tangent[1]-r[1]*tangent[0]]);
  normal.forEach((v,j)=>near(s.result_points_m[i][j],p[i][j]+v*d));
 }
}
