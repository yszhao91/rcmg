// 仅用于有界壳体跨目标测试：水平材料面允许不同对角线，曲面/侧面仍逐项比较。
// 验证同向三角2-chain的有向边界与原面积；不生成或修复任何几何，不进入网页运行时。
import assert from 'node:assert/strict';
import {compareResults} from './compare-results.mjs';
const distance=(a,b)=>Math.hypot(...a.map((x,i)=>x-b[i]));
const cross=t=>(t[1][0]-t[0][0])*(t[2][1]-t[0][1])-(t[1][1]-t[0][1])*(t[2][0]-t[0][0]);

export function compareHousingMesh(actual,expected,tolerance,path='housing mesh'){
 assert.ok(Number.isFinite(tolerance)&&tolerance>0);assert.equal(actual.length,expected.length,path);
 const groups=[],other=[[],[]];
 for(const [side,triangles] of [expected,actual].entries())for(const t of triangles){
  assert.equal(t.length,3);assert.ok(t.every(p=>p.length===3&&p.every(Number.isFinite)),path);
  const z=t.map(p=>p[2]),lo=Math.min(...z),hi=Math.max(...z);
  if(hi-lo>tolerance){other[side].push(t);continue;}
  const area=cross(t);assert.ok(Number.isFinite(area)&&area!==0,`${path}: degenerate horizontal triangle`);
  const sign=Math.sign(area);
  const candidates=groups.filter(g=>g.sign===sign&&Math.max(g.hi,hi)-Math.min(g.lo,lo)<=tolerance);
  assert.ok(candidates.length<=1,`${path}: ambiguous horizontal plane; no epsilon fallback`);
  const group=candidates[0]||{lo,hi,sign,rows:[[],[]]};
  if(!candidates.length)groups.push(group);
  group.lo=Math.min(group.lo,lo);group.hi=Math.max(group.hi,hi);group.rows[side].push(t);
 }
 // 不把非水平/曲面三角排除；保留原坐标/顺序检查。这里只认证本例出现的平面剖分变体。
 compareResults(other[1],other[0],path+'/nonhorizontal');
 const receipts=[];
 for(const group of groups){
  const [native,wasm]=group.rows;assert.ok(native.length&&wasm.length,`${path}: missing plane or winding`);
  assert.equal(native.length,wasm.length,`${path}: changed triangle count`);
  const clusters=[];
  function vertex(p){
   const candidates=clusters.filter(c=>Math.hypot(...p.map((x,i)=>Math.max(c.hi[i],x)-Math.min(c.lo[i],x)))<=tolerance);
   assert.ok(candidates.length<=1,`${path}: ambiguous vertex identity`);
   if(!candidates.length){clusters.push({lo:[...p],hi:[...p]});return clusters.length-1;}
   const c=candidates[0];c.lo=c.lo.map((x,i)=>Math.min(x,p[i]));c.hi=c.hi.map((x,i)=>Math.max(x,p[i]));
   return clusters.indexOf(c);
  }
  function boundary(triangles){
   const edges=new Map();let area=0,perimeter=0;
   for(const t of triangles){
    const ids=t.map(vertex);assert.equal(new Set(ids).size,3,`${path}: collapsed triangle at requested tolerance`);
    area+=Math.abs(cross(t))/2;
    for(let i=0;i<3;i++){
     const a=ids[i],b=ids[(i+1)%3],key=a<b?`${a}:${b}`:`${b}:${a}`;
     edges.set(key,(edges.get(key)||0)+(a<b?1:-1));perimeter+=distance(t[i],t[(i+1)%3]);
    }
   }
   return {edges:[...edges].filter(([,n])=>n!==0).sort(([a],[b])=>a.localeCompare(b)),area,perimeter};
  }
  const a=boundary(native),b=boundary(wasm);
  // 所有同向水平三角的边界链相同，才允许内对角线不同；绝不只比体积或三角数量。
  assert.deepEqual(b.edges,a.edges,`${path}: material boundary chain differs`);
  // 映射点簇的三维直径不超过原请求容差，禁止链式放大。面积界来自顶点位移/边长。
  const budget=tolerance*(a.perimeter+b.perimeter)+2*tolerance*tolerance*(native.length+wasm.length);
  assert.ok(Math.abs(a.area-b.area)<=budget,`${path}: planar area differs`);
  receipts.push({triangles:native.length,winding:group.sign,z_interval_m:[group.lo,group.hi],boundary_edges:a.edges.length,area_native_m2:a.area,area_wasm_m2:b.area,area_budget_m2:budget});
 }
 return {horizontal_patches:receipts,nonhorizontal_triangles:other[0].length,tolerance_m:tolerance};
}

export function compareHousingOutputs(actual,expected,input,path='boolean-housing'){
 const exactKeys=new Set(['floor_holes','faces','edges','solids','shells','faces_with_holes','inner_loops','cylindrical_faces','mass_boundary_triangles','periodic_parameter_seams','face']);
 function identities(a,b){
  if(!b||typeof b!=='object')return;
  for(const [key,value] of Object.entries(b)){
   if(exactKeys.has(key)&&Number.isInteger(value))assert.equal(a[key],value,`${path}: exact ${key}`);
   identities(a[key],value);
  }
 }
 identities(actual.summary,expected.summary);
 for(let i=0;i<expected.frames.length;i++)identities(actual.frames[i]?.summary,expected.frames[i].summary);
 const withoutTriangles=output=>({...output,scene:{...output.scene,triangles:[]},frames:output.frames.map(f=>({...f,scene:{...f.scene,triangles:[]}}))});
 // 原拓扑/来源/整数、全部线与标记、所有快照数值继续核对；整数不按浮点相对误差签收。
 compareResults(withoutTriangles(actual),withoutTriangles(expected),path);
 const tolerance=Math.fround(input.geometric_tolerance_m??1e-6);
 const receipts=actual.frames.map((frame,i)=>compareHousingMesh(frame.scene.triangles,expected.frames[i].scene.triangles,tolerance,`${path}/frame/${i}`));
 compareHousingMesh(actual.scene.triangles,expected.scene.triangles,tolerance,path+'/final');
 return receipts;
}
