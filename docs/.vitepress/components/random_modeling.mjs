// 输入轮廓由参数化作者数据组成，不在JS判定闭环、求交或修改几何。
export function modelingInput(id,value,real) {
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
