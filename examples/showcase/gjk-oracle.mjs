// 解析球距/盒距独立复核真实 Owner 回执，绝不在页面替代 GJK。
import assert from 'node:assert/strict';
export function assertGjk(output,input){
 const s=output.summary,shape=s.shapes;let gap;
 if(shape.kind==='sphere'){
  const [a,b]=shape.centers_m;gap=Math.max(0,Math.hypot(...a.map((x,i)=>x-b[i]))-2*shape.radius_m);
 }else{
  const [a,b]=shape.min_m,[c,d]=shape.max_m;
  gap=Math.hypot(...a.map((x,i)=>Math.max(0,b[i]-c[i],x-d[i])));
 }
 assert.ok(Math.abs(gap-s.analytic_gap_m)<1e-10);
 assert.ok(s.iterations<=input.maximum_iterations);
 if(s.status==='within_tolerance')assert.ok(gap<=input.tolerance_m+1e-10,JSON.stringify(s));
 else if(s.status==='separated')assert.ok(gap>input.tolerance_m-1e-10,JSON.stringify(s));
 else {assert.equal(s.status,'unresolved');assert.ok(['IterationLimit','Stalled','NumericRange'].includes(s.stop_reason));}
 if(input.maximum_iterations===0){assert.equal(s.status,'unresolved');assert.equal(s.iterations,0);assert.equal(s.upper_distance_m,null);}
 assert.ok(s.lower_distance_m<=gap+1e-10,JSON.stringify(s));
 if(s.upper_distance_m!==null)assert.ok(s.upper_distance_m+1e-10>=gap,JSON.stringify(s));
 assert.equal(output.scene.dimension,3);assert.ok(output.scene.lines.length>=6);
}
