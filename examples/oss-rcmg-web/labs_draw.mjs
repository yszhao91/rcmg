// 显示投影、坐标轴和原核输出；这里没有几何求交、曲线求值或根求解。
function view(canvas, points) {
  resetCanvas(canvas);
  if (!points.length || points.flat().some(value => !Number.isFinite(value))) throw new Error('无法展示非有限输出');
  const ctx = canvas.getContext('2d');
  const magnitude = Math.max(...points.flat().map(Math.abs), 1e-100);
  const normalized = points.map(([x,y]) => [x/magnitude,y/magnitude]);
  const xs = normalized.map(p=>p[0]), ys = normalized.map(p=>p[1]);
  const minX = Math.min(...xs), maxX = Math.max(...xs), minY = Math.min(...ys), maxY = Math.max(...ys);
  const scale = Math.min(620/(maxX-minX || 1),300/(maxY-minY || 1));
  const project = ([x,y]) => [canvas.width/2+(x/magnitude-(minX+maxX)/2)*scale,
    canvas.height/2-(y/magnitude-(minY+maxY)/2)*scale];
  ctx.font='13px system-ui'; ctx.lineWidth=1;
  ctx.strokeStyle='#c8d5e7'; ctx.beginPath();
  const origin=project([0,0]);
  ctx.moveTo(0,origin[1]);ctx.lineTo(canvas.width,origin[1]);
  ctx.moveTo(origin[0],0);ctx.lineTo(origin[0],canvas.height);ctx.stroke();
  return {ctx,project};
}
export function resetCanvas(canvas) {
  const ctx=canvas.getContext('2d');
  if (!ctx) throw new Error('Canvas 2D不可用');
  ctx.clearRect(0,0,canvas.width,canvas.height);
  ctx.fillStyle='#f8faff';ctx.fillRect(0,0,canvas.width,canvas.height);
}
const triples = values => Array.from({length:values.length/3},(_,i)=>values.slice(i*3,i*3+3));
const flatten = ([x,y,z]) => [x-0.4*z,y+0.3*z];
function line(view_, points, color, close=false) {
  const {ctx,project}=view_;ctx.strokeStyle=color;ctx.lineWidth=2;ctx.beginPath();
  points.map(project).forEach(([x,y],i)=>i?ctx.lineTo(x,y):ctx.moveTo(x,y));
  if(close)ctx.closePath();ctx.stroke();
}
function dots(view_, points, color, prefix) {
  const {ctx,project}=view_;ctx.fillStyle=color;
  points.map(project).forEach(([x,y],i)=>{ctx.beginPath();ctx.arc(x,y,4,0,Math.PI*2);ctx.fill();
    if(prefix)ctx.fillText(prefix+i,x+7,y-8);});
}
function rectangle(view_, bounds, color, label, dashed=false) {
  const {ctx,project}=view_;const a=project(bounds.slice(0,2)),b=project(bounds.slice(3,5));
  ctx.strokeStyle=color;ctx.lineWidth=dashed?1:2;ctx.setLineDash(dashed?[4,4]:[]);
  ctx.strokeRect(a[0],b[1],b[0]-a[0],a[1]-b[1]);ctx.setLineDash([]);
  if(label){ctx.fillStyle=color;ctx.fillText(label,a[0]+5,b[1]+16);}
}
export function drawExperiment(canvas, id, input, output) {
  if(id==='transform') {
    const from=Array.from({length:input.points.length/4},(_,i)=>flatten(input.points.slice(i*4,i*4+3)));
    const to=Array.from({length:output.length/4},(_,i)=>flatten(output.slice(i*4,i*4+3)));
    const v=view(canvas,[...from,...to]);
    line(v,from,'#285ed0');line(v,to,'#148563');
    dots(v,from,'#285ed0','P');dots(v,to,'#148563','Q');
  } else if(id==='bezier') {
    const control=triples(input.controls).map(flatten),points=triples(output).map(flatten);
    const v=view(canvas,[...control,...points]);
    line(v,control,'#7995cf');line(v,points,'#148563');dots(v,control,'#285ed0','C');
  } else if(id==='bvh') {
    const count=output[0],hits=output.slice(4+count*9);
    if (!Number.isInteger(count)||output.length!==4+count*9+output[1]) throw new Error('BVH返回布局错误');
    const boxes=Array.from({length:input.bounds.length/6},(_,i)=>input.bounds.slice(i*6,i*6+6));
    const points=[...boxes,input.query].flatMap(b=>[b.slice(0,2),b.slice(3,5)]);
    const v=view(canvas,points);
    for(let i=0;i<count;i++){
      const node=output.slice(4+i*9,4+(i+1)*9);
      if(node[8]===-1)rectangle(v,node,'#9eacc3',null,true);
    }
    boxes.forEach((b,i)=>rectangle(v,b,hits.includes(i)?'#bd3657':'#285ed0','ID '+i));
    rectangle(v,input.query,'#148563','查询');
  } else if(id==='roots') {
    const points=output.parameters.map((x,i)=>[x,output.values[i]]);
    const v=view(canvas,[...points,...input.interval.map(x=>[x,0])]);
    line(v,points,'#285ed0');
    const roots=output.roots;
    if(roots.length!==4+5*roots[3])throw new Error('实根返回布局错误');
    for(let i=0;i<roots[3];i++){
      const [lo,hi,estimate]=roots.slice(4+5*i,9+5*i);
      const a=v.project([lo,0]),b=v.project([hi,0]);
      v.ctx.fillStyle='#d39e1c';v.ctx.fillRect(a[0]-2,a[1]-8,Math.max(4,b[0]-a[0]),16);
      dots(v,[[estimate,0]],'#148563','根');
    }
    v.ctx.fillStyle=roots[0]===0?'#176d4d':'#a0283b';
    v.ctx.fillText(roots[0]===0?'原核终止：收敛':'原核终止：深度限制；不能视为已收敛',20,28);
  } else throw new Error('未知实验类型');
}
