// 输入轮廓由参数化作者数据组成，不在JS判定闭环、求交或修改几何。
export function modelingInput(id,value,real) {
  if(id==='cad-space-sweep')return {...value,rise_m:real(3,8),wall_m:real(.2,.85),radius_m:real(4,6)};
  if(id==='cad-sweep')return {...value,turn_deg:real(-130,130),wall_m:real(.2,.85),arc_tolerance_m:real(.0005,.03)};
  value.scale=real(.5,2);value.distance=real(.15,1.2);
  const s=value.scale;
  if(id==='model-patch-pull'||id==='model-scene-scope') {
    if(real(0,1)<.5)value.distance=-real(.15,.65);
    value.patch_fraction=[real(.1,.3),real(.1,.3),real(.6,.9),real(.6,.9)];
    if(id.endsWith('scope'))value.neighbor_offset_m=[real(1.1,2)*s,real(-.4,.4)*s,real(0,.3)*s];
    return value;
  }
  const w=real(1.5,2.5)*s,h=real(1.2,2)*s;
  const ring=(x,y)=>[[-x,-y],[x,-y],[x,y],[-x,y]];
  const strokes=points=>points.map((p,i)=>[p,points[(i+1)%points.length]]);
  if(id==='model-line-loop') {
    const cut=real(.1,.4);
    value.strokes_m=strokes([[-w,-h],[w,-h],[w,-cut*h],[cut*w,-cut*h],[cut*w,h],[-w,h]]);
  }else if(id==='model-self-crossing')value.strokes_m=strokes([[-w,-h],[w,h],[-w,h],[w,-h]]);
  else {
    value.strokes_m=[...strokes(ring(w,h)),...strokes(ring(w*real(.45,.6),h*real(.45,.6)))];
    if(id==='model-nested-loops')value.strokes_m.push(...strokes(ring(w*real(.15,.25),h*real(.15,.25))));
    else value.strokes_m.push([[-3*s,0],[3*s,0]]);
  }
  return value;
}

// 仅生成有界建模输入。独立情形重放时保留其集合操作。
export function booleanInput(id,value,{real,integer,preserveScenario}){
    if(id==='boolean-copy-array'){value.pitch_m=real(.6,1.5);value.thickness_m=real(.1,.4);value.radius_fraction=real(.12,.28);return value;}
    if(id==='boolean-precision'){value.scale_m=real(.75,1.5);if(value.gap_m!==0)value.gap_m=Math.sign(value.gap_m)*real(.00005,.01);return value;}
  if(id==='boolean-flange'){
    if(Object.hasOwn(value,'slot_width_m')){value.slot_width_m=integer(12,38)/100;value.slot_pitch_m=integer(24,64)/100;}
    value.teeth=integer(8,24);value.holes=integer(3,10);
    value.bolt_radius_m=integer(4,13)/100;value.thickness_m=integer(15,50)/100;
    if(!preserveScenario)value.operation=['difference','intersection','union'][integer(0,2)];
    return value;
  }
  if(id==='boolean-housing') {
    value.scale=real(.6,1.6);value.wall_m=real(.18,.28);value.radius_m=real(.1,.18);
    if(!preserveScenario){value.rows=integer(1,3);value.columns=integer(1,3);value.side_ports=Boolean(integer(0,1));value.finish=['none','intersection','difference','union'][integer(0,3)];}
    return value;
  }
  if(id.startsWith('boolean-exact-')) {
    value.scale=real(.5,2);value.angle=real(.2,.8);value.radius=real(.2,.45);
    if(id.endsWith('-relations')) {value.relation=['overlap','disjoint','contained','equal','touching'][integer(0,4)];value.operation=['union','intersection','difference'][integer(0,2)];}
    if(id.endsWith('-cutters'))value.cutters=integer(1,3);
    return value;
  }
  switch (id) {
    case 'polygon-offset': {
      const w=real(3,8),h=real(3,8),x=real(-2,2),y=real(-2,2);
      const rect=(a,b,c,d)=>[[a,b],[a+c,b],[a+c,b+d],[a,b+d]];
      value.mode=['offset','open-stroke','closed-stroke'][integer(0,2)];
      value.paths_m=value.mode==='offset'?[rect(x,y,w,h),rect(x+w*.25,y+h*.25,w*.5,h*.5)]:[
        [[x,y],[x+w,y+h],[x,y+h],[x+w,y]]];
      value.distance_m=value.mode==='offset'?real(-1,1):real(.1,.9);
      value.join=['miter','bevel','square','round'][integer(0,3)];
      value.cap=['butt','square','round'][integer(0,2)];value.miter_limit=real(1.5,4);break;
    }
    case 'polygon-material': {
      const rect=(x,y,w,h)=>[[x,y],[x+w,y],[x+w,y+h],[x,y+h]];
      const w=real(2,8),h=real(2,8),x=real(-2,2),y=real(-2,2);
      value.subject=[rect(x,y,w,h)];
      if(integer(0,1))value.subject.push(rect(x+w*.25,y+h*.25,w*.5,h*.5));
      value.clip=[rect(real(x-w*.5,x+w*.8),real(y-h*.5,y+h*.8),real(w*.2,w*.9),real(h*.2,h*.9))];
      value.operation=['union','intersection','difference','xor'][integer(0,3)];
      value.fill_rule='evenodd';break;
    }
    case 'solid-boolean': {
      value.side = integer(2,8)/4;
      value.offset = Array.from({length:3}, () => integer(1,6)*value.side/8);
      value.operation = ['union','intersection','difference','xor'][integer(0,3)]; break;
    }
    default:return undefined;
  }
  return value;
}
