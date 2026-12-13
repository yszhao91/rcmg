// 正式偏移/笔划WASM，解析面积、来源/字节与生命周期独立核对。
import assert from 'node:assert/strict';
export function checkOffset(api,run){
 const rect=new Float64Array([0,0,10,0,10,6,0,6]),ends=new Uint32Array([4]);
 const close=(a,b,e=1e-8)=>assert.ok(Math.abs(a-b)<e,`${a} != ${b} ±${e}`);
 const bytes=(r,m,n)=>m.outputBytes+n.outputBytes+r.generatedCoordinates.byteLength+r.generatedEnds.byteLength+r.generatedPaths.byteLength+r.generatedSourceKinds.byteLength+r.generatedSourceIndices.byteLength;
 run('正式材料正负/零偏移及内缩消失，全部材料与来源字节计费',()=>{
  const o=new api.PlanarOffsetOptions(1e-9);
  try{for(const [distance,area] of [[1,96],[-1,32],[0,60],[-4,0]]){
   const r=api.polygonOffset(rect,ends,distance,o),m=r.takeMaterial(),n=r.takeNormalizedInput();
   try{close(m.estimatedAreaM2,area);close(n.estimatedAreaM2,60);assert.equal(r.outputBytes,bytes(r,m,n));assert.equal(r.generatedSourceKinds.length,r.generatedCoordinates.length/2);assert.equal(r.generatedSourceIndices.length,r.generatedSourceKinds.length);}
   finally{m.free();n.free();r.free();}
  }}finally{o.free();}
 });
 run('孔消失和窄颈分片保逐级真实来源，不用固定绘图伪造',()=>{
  const o=new api.PlanarOffsetOptions(1e-9);
  const neck=[0,0,4,0,4,1.5,6,1.5,6,0,10,0,10,4,6,4,6,2.5,4,2.5,4,4,0,4];
  try{for(const [xy,e,d,regions,holes,area] of [[[0,0,10,0,10,10,0,10,3,3,7,3,7,7,3,7],[4,8],2,1,0,196],[neck,[12],-.6,2,0,15.68]]){
   const r=api.polygonOffset(new Float64Array(xy),new Uint32Array(e),d,o),m=r.takeMaterial(),n=r.takeNormalizedInput();
   try{assert.equal(m.regionEnds.length,regions);assert.equal(m.ringEnds.length-m.regionEnds.length,holes);close(m.estimatedAreaM2,area);assert.ok([...r.generatedPaths].every(p=>p<n.ringEnds.length));assert.ok([...r.generatedSourceKinds].every(k=>k<=2));}
   finally{m.free();n.free();r.free();}
  }}finally{o.free();}
 });
 run('端帽与连接改变真实面积，闭线为有孔环带',()=>{
  const o=new api.PlanarOffsetOptions(1e-9),line=new Float64Array([0,0,10,0]);
  try{for(const [cap,area] of [[0,20],[1,24],[2,20+Math.PI]]){
   o.cap=cap;const r=api.polylineStroke(line,new Uint32Array([2]),false,1,o),m=r.takeMaterial(),n=r.takeNormalizedInput();
   try{close(m.estimatedAreaM2,area,cap===2?2*Math.PI*o.arc_tolerance_m:1e-8);assert.equal(n.coordinates.length,0);assert.equal(r.outputBytes,bytes(r,m,n));}
   finally{m.free();n.free();r.free();}
  }
  const r=api.polylineStroke(rect,ends,true,1,o),m=r.takeMaterial(),n=r.takeNormalizedInput();
  try{close(m.estimatedAreaM2,64);assert.equal(m.ringEnds.length,2);}finally{m.free();n.free();r.free();}
  }finally{o.free();}
 });
 run('空/单点/重复路径保持原路径来源，下层中性输入不是错误',()=>{
  const o=new api.PlanarOffsetOptions(1e-9),r=api.polylineStroke(new Float64Array([0,0,1,1,1,1,3,1]),new Uint32Array([0,1,4]),false,.5,o),m=r.takeMaterial(),n=r.takeNormalizedInput();
  try{close(m.estimatedAreaM2,2);assert.ok([...r.generatedPaths].every(i=>i===2));}
  finally{m.free();n.free();r.free();o.free();}
 });
 run('拒绝回绕/截断数量、非法原输入、全部输出预算，拒绝后正常重用',()=>{
  const o=new api.PlanarOffsetOptions(1e-9),call=()=>api.polygonOffset(rect,ends,1,o);
  try{
   for(const key of ['max_input_vertices','max_generated_vertices','max_intermediate_records','max_work','max_output_bytes'])for(const value of [-1,.5,NaN,4294967296]){const old=o[key];o[key]=value;assert.throws(call);o[key]=old;}
   assert.throws(()=>api.polygonOffset(rect,new Uint32Array([3]),1,o));assert.throws(()=>api.polygonOffset(rect,ends,Infinity,o));
   assert.throws(()=>api.polylineStroke(rect,ends,false,0,o));
   const first=call(),limit=first.outputBytes;first.free();o.max_output_bytes=limit-1;assert.throws(call);o.max_output_bytes=limit;call().free();
  }finally{o.free();}
 });
 run('两种材料一次转移、所有getter复制及free后副本仍有效',()=>{
  const o=new api.PlanarOffsetOptions(1e-9),r=api.polygonOffset(rect,ends,1,o),m=r.takeMaterial(),n=r.takeNormalizedInput(),copy=r.generatedCoordinates;
  try{assert.throws(()=>r.takeMaterial(),/already taken/);assert.throws(()=>r.takeNormalizedInput(),/already taken/);const saved=r.generatedCoordinates;copy.fill(999);assert.notDeepEqual(r.generatedCoordinates,copy);assert.deepEqual(r.generatedCoordinates,saved);}
  finally{m.free();n.free();r.free();o.free();}
  assert.ok(copy.length>0);assert.throws(()=>r.generatedCoordinates);
 });
}
