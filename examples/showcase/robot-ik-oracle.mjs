// 独立平面3R三角恒等式检查；不做IK求解，不进入生产网页运行时。
import assert from 'node:assert/strict';
export function assertRobotIK(output,input){
 const s=output.summary;
 assert.equal(s.demo,'robot-position-ik');
 const reach=input.lengths_m.reduce((a,b)=>a+b,0);
 assert.equal(s.outside_outer_reach,Math.hypot(input.target_x_m,input.target_y_m)>reach);
 const positions=q=>{
   let angle=0,x=0,y=0;const result=[[0,0,0]];
   for(let i=0;i<3;i++){angle+=q[i];x+=input.lengths_m[i]*Math.cos(angle);y+=input.lengths_m[i]*Math.sin(angle);result.push([x,y,0]);}
   return result;
 };
 const check=(actual,expected)=>{
  assert.equal(actual.length,expected.length);
  for(let i=0;i<actual.length;i++)for(let j=0;j<3;j++)assert.ok(Math.abs(actual[i][j]-expected[i][j])<=reach*2e-12);
 };
 check(s.initial_positions_m,positions(input.initial_angles_rad));
 if(s.status==='converged'){
  assert.ok(Array.isArray(s.solution_angles_rad));
  const expected=positions(s.solution_angles_rad);check(s.joint_positions_m,expected);
  const p=expected.at(-1),residual=Math.hypot(p[0]-input.target_x_m,p[1]-input.target_y_m);
  assert.ok(residual<input.tolerance_m);assert.ok(Math.abs(residual-s.position_residual_m)<=reach*2e-12);
  assert.equal(s.outside_outer_reach,false);
 }else{
  assert.equal(s.status,'unresolved');assert.equal(s.solution_angles_rad,null);
  assert.equal(s.joint_positions_m,null);assert.equal(s.position_residual_m,null);
 }
}
