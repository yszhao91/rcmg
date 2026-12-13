// 仅用不相交圆孔、矩形内腔和对称剖切的解析体积作独立oracle，不生成显示几何。
import assert from 'node:assert/strict';
const near=(a,b,t)=>assert.ok(Number.isFinite(a)&&Math.abs(a-b)<=t,`${a} != ${b}; budget=${t}`);
export function assertHousing(output,input){
  const s=output.summary,f=Math.fround,scale=f(input.scale);
  assert.equal(s.demo,'boolean-housing');
  const [w,d,h]=[f(4*scale),f(3*scale),f(1.5*scale)],wall=f(f(input.wall_m)*scale),r=f(f(input.radius_m)*scale);
  const holes=input.rows*input.columns,n=1+holes+Number(input.side_ports);
  assert.equal(s.floor_holes,holes);assert.equal(s.steps.length,n+Number(input.finish!=='none'));
  assert.equal(output.frames.length,1+n+2*Number(input.finish!=='none'));
  near(s.wall_m,wall,1e-12);near(s.radius_m,r,1e-12);
  near(s.geometric_tolerance_m,f(input.geometric_tolerance_m??1e-6),1e-12);
  assert.ok(s.f32_vertex_spacing_m>0&&s.f32_vertex_spacing_m<s.geometric_tolerance_m);
  let expected=w*d*h-f(w-f(2*wall))*f(d-f(2*wall))*f(h-wall);
  for(let i=0;i<s.steps.length;i++){
    if(i>0&&i<n)expected-=(i>holes?2:1)*Math.PI*r*r*wall;
    if(i===n){expected*=.5;if(input.finish==='union')expected+=f(w*f(.6))*f(d+f(2*wall))*f(h+f(2*wall));}
    const step=s.steps[i];assert.equal(step.audit_present,true);assert.equal(step.solids,1);
    assert.equal(step.face_sources.length,step.faces);assert.ok(step.face_sources.every(row=>row.length>0));
    near(step.analytic_volume_m3,expected,1e-10);
    const roundoff=(w*d*h+Math.abs(expected))*256*2**-23;
    const chord=(holes+2)*2*Math.PI*r*step.mass_chord_tolerance_m*wall;
    near(step.volume_m3,expected,roundoff+chord);
    near(step.volume_error_m3,step.volume_m3-expected,1e-10);
  }
  const source=s.steps[n-1];assert.equal(source.cylindrical_faces,holes+2*Number(input.side_ports));
  assert.ok(source.faces>6&&source.inner_loops>=2*holes,'must retain an actual hollow perforated model');
  assert.deepEqual(s.final,s.steps.at(-1));
  assert.ok(output.scene.triangles.length>0&&output.scene.lines.length>0);
}
