// 独立数值/形状oracle，仅用于验收；网页计算始终调用真实Surface Owner。
import assert from 'node:assert/strict';
export function assertSampleDisplacement(output,input){
 const s=output.summary;assert.equal(s.demo,'sample-displacement');assert.equal(s.source_unchanged,true);
 const points=input.positions_m,field=input.displacements_m;
 const mismatch=points.length!==field.length||points.some((r,i)=>r.length!==field[i]?.length);
 const records=points.length+points.reduce((n,r)=>n+r.length,0);
 if(mismatch||records>input.max_records){
  assert.equal(s.status,'rejected');assert.match(s.error_reason,mismatch?/^ShapeMismatch/:/^RecordBudget/);
  assert.equal(s.result_points_m,null);assert.equal(s.output_points,0);return;
 }
 assert.equal(s.status,'displaced');assert.equal(s.error_reason,null);
 assert.deepEqual(s.row_lengths,points.map(r=>r.length));assert.equal(s.output_points,records-points.length);
 assert.equal(s.result_points_m.length,points.length);
 for(let row=0;row<points.length;row++)for(let col=0;col<points[row].length;col++)for(let axis=0;axis<3;axis++){
  const p=points[row][col][axis],delta=field[row][col][axis]*input.factor;
  assert.equal(s.result_points_m[row][col][axis],delta===0?p:p+delta);
 }
 assert.equal(output.scene.dimension,3);assert.equal(output.frames.length,2);
 assert.deepEqual(output.frames[0].summary.source_points_m,points);
}
