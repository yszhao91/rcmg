// Curve示例只生成调试输入；沿同一SHA256种子池借用抽样，不实现数学内核。
export function randomCurveInput(id,value,{real,integer,preserveScenario}){
  if(['linear-domains','curve-linear-query'].includes(id)){
    value.scale_exponent=integer(-12,12);
    if(id==='linear-domains'){
      if(value.angle_degrees>0&&value.angle_degrees<180)value.angle_degrees=integer(35,145);
      else if(value.origin_y_ratio!==0)value.origin_y_ratio=real(.3,.8);
      value.origin_x_ratio=value.origin_x_ratio===2?real(1.2,1.8):value.origin_x_ratio<0?real(-1.5,-.2):real(.2,.8);
    }else if(value.line_height_ratio>1)value.line_height_ratio=real(1.2,2);
    else value.origin_x_ratio=value.line_height_ratio===-.5?real(.05,.15):real(-.15,.15);
    return value;
  }
  if(id==='planar-self-query'){
    value.scale_exponent=integer(-12,12);value.height_ratio=real(.8,4.5);value.z_slope_ratio=real(-3,3);
    if(value.return_x_ratio===13)value.end_x_ratio=real(17,22);
    else if(value.end_x_ratio===18)value.end_x_ratio=real(16,22);
    value.reverse=Boolean(integer(0,1));return value;
  }
  if(['planar-line-query','planar-bezier-query'].includes(id)){
    value.scale_exponent=integer(-12,12);value.z_offset_ratio=real(-5,5);
    if(id==='planar-bezier-query')value.bend_ratio=value.bend_ratio>1.5?real(3.5,4.5):real(-.1,.5);
    else {
      if(value.angle_degrees>0&&value.angle_degrees<.001)value.angle_degrees=10**real(-6,-3);
      else if(value.offset_x_ratio===0&&value.offset_y_ratio===0)value.angle_degrees=real(25,150);
      else if(value.angle_degrees===0&&value.offset_y_ratio!==0)value.offset_y_ratio=real(.2,.7);
      else if(value.angle_degrees===0&&value.offset_x_ratio<1)value.offset_x_ratio=real(.2,.8);
      else if(value.angle_degrees>0){value.angle_degrees=real(40,130);value.offset_x_ratio=real(-.3,.3);value.offset_y_ratio=real(.2,.6);}
      if(!preserveScenario)value.reverse=Boolean(integer(0,1));
    }
    return value;
  }
  if(['analytic-line-offset','analytic-circular-offset'].includes(id)){
    value.scale_exponent=integer(value.precision==='f32'?-24:-100,value.precision==='f32'?24:100);
    value.pick_x_ratio=real(.1,2.5);value.pick_y_ratio=real(.1,2.5);
    if(id==='analytic-line-offset'){value.angle_degrees=real(-150,150);value.distance_ratio=real(.1,.8);}
    else{if(value.distance_ratio>1)value.distance_ratio=real(1.1,1.4);else value.distance_ratio=(value.distance_ratio<0?-1:1)*real(.1,.8);value.end_angle_degrees=real(40,280);}
    return value;
  }
  if(id==='curve-coincidence-proof'){
    const a=integer(0,4)/16,b=integer(10,16)/16;value.scale_m=integer(2,16);value.origin_m=real(-2,2);
    if(value.kind==='rounded-alias'){value.origin_m=1e16;value.scale_m=4*integer(1,4);value.first_fraction=Number.MIN_VALUE;value.last_fraction=b;value.other_first_fraction=1;value.other_last_fraction=1-b;}
    else{value.first_fraction=a;value.last_fraction=b;value.other_first_fraction=value.kind==='reverse-line'?1-a:a;value.other_last_fraction=value.kind==='reverse-line'?1-b:b;}
    if(value.kind==='different-nurbs')value.second_bend=real(1.2,1.8);value.display_separation=real(.15,.6);return value;
  }
  if(id==='curve-planar-degeneracy'){
    value.scale_exponent=integer(-150,150);value.tolerance_ratio=value.kind==='line'?real(.15,1.8):real(.1,.4);
    if(value.kind==='held-arc'){value.first_fraction=0;value.last_fraction=Number.EPSILON*real(.1,.8);}
    else{value.first_fraction=integer(0,3)/16;value.last_fraction=integer(12,16)/16;}
    return value;
  }
  if(id==='atan2-differentiation'){value.x=real(.5,3)*(integer(0,1)?1:-1);value.y=real(.5,3)*(integer(0,1)?1:-1);return value;}
  if(id==='cubic-offset-fit'){
    const scale=real(.8,1.2);value.scale_m*=scale;value.distance_m*=scale;value.tolerance_m*=scale;
    value.shape_ratio=real(.7,1.4);value.weight=real(.5,3);return value;
  }
  if(['curve-split','curve-trim'].includes(id)){
    value.first_fraction=real(.1,.45);value.second_fraction=real(.55,.9);value.scale_m*=real(.8,1.2);value.weight=real(.3,4);return value;
  }
  if(id==='curve-differentiation'||(preserveScenario&&id==='parametric-native')){
    value.scale_m*=real(.8,1.2);if(value.fraction!==0&&value.fraction!==1)value.fraction=real(.05,.95);
    return value;
  }

  if(id==='curve-plane-search'){
    value.scale_exponent=integer(-30,30);value.normal_exponent=integer(-30,30);
    value.plane_height_ratio=value.family==='tangent'?0:real(-.4,.3);value.tolerance_ratio=10**integer(-8,-5);return value;
  }
  if(id==='native-domain-mapping'){
    value.start_exponent=value.start_exponent>4?integer(value.precision==='f32'?7:15,value.precision==='f32'?10:20):integer(2,4);
    if(value.native_parameter!==5)value.native_parameter=real(.2,4.8);value.last_x_m=real(4,8);return value;
  }
  return null;
}
