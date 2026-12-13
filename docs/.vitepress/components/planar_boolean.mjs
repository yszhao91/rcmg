// 输入构造/结果呈现；全部布尔与显示三角化调用正式WASM Owner，不实现JS几何核。
import catalog from '../../examples/catalog.json' with {type:'json'};
const presets=catalog.examples.find(e=>e.id==='web_planar_boolean').runtime.presets;
const rectangle=(x,y,w,h)=>[[x,y],[x+w,y],[x+w,y+h],[x,y+h]];
const flatten=rings=>{let end=0;return {xy:rings.flat(2),ends:rings.map(r=>end+=r.length)};};
export function planarBooleanInput(input){
  for(const [name,min,max] of [['operation',0,3],['columns',1,6],['rows',1,4]]){
    if(!Number.isInteger(input[name])||input[name]<min||input[name]>max)throw new Error(`Invalid ${name}`);
  }
  if(!Number.isFinite(input.hole_width_m)||input.hole_width_m<=0||input.hole_width_m>2.8
    ||!Number.isFinite(input.cutter_width_m)||input.cutter_width_m<=0||input.cutter_width_m>4
    ||!Number.isFinite(input.cutter_shift_m)||Math.abs(input.cutter_shift_m)>10)throw new Error('Demo dimensions out of range');
  const a=[rectangle(0,0,40,20)],b=[];
  for(let y=0;y<input.rows;y++)for(let x=0;x<input.columns;x++)a.push(rectangle(2+x*5,2+y*4,input.hole_width_m,input.hole_width_m));
  for(let i=0;i<4;i++)b.push(rectangle(7+8*i+input.cutter_shift_m,-2,input.cutter_width_m,24));
  return {a:flatten(a),b:flatten(b),aRings:a,bRings:b};
}
function snapshot(packed){
  return {coordinates:[...packed.coordinates],ringEnds:[...packed.ringEnds],regionEnds:[...packed.regionEnds],
    edgeSourceEnds:[...packed.edgeSourceEnds],sourceEdges:[...packed.sourceEdges],sourceParameters:[...packed.sourceParameters],
    estimatedAreaM2:packed.estimatedAreaM2,workUnits:packed.workUnits,outputBytes:packed.outputBytes};
}
function run(api,input){
  const p=planarBooleanInput(input),options=new api.PlanarBooleanOptions(input.tolerance_m);
  options.operation=input.operation;options.max_work=input.max_work;options.max_output_bytes=input.max_output_bytes;
  try{
    const packed=api.polygonBoolean(new Float64Array(p.a.xy),new Uint32Array(p.a.ends),new Float64Array(p.b.xy),new Uint32Array(p.b.ends),options);
    try{return snapshot(packed);}finally{packed.free();}
  }finally{options.free();}
}
function scene(rings,color,triangles=[]){
  return {dimension:2,lines:rings.map(r=>({points:[...r,r[0]].map(([x,y])=>[x,y,0]),color})),triangles,labels:[]};
}
function present(api,input,result){
  const p=planarBooleanInput(input),rings=[];
  let start=0;
  for(const end of result.ringEnds){const ring=[];for(let i=start;i<end;i++)ring.push(result.coordinates.slice(2*i,2*i+2));rings.push(ring);start=end;}
  const triangles=[];let firstRing=0;
  for(const endRing of result.regionEnds){
    const local=flatten(rings.slice(firstRing,endRing));
    const indices=api.triangulatePolygon(new Float64Array(local.xy),new Uint32Array(local.ends),input.tolerance_m,2000000);
    for(let i=0;i<indices.length;i+=3)triangles.push([indices[i],indices[i+1],indices[i+2]].map(id=>[local.xy[2*id],local.xy[2*id+1],0]));
    firstRing=endRing;
  }
  const initial=scene(p.aRings,'#366bb2');initial.lines.push(...scene(p.bRings,'#c57927').lines);
  const final=scene(rings,'#148563',triangles);
  return {...result,scene:final,frames:[{title:'输入：蓝色多孔板、橙色刀具',scene:initial},{title:'正式WASM布尔结果',scene:final}],
    summary:{demo:'planar-boolean-api',operation:['Union','Intersection','Difference','Xor'][input.operation],
      input_vertices:p.a.xy.length/2+p.b.xy.length/2,regions:result.regionEnds.length,holes:result.ringEnds.length-result.regionEnds.length,
      area_m2:result.estimatedAreaM2,work_units:result.workUnits,output_bytes:result.outputBytes,
      precision:'f64；米制绝对容差；面积为估计。来源索引只属于本次输入。',
      display:'显示三角化另调用原Mesh，每区域200万工作项上限；不计入布尔workUnits。'}};
}
function code(input){
  const p=planarBooleanInput(input);
  return [
    '// 0.2 development API: use the matching generated pkg, not npm0.1.0.',
    'import init, * as rcmg from "./pkg/rcmg_ffi.js";', 'await init();',
    'const result = (() => {',`  const options = new rcmg.PlanarBooleanOptions(${input.tolerance_m});`,
    `  options.operation = ${input.operation};`,`  options.max_work = ${input.max_work};`,`  options.max_output_bytes = ${input.max_output_bytes};`,
    '  try {',`    const packed = rcmg.polygonBoolean(new Float64Array(${JSON.stringify(p.a.xy)}), new Uint32Array(${JSON.stringify(p.a.ends)}), new Float64Array(${JSON.stringify(p.b.xy)}), new Uint32Array(${JSON.stringify(p.b.ends)}), options);`,
    '    try { return {',...['coordinates','ringEnds','regionEnds','edgeSourceEnds','sourceEdges','sourceParameters'].map(k=>`      ${k}: [...packed.${k}],`),
    '      estimatedAreaM2: packed.estimatedAreaM2, workUnits: packed.workUnits, outputBytes: packed.outputBytes,',
    '    }; } finally { packed.free(); }','  } finally { options.free(); }','})();','console.log(result);',''].join('\n');
}
export const planarBooleanExperiment={id:'planar-boolean-api',api:'polygonBoolean',renderer:'three',upAxis:'z',
  title:'多孔板布尔：正式f64接口',description:'蓝色板含24孔，橙色刀具跨越多个孔与外边界；分别切换四操作。可改孔数、孔宽、刀具宽/位移，看孔开口和区域分裂。正式TypedArray接口保留逐边所有来源。',
  presets,
  run,present,code};
