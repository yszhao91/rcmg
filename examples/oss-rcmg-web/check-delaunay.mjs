// 正式WASM对象消费者；只做输入与结果oracle，三角网不由JS重算。
import assert from 'node:assert/strict';
import test from 'node:test';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
const api=createRequire(import.meta.url)(process.env.RCMG_NODE_PACKAGE?resolve(process.env.RCMG_NODE_PACKAGE,'rcmg_ffi.js'):'./pkg-node/rcmg_ffi.js');
const xy=()=>new Float64Array([0,0,2,0,2,2,0,2,1,1]);
const ids=()=>new BigUint64Array([0n,1n,2n,3n,18446744073709551615n]);
const pack=r=>({xy:[...r.coordinates],ids:[...r.sourceIds],ends:[...r.sourceEnds],edges:[...r.edges],triangles:[...r.triangles],opposite:[...r.oppositeHalfedges],hull:[...r.hull],revision:r.revision,dimension:r.dimension,bytes:r.outputBytes});
const snapshot=g=>{const r=g.snapshot(1000000);try{return pack(r);}finally{r.free();}};
function graph(options=new api.DelaunayOptions()){try{return new api.DelaunayGraph(xy(),ids(),options);}finally{options.free();}}

test('正式DT对象、BigUint64来源、邻接和真实字节计费',()=>{
 const g=graph(),r=g.snapshot(1000000);
 try{
  assert.ok(r.coordinates instanceof Float64Array);assert.ok(r.sourceIds instanceof BigUint64Array);assert.ok(r.oppositeHalfedges instanceof Uint32Array);
  assert.equal(g.revision,0n);assert.equal(r.dimension,3);assert.equal(r.triangles.length/3,4);
  assert.ok([...r.sourceIds].includes(18446744073709551615n));
  assert.equal(r.outputBytes,[r.coordinates,r.sourceIds,r.sourceEnds,r.edges,r.triangles,r.oppositeHalfedges,r.hull].reduce((sum,a)=>sum+a.byteLength,0));
  const before=pack(r);assert.deepEqual([...g.nearestSources(1,1,1)],[18446744073709551615n]);
  const u=g.movePoint(18446744073709551615n,1.25,1);assert.equal(u.before,0n);assert.equal(u.after,1n);assert.equal(u.mode,2);u.free();
  assert.deepEqual(pack(r),before);assert.equal(g.revision,1n);
  for(let i=0;i<before.opposite.length;i++){const j=before.opposite[i];if(j!==4294967295)assert.equal(before.opposite[j],i);}
 }finally{r.free();g.free();}
});
test('重复位置来源、删除和±0均由同一Owner正确维护',()=>{
 const g=graph();try{
  let u=g.insert(100n,1,1);assert.equal(u.mode,1);u.free();assert.equal(g.siteCount,5);assert.equal(g.sourceCount,6);
  assert.deepEqual([...g.nearestSources(1,1,2)],[100n,18446744073709551615n]);assert.throws(()=>g.nearestSources(1,1,1),/Capacity/);
  u=g.remove(100n);assert.equal(u.mode,1);u.free();
  u=g.movePoint(0n,-0,0);assert.equal(u.mode,1);u.free();const before=snapshot(g);
  u=g.movePoint(0n,-0,0);assert.equal(u.mode,0);u.free();assert.deepEqual(snapshot(g),before);
 }finally{g.free();}
});
test('负数/超长BigInt、Number与字符串ID不能静默回绕或强转',()=>{
 const g=graph();try{const before=snapshot(g);
  for(const id of [-1n,18446744073709551616n,1,1.5,'1',null,undefined]){
   for(const call of [()=>g.insert(id,5,5),()=>g.movePoint(id,5,5),()=>g.remove(id)])assert.throws(call,/expected bigint/);
   assert.deepEqual(snapshot(g),before);
  }
 }finally{g.free();}
});
test('选项原始JS计数拒绝负数/小数/越域/非有限，输入布局明确拒绝',()=>{
 for(const name of ['max_sources','max_sites','max_work','max_local_star_degree'])for(const bad of [-1,.5,4294967296,Infinity,NaN]){
  const options=new api.DelaunayOptions();try{options[name]=bad;assert.throws(()=>new api.DelaunayGraph(xy(),ids(),options),/counts must be finite integers/);}finally{options.free();}
 }
 const o=new api.DelaunayOptions();try{
  assert.throws(()=>new api.DelaunayGraph(new Float64Array([0,1,2]),new BigUint64Array([0n]),o),/XY pairs/);
  assert.throws(()=>new api.DelaunayGraph(xy(),new BigUint64Array([0n,0n,2n,3n,4n]),o),/DuplicateSource/);
 }finally{o.free();}
});
test('正常数值、容量拒绝及输出预算不得破坏原图',()=>{
 const g=graph();try{const before=snapshot(g);
  for(const p of [NaN,Infinity,1e100,1e-100])assert.throws(()=>g.movePoint(0n,p,0),/NonFinite|NumericRange/);
  assert.throws(()=>g.remove(500n),/MissingSource/);assert.throws(()=>g.insert(0n,1,1),/DuplicateSource/);
  for(const limit of [0,1,15,before.bytes-1])assert.throws(()=>g.snapshot(limit),/Capacity/);
  const exact=g.snapshot(before.bytes);assert.equal(exact.outputBytes,before.bytes);exact.free();
  for(const limit of [-1,.5,NaN,Infinity,4294967296])assert.throws(()=>g.snapshot(limit),/counts must be finite integers/);
  assert.deepEqual(snapshot(g),before);
 }finally{g.free();}
});
test('高星形重建回执与free后副本生命周期',()=>{
 const o=new api.DelaunayOptions();o.max_local_star_degree=0;const g=graph(o),r=g.snapshot(1000000);
 const bytes=r.coordinates,source=r.sourceIds,before=[...bytes];r.free();
 const u=g.movePoint(18446744073709551615n,1.4,1.2);assert.equal(u.mode,3);assert.ok(u.old_degree>0);u.free();g.free();
 assert.deepEqual([...bytes],before);assert.ok([...source].includes(18446744073709551615n));assert.throws(()=>g.snapshot(1000),/null pointer|moved value|borrow/);
});
test('空/单点/共线WASM结果保真实维数和线链',()=>{
 const o=new api.DelaunayOptions();try{const g=new api.DelaunayGraph(new Float64Array(),new BigUint64Array(),o);
  try{assert.equal(snapshot(g).dimension,0);assert.equal(snapshot(g).bytes,0);assert.deepEqual([...g.nearestSources(1,1,0)],[]);
   g.insert(0n,0,0).free();assert.equal(snapshot(g).dimension,1);
   g.insert(1n,1,0).free();g.insert(2n,2,0).free();const r=snapshot(g);assert.equal(r.dimension,2);assert.equal(r.edges.length,4);assert.equal(r.triangles.length,0);assert.equal(r.hull.length,2);
  }finally{g.free();}
 }finally{o.free();}
});
