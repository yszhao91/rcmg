// 有界示例oracle的点对应；网格桶仅索引候选，不能以桶相同替代距离认证。
import assert from 'node:assert/strict';
export function pointIdentity(tolerance,path){
 const clusters=[],buckets=new Map(),key=q=>q.join(':');
 return p=>{
  const q=p.map(x=>Math.floor(x/tolerance));
  assert.ok(q.every(x=>Number.isSafeInteger(x)&&Math.abs(x)<Number.MAX_SAFE_INTEGER-1),`${path}: oracle index range`);
  const candidates=[];
  for(let x=-1;x<=1;x++)for(let y=-1;y<=1;y++)for(let z=-1;z<=1;z++){
   for(const id of buckets.get(key([q[0]+x,q[1]+y,q[2]+z]))||[]){
    const c=clusters[id];
    if(Math.hypot(...p.map((v,i)=>Math.max(c.hi[i],v)-Math.min(c.lo[i],v)))<=tolerance)candidates.push(id);
   }
  }
  assert.ok(candidates.length<=1,`${path}: ambiguous vertex identity`);
  if(!candidates.length){
   const id=clusters.length;clusters.push({lo:[...p],hi:[...p]});
   const k=key(q);if(!buckets.has(k))buckets.set(k,[]);buckets.get(k).push(id);return id;
  }
  const id=candidates[0],c=clusters[id];c.lo=c.lo.map((x,i)=>Math.min(x,p[i]));c.hi=c.hi.map((x,i)=>Math.max(x,p[i]));return id;
 };
}

export function compareOrientedTriangles(actual,expected,tolerance,path){
 const vertex=pointIdentity(tolerance,path);
 function signatures(triangles){
  const counts=new Map();
  for(const t of triangles){
   const ids=t.map(vertex);assert.equal(new Set(ids).size,3,`${path}: collapsed triangle at requested tolerance`);
   const start=ids.indexOf(Math.min(...ids)),key=[ids[start],ids[(start+1)%3],ids[(start+2)%3]].join(':');
   counts.set(key,(counts.get(key)||0)+1);
  }
  return [...counts].sort(([a],[b])=>a.localeCompare(b));
 }
 const reference=signatures(expected),observed=signatures(actual);
 assert.deepEqual(observed,reference,`${path}: oriented triangle multiset differs`);
}
