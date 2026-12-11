// 仅验收用解析形状oracle；网页不调用，不从库的四面体求和重建期望值。
import assert from 'node:assert/strict';
export const measurementCases=['mesh-surface-properties','mesh-mass-properties'];
const near=(a,b)=>assert.ok(Number.isFinite(a)&&Math.abs(a-b)<=2e-10*Math.max(1,Math.abs(a),Math.abs(b)),`${a} != ${b}`);
const vector=(a,b)=>{assert.equal(a.length,b.length);a.forEach((x,i)=>near(x,b[i]));};
const tensor=(m,c)=>[[m*(c[1]**2+c[2]**2),-m*c[0]*c[1],-m*c[0]*c[2]],[-m*c[0]*c[1],m*(c[0]**2+c[2]**2),-m*c[1]*c[2]],[-m*c[0]*c[2],-m*c[1]*c[2],m*(c[0]**2+c[1]**2)]];
export function assertMeasurement(output,input,id){
 const s=output.summary,p=s.properties;assert.equal(s.demo,id);
 const reject=(input.cancel_after===2)||(input.max_vertices===2)||(input.shape==='open')||(Array.isArray(input.triangles)&&input.triangles.some(t=>t.some(i=>i>=input.vertices_m.length)));
 if(reject){assert.equal(s.status,'rejected');assert.equal(p,null);assert.ok(s.error_reason);return;}
 assert.equal(s.status,'measured',JSON.stringify(s));assert.equal(s.error_reason,null);
 if(Array.isArray(input.vertices_m))return; // 作者任意输入另有原生/WASM一致性，不伪装成解析形状。
 const {width_m:w,height_m:h,depth_m:d,shift_m:shift,cut_ratio:r}=input;
 if(id==='mesh-surface-properties'){
  let area,c;
  if(input.shape==='triangle'){area=w*h/2;c=[w/3,h/3,0];}
  else{area=w*h*(1-r*r);const hole=input.shape==='hole'?[w*(1+r)/4,h*(1+r)/4]:[w/2,h*(1-r/2)];c=[(w/2-r*r*hole[0])/(1-r*r),(h/2-r*r*hole[1])/(1-r*r),0];}
  const a=input.tilt_degrees*Math.PI/180,expected=[c[0]+shift,c[1]*Math.cos(a)+shift,c[1]*Math.sin(a)+shift];
  near(p.area_m2,area);vector(p.surface_centroid_m,expected);return;
 }
 const shape=input.shape;let volume=w*h*d,c=[w/2,h/2,d/2],area=2*(w*h+h*d+w*d);
 let matrix=[[volume*(h*h+d*d)/12,0,0],[0,volume*(w*w+d*d)/12,0],[0,0,volume*(w*w+h*h)/12]];
 if(shape==='tetrahedron'){
  volume/=6;c=[w/4,h/4,d/4];matrix=[[volume*3*(h*h+d*d)/80,volume*w*h/80,volume*w*d/80],[volume*w*h/80,volume*3*(w*w+d*d)/80,volume*h*d/80],[volume*w*d/80,volume*h*d/80,volume*3*(w*w+h*h)/80]];
 }else if(shape==='cavity'){
  const inner=volume*r**3,ci=[w,h,d].map(x=>x*((1-r)*input.cavity_offset+r/2)),outer=volume;volume-=inner;
  const result=c.map((x,i)=>(outer*x-inner*ci[i])/volume),a=tensor(outer,c.map((x,i)=>x-result[i])),b=tensor(inner,ci.map((x,i)=>x-result[i]));
  matrix=matrix.map((row,i)=>row.map((x,j)=>x*(1-r**5)+a[i][j]-b[i][j]));c=result;area*=1+r*r;
 }
 near(p.volume_m3,volume);near(p.boundary_signed_volume_m3,shape==='reversed'?-volume:volume);
 c=c.map(x=>x+shift);vector(p.volume_centroid_m,c);matrix.forEach((row,i)=>vector(p.inertia_centroid_m5[i],row));
 const move=tensor(volume,c);matrix.forEach((row,i)=>vector(p.inertia_origin_m5[i],row.map((x,j)=>x+move[i][j])));
 if(shape!=='tetrahedron')near(p.surface_area_m2,area);
}
