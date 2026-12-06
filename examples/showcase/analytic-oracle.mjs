// 独立数学关系验证；供Node/WASM与真实浏览器复用，避免通用绝对容差吞掉精度回退。
import assert from 'node:assert/strict';

export function assertAnalyticPrecision(output,input){
  const s=output.summary;
  assert.equal(s.precision,input.precision);
  const narrow=s.precision==='f32',epsilon=narrow?2**-23:Number.EPSILON;
  assert.equal(s.scale_m,narrow?Math.fround(input.scale_m):input.scale_m);
  assert.equal(s.radius_m,s.scale_m*0.5);
  const expected={pi:Math.PI,tau:2*Math.PI,e:Math.E};
  for(const [name,value] of Object.entries(expected))assert.equal(s.constants[name],narrow?Math.fround(value):value,name);
  const close=(actual,target,name)=>{
    assert.ok(Number.isFinite(actual)&&actual>0,name);
    assert.ok(Math.abs(actual/target-1)<=64*epsilon,`${name}: ${actual}/${target}`);
  };
  const r=s.radius_m,h=s.scale_m;
  close(s.sphere_area_m2,4*Math.PI*r*r,'sphere area');
  close(s.sphere_volume_m3,(4/3)*Math.PI*r*r*r,'sphere volume');
  close(s.cylinder_area_m2,2*Math.PI*r*(r+h),'cylinder area');
  close(s.cylinder_volume_m3,Math.PI*r*r*h,'cylinder volume');
  assert.ok(Math.abs(3*s.sphere_volume_m3/(s.sphere_area_m2*r)-1)<=64*epsilon,'3V/(Ar)=1');
  for(const name of ['circle_gap_m','ellipse_gap_m']){
    assert.ok(Number.isFinite(s[name])&&s[name]>=0,name);
    assert.ok(s[name]/s.scale_m<=64*epsilon,`${name}: closure at native precision`);
  }
  for(const name of ['axis_parallel','axis_perpendicular','direction2_parallel','direction2_perpendicular','direction3_parallel','direction3_perpendicular'])assert.equal(s[name],true,name);
  assert.deepEqual(s.units,{length:'m',area:'m²',volume:'m³',angle:'rad'});
  assert.equal(output.scene.dimension,2);assert.equal(output.scene.lines.length,2);
  // 同一数据合同承载NURBS原生导数：x=s*t，y=2*s*t*(1-t)，参数无量纲。
  const jet=s.nurbs_jet,scale=s.scale_m;
  assert.equal(jet.parameter,0.5);assert.equal(jet.parameter_unit,'1');
  const expectedJet={point_m:[scale*0.5,scale*0.5,0],
    first_m_per_parameter:[scale,0,0],second_m_per_parameter2:[0,-4*scale,0]};
  for(const [key,target] of Object.entries(expectedJet)){
    assert.equal(jet[key].length,3,key);
    for(let i=0;i<3;i++)assert.ok(Number.isFinite(jet[key][i])
      &&Math.abs(jet[key][i]-target[i])<=Math.abs(scale)*64*epsilon,`${key}[${i}]`);
  }
  for(const line of output.scene.lines){
    assert.equal(line.points.length,65);
    assert.ok(line.points.every(point=>point.length===3&&point.every(Number.isFinite)));
  }
}
