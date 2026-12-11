// 仅验收：有手算关联结构的固定作者族作为独立oracle；不作为页面或SDK内核。
import assert from 'node:assert/strict';
export const topologyValidationCases=['topo-manifold-check','topo-winding-check'];
export function assertTopologyValidation(output,input,id){
 const s=output.summary;assert.equal(s.operation,id);assert.equal(typeof s.accepted,'boolean');
 assert.equal(s.error===null,s.accepted);assert.ok(s.source.vertices_m.length<=128);
 if(Array.isArray(input.vertices_m))return; // 任意作者的真假由独立Rust合同/专门手算实例验证，不以此表冒充通用判定器。
 let expected;
 if(id==='topo-manifold-check'){
  expected=input.shape==='pair'||(input.shape==='pinched'&&input.split_vertex);
 }else expected=Boolean(input.reverse_second);
 assert.equal(s.accepted,expected,JSON.stringify({id,input,s}));
 if(input.shape==='pinched'){
  assert.equal(s.source.vertices_m.length,input.split_vertex?6:5);
  if(input.split_vertex)assert.deepEqual(s.source.vertices_m[0],s.source.vertices_m[5]);
  else assert.equal(s.error,'NonManifoldVertex(0)');
 }
 if(input.shape==='hole_overuse')assert.equal(s.error,'NonManifoldEdge(4)');
 if(input.shape==='bad_reference')assert.equal(s.error,'InvalidReference');
 if(id==='topo-winding-check'&&input.shape==='pair'){
  const label=output.scene.labels.find(l=>l.text==='F1 n');assert.ok(label);
  assert.ok(Math.abs(label.point[1]-(input.reverse_second?1:-1)*input.normal_length_m)<1e-10);
 }
}
