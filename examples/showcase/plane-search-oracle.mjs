// 测试专用解析oracle，不进入网页求交或生产内核。
import assert from 'node:assert/strict';
export function assertPlaneSearch(output,input){
 const s=output.summary;assert.equal(s.demo,'curve-plane-search');const scale=s.nominal_scale_m;
 assert.ok(Number.isFinite(scale)&&scale>0);assert.ok(s.visited_regions<=input.maximum_regions&&s.visited_regions>0);
 assert.equal(s.candidate_count,s.intersections.length);assert.equal(s.unresolved_count,s.unresolved.length);
 assert.equal(s.complete_within_tolerance,s.unresolved.length===0);assert.equal(s.all_ranges_retained_in_receipt,true);
 assert.deepEqual(s.source_domain,input.family==='nurbs'?[2,5]:[0,1]);
 const [a,b]=s.source_domain;const height=s.plane_height_m/scale;const ratio=s.tolerance_m/scale;
 for(const hit of s.intersections){
  assert.ok(hit.parameter>=a&&hit.parameter<=b);assert.ok(hit.point_m.every(Number.isFinite));
  const u=(hit.parameter-a)/(b-a);const x=input.family==='tangent'?u:3*u;
  const y=input.family==='tangent'?(1-2*u)**2:-1+6*u-6*u*u;
  // 解析式与原Bezier/NURBS浮点评价的差独立计入32epsilon归一化舍入界。
  assert.ok(Math.abs(hit.point_m[0]/scale-x)<=32*Number.EPSILON);
  assert.ok(Math.abs(hit.point_m[1]/scale-y)<=32*Number.EPSILON);
  assert.ok(Math.abs(hit.point_m[1]/scale-height)<=ratio+32*Number.EPSILON);
 }
 for(const r of s.unresolved){assert.ok(r.range[0]>=a&&r.range[1]<=b&&r.range[0]<r.range[1]);assert.ok(typeof r.reason==='string');}
 if(!input.provide_bounds){assert.equal(s.complete_within_tolerance,false);assert.ok(s.unresolved.some(r=>r.reason==='MissingConservativeBounds'));}
 if(s.complete_within_tolerance){
  const square=input.family==='tangent'?height:(.5-height)/6;
  const delta=square>=0?Math.sqrt(square)*(input.family==='tangent'?.5:1):NaN;
  const roots=Number.isFinite(delta)?[.5-delta,.5+delta].filter((u,i,v)=>u>=0&&u<=1&&(i===0||u!==v[0])):[];
  for(const u of roots){
   const x=input.family==='tangent'?u:3*u;
   // sqrt及坐标表达各有有限舍入；阈值仍按输入几何m容差，不加固定世界epsilon。
   const best=Math.min(...s.intersections.map(h=>Math.hypot(h.point_m[0]/scale-x,h.point_m[1]/scale-height,h.point_m[2]/scale)));
   assert.ok(best<=ratio+32*Number.EPSILON,`complete report missed analytic root ${u}: ${best} > ${ratio}`);
  }
 }
}
