// 正式WASM对偶/裁剪与独立面积、计费、身份和生命周期校验。
import assert from 'node:assert/strict';
export function checkVoronoi(rcmg,run){
 const make=(xy,ids)=>{const o=new rcmg.DelaunayOptions();try{return new rcmg.DelaunayGraph(new Float64Array(xy),new BigUint64Array(ids??Array.from({length:xy.length/2},(_,i)=>BigInt(i))),o);}finally{o.free();}};
 run('同源对偶保共圆零长、原图单次转移和所有getter字节',()=>{
  const g=make([-1,-1,1,-1,1,1,-1,1]);const v=g.voronoi(1048576);const s=v.takePrimal();
  try{
   assert.equal(v.revision,s.revision);assert.equal(v.vertices.length/2,s.triangles.length/3);
   assert.equal(v.edgeKinds.length,s.edges.length/2);assert.equal([...v.zeroLengths].filter(Boolean).length,1);
   assert.equal([...v.edgeKinds].filter(k=>k===1).length,4);
   const fields=['vertices','vertexBounds','exactPaths','edgeKinds','edgeVertices','edgeDirections','lineOrigins','zeroLengths','cellEnds','cellKinds','incidences'];
   assert.equal(fields.reduce((n,k)=>n+v[k].byteLength,s.outputBytes),v.outputBytes);
   assert.throws(()=>v.takePrimal(),/already taken/);
   const copied=v.vertices;g.movePoint(0n,-2,-1).free();assert.deepEqual(v.vertices,copied);
   v.free();assert.equal(copied.length,4);assert.throws(()=>v.vertices);
  }finally{s.free();g.free();}
 });
 run('空/点/线维无界几何不虚构有限顶点',()=>{
  for(const [xy,expected] of [[[],[]],[[0,0],[0]],[[0,0,2,0,4,0],[1,1,1]]]){
   const g=make(xy),v=g.voronoi(1048576),s=v.takePrimal();
   try{assert.equal(v.vertices.length,0);assert.deepEqual([...v.cellKinds],expected);if(xy.length>2)assert.ok([...v.edgeKinds].every(k=>k===2));}finally{v.free();s.free();g.free();}
  }
 });
 run('真实孔域材料保留孔与64位cohort、单次转移及总字节',()=>{
  const big=18446744073709551615n,g=make([0,0,0,0],[big,big-1n]);const options=new rcmg.VoronoiClipOptions();
  const result=g.clipVoronoiCell(big,new Float64Array([-5,-5,5,-5,5,5,-5,5,-1,-1,1,-1,1,1,-1,1]),new Uint32Array([4,8]),options);
  const m=result.takeMaterial();
  try{
   assert.equal(result.sourceId,big-1n);assert.equal(m.regionEnds.length,1);assert.equal(m.ringEnds.length,2);assert.ok(Math.abs(m.estimatedAreaM2-96)<1e-9);
   assert.equal(result.outputBytes,m.outputBytes+result.neighborSources.byteLength+result.enclosureCoordinates.byteLength+result.enclosureBounds.byteLength+result.incomingConstraints.byteLength);
   assert.throws(()=>result.takeMaterial(),/already taken/);
   assert.ok(result.constructionError<=options.tolerance_m);
  }finally{m.free();result.free();options.free();g.free();}
 });
 run('凹U域单元必须输出两片而不是填充缺口',()=>{
  const g=make([0,4,0,-2]),o=new rcmg.VoronoiClipOptions();
  const v=g.clipVoronoiCell(0n,new Float64Array([-4,-4,4,-4,4,4,2,4,2,-2,-2,-2,-2,4,-4,4]),new Uint32Array([8]),o),m=v.takeMaterial();
  try{assert.equal(m.regionEnds.length,2);assert.ok(Math.abs(m.estimatedAreaM2-12)<1e-9);assert.deepEqual([...v.neighborSources],[1n]);}finally{m.free();v.free();o.free();g.free();}
 });
 run('预算/非法BigInt/域布局拒绝，原图不变',()=>{
  const g=make([0,0,1,0,0,1]),o=new rcmg.VoronoiClipOptions(),xy=new Float64Array([-5,-5,5,-5,5,5,-5,5]),ends=new Uint32Array([4]);
  try{
   for(const bytes of [-1,.5,4294967296])assert.throws(()=>g.voronoi(bytes));
   assert.throws(()=>g.voronoi(16),/Capacity/);
   for(const id of [-1n,18446744073709551616n,0,'0'])assert.throws(()=>g.clipVoronoiCell(id,xy,ends,o),/bigint/);
   for(const key of ['max_input_vertices','max_intermediate_records','max_work','max_output_bytes']){
    const before=o[key];o[key]=-1;assert.throws(()=>g.clipVoronoiCell(0n,xy,ends,o));o[key]=before;
   }
   o.max_output_bytes=1;assert.throws(()=>g.clipVoronoiCell(0n,xy,ends,o),/Capacity/);o.max_output_bytes=1048576;
   assert.throws(()=>g.clipVoronoiCell(0n,xy,new Uint32Array([3]),o),/layout/);
   assert.equal(g.revision,0n);assert.equal(g.siteCount,3);
  }finally{o.free();g.free();}
 });
}
