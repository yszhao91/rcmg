// 独立前后图、闭环、邻接、映射和显示面积检查；不在JS实现任何编辑算法。
import assert from 'node:assert/strict';
function graph(m){
 const [v,e,f]=m.counts;assert.equal(m.vertices_m.length,v);assert.equal(m.edges.length,e);assert.equal(m.faces.length,f);
 const adjacent=Array.from({length:v},()=>[]),faces=Array.from({length:e},()=>[]);
 m.edges.forEach((edge,id)=>{assert.ok(edge.start>=0&&edge.start<v&&edge.end>=0&&edge.end<v&&edge.start!==edge.end);adjacent[edge.start].push(id);adjacent[edge.end].push(id);});
 assert.deepEqual(m.vertex_edges,adjacent);
 let holes=0;
 m.faces.forEach((face,id)=>{
  holes+=face.holes.length;
  for(const ring of [face.outer,...face.holes]){
   assert.ok(ring.length>=3);assert.equal(new Set(ring).size,ring.length);const vertices=new Set();
   ring.forEach((edge,i)=>{assert.ok(edge>=0&&edge<e);const a=m.edges[edge],b=m.edges[ring[(i+1)%ring.length]];
    assert.equal([a.start,a.end].filter(v=>v===b.start||v===b.end).length,1);vertices.add(a.start).add(a.end);faces[edge].push(id);
   });assert.equal(vertices.size,ring.length);
  }
 });
 faces.forEach((ids,i)=>{assert.ok(ids.length<=2);assert.deepEqual(m.edges[i].faces,[ids[0]??null,ids[1]??null]);});
 assert.equal(m.euler,v-e+f-holes);
}
export function assertEuler(output,input,id){
 const s=output.summary;assert.equal(s.operation,id);graph(s.before);graph(s.after);
 assert.equal(output.frames.length,2);assert.deepEqual(output.frames[0].summary.topology,s.before);assert.deepEqual(output.frames[1].summary.topology,s.after);
 const beforeRecords=s.before.counts.reduce((a,b)=>a+b,0)+s.before.faces.reduce((a,f)=>a+1+f.holes.length+f.outer.length+f.holes.flat().length,0);
 const needed=beforeRecords+(id==='topo-split-edge'?4:0);
 if(input.max_entries<needed||(id==='topo-join-edges'&&input.branch)){
  assert.equal(s.status,'rejected');assert.equal(s.value,null);assert.equal(s.source_unchanged,true);assert.deepEqual(s.after,s.before);
  assert.match(s.error,input.max_entries<needed?/Budget/:/InvalidDegree/);
 }else{
  assert.equal(s.status,'committed');assert.equal(s.error,null);assert.equal(s.before.euler,s.after.euler);
  const delta=id==='topo-split-edge'?[1,1,0]:id==='topo-join-faces'?[0,-1,-1]:[-1,-1,0];
  assert.deepEqual(s.after.counts,s.before.counts.map((x,i)=>x+delta[i]));
  for(const [i,key] of ['vertices','edges','faces'].entries()){
   assert.equal(s.map[key].length,s.before.counts[i]);assert.ok(s.map[key].every(n=>n===null||Number.isInteger(n)&&n>=0&&n<s.after.counts[i]));
  }
  s.map.vertices.forEach((next,old)=>{if(next!==null)assert.deepEqual(s.after.vertices_m[next],s.before.vertices_m[old]);});
  if(id==='topo-join-faces')assert.equal(s.after.faces[0].holes.length,input.with_hole?1:0);
 }
 for(const frame of output.frames){
  const model=frame.summary.topology;assert.equal(frame.scene.lines.length,model.counts[0]+model.counts[1]);
  frame.scene.lines.slice(0,model.counts[1]).forEach((line,i)=>assert.deepEqual(line.points,[model.vertices_m[model.edges[i].start],model.vertices_m[model.edges[i].end]]));
  if(['topo-join-faces','topo-split-edge'].includes(id)){
   const area=frame.scene.triangles.reduce((sum,[a,b,c])=>sum+Math.abs((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]))/2,0);
   const expected=input.width_m*input.height_m*(input.with_hole?1.86:2);
   assert.ok(Math.abs(area-expected)<1e-5*Math.max(1,expected));
  }
 }
}
