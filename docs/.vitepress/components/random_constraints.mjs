// 只生成原求解器的输入。所有约束计算、曲线求值与诊断留在 Rust/WASM。
export function constraintInput(id, value, real, integer) {
  if(id==='constraint-curve-weight')return {...value,rise_m:real(.25,1.6),spline:!!integer(0,1)};
  if(id==='constraint-normal-axis')return {...value,tilt_rad:real(-1.45,1.45)};
  if(id==='constraint-curve-direction')return {...value,angle_rad:real(.25,1.35)};
  if(id==='constraint-equal-angle-points')return {...value,reference_rad:real(.3,2.5),mirror:!!integer(0,1)};
  if(id==='constraint-curve-length-relation')return {...value,radius_m:real(.5,1.5),ratio:real(.5,2),offset_m:real(-.25,.5)};
  if(id==='constraint-distance-relation-points'){
    value.base_m=real(.6,1.5);value.ratio=real(.5,2);value.offset_m=real(-.25,.5);return value;
  }
  if(id==='constraint-arc-sagitta-points'||id==='constraint-system-chord-sagitta'){
    value.chord_m=real(.6,2);value.sagitta_m=real(.25,1.5);value.bulge=integer(0,1)?'up':'down';
    if(id==='constraint-arc-sagitta-points')return value;
    value.probe_x_m=real(-1.5,1.5);value.probe_y_m=real(-1.5,1.5);return value;
  }
  if(id==='constraint-curve-length'){
    if(value.fixed_source){
      const factor=real(.8,1.2);value.target_length_m*=factor;value.initial_length_m*=factor;
    }else {value.target_length_m=real(.2,4);value.initial_length_m=real(.2,4);}
    return value;
  }
  value.scale=real(.5,2); value.perturbation=real(.03,.18);
  value.angle=real(.5,1.2); value.method='auto';
  if(id.includes('system-')) {
    if(id.endsWith('-four-bar')){value.drive_angle_rad=real(.32,1.28);value.coupler_ratio=real(2.55,3.7);}
    if(id.endsWith('-rectangle') || id.endsWith('-local-region')) {
      value.target_width_m=real(.6,5);value.target_height_m=real(.5,4);
    }
    if(id.endsWith('-drag'))value.drag_target=[3*value.scale,4*value.scale,0];
    return value;
  }
  if(id.includes('angle') || id.includes('arc-length-points')) {
    value.branch=['minor','reflex','ccw','cw'][integer(0,3)];
    if(value.branch==='reflex')value.angle=2*Math.PI-value.angle;
  }
  if(id.includes('distance-points'))value.side=['left','right','unsigned'][integer(0,2)];
  if(id.includes('tangent'))value.mode=['external','internal'][integer(0,1)];
  if(id==='constraint-point-on-curve') {
    value.curve=['line','circle','arc','parabola','hyperbola','rational','ellipse','elliptic-arc','bezier','bspline','bspline-open','bspline-repeated','bspline-large'][integer(0,12)];
    value.fraction=real(0,1);
    value.solve_for=integer(0,1)?'parameter':'point';
  }
  if(id==='constraint-curve-continuity')value.continuity=['G0','G1','G2'][integer(0,2)];
  if(id==='constraint-curve-continuity'||id==='constraint-curve-tangent')value.alignment=['same','opposite'][integer(0,1)];
  return value;
}
