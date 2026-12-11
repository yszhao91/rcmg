// 验收原生编辑回执；不在前端执行切分/节点插入。
import assert from 'node:assert/strict';
export function assertCurveEdit(output,input,id){
 const s=output.summary;assert.equal(s.demo,id);assert.equal(s.precision,'native f64');assert.equal(s.source_unchanged,true);
 assert.equal(s.parts.length,id==='curve-split'?2:1);assert.equal(output.scene.lines.length,s.parts.length+1);
 const tolerance=256*Number.EPSILON*Math.max(1,Math.abs(input.origin_m),input.scale_m);
 for(const part of s.parts){
  const [a,b]=part.native_domain;assert.ok(a<b);assert.equal(part.samples.length,input.segments+1);
  for(const row of part.samples){assert.ok(row.point_m.every(Number.isFinite));assert.ok(row.error_m<=tolerance,JSON.stringify({input,row,tolerance}));
   for(let axis=0;axis<3;axis++)assert.ok(Math.abs(row.point_m[axis]-row.source_point_m[axis])<=tolerance);
   if(input.family==='line'){
    const expected=[input.origin_m+input.scale_m*row.source_parameter,input.scale_m*row.source_parameter,0];
    row.point_m.forEach((x,i)=>assert.ok(Math.abs(x-expected[i])<=tolerance));
   }
   if(input.family==='bezier'){
    const t=row.source_parameter;const expected=[input.origin_m+2*input.scale_m*t,4*input.scale_m*t*(1-t),0];
    row.point_m.forEach((x,i)=>assert.ok(Math.abs(x-expected[i])<=tolerance));
   }
  }
 }
}
