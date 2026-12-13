import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {compareHousingMesh,compareHousingOutputs} from '../../../examples/showcase/housing-mesh-oracle.mjs';
const a=[0,0,0],b=[2,0,0],c=[2,2,0],d=[0,2,0];
const first=[[a,b,c],[a,c,d]],second=[[b,c,d],[b,d,a]];
test('原Linux/WASM首错地板原件：不同三角化仍是同一有向带孔材料域',async()=>{
 const fixture=JSON.parse(await readFile(new URL('../../../examples/showcase/tests/fixtures/housing_floor_linux_wasm.json',import.meta.url),'utf8'));
 assert.notDeepEqual(fixture.wasm,fixture.native);
 const r=compareHousingMesh(fixture.wasm,fixture.native,fixture.tolerance_m);
 assert.equal(r.horizontal_patches.length,1);assert.equal(r.horizontal_patches[0].triangles,134);
 assert.equal(r.horizontal_patches[0].boundary_edges,132);
});
test('同一平面材料边界允许不同内对角线，并保留原回执',()=>{
 const before=structuredClone([first,second]);const r=compareHousingMesh(second,first,1e-6);
 assert.equal(r.horizontal_patches[0].boundary_edges,4);assert.equal(r.horizontal_patches[0].area_native_m2,4);
 assert.deepEqual([first,second],before);
});
test('原Linux/WASM曲面三角排列原件必须同向等价',async()=>{
 const f=JSON.parse(await readFile(new URL('../../../examples/showcase/tests/fixtures/housing_surface_order_linux_wasm.json',import.meta.url),'utf8'));
 assert.notDeepEqual(f.wasm,f.native);const r=compareHousingMesh(f.wasm,f.native,f.tolerance_m);assert.equal(r.nonhorizontal_triangles,688);
});
test('非共面三角可循环/重排，但不能翻面或用另一对角线改面',()=>{
 const q=[2,2,1],surface=[[a,b,q],[a,q,d]];
 assert.doesNotThrow(()=>compareHousingMesh([[q,d,a],[b,q,a]],surface,1e-6));
 assert.throws(()=>compareHousingMesh([[q,b,a],[a,q,d]],surface,1e-6),/multiset/);
 assert.throws(()=>compareHousingMesh([[b,q,d],[b,d,a]],surface,1e-6));
});
test('缺面、翻面、重复覆盖、超容差移动与非水平变化必须失败',()=>{
 for(const broken of [first.slice(1),[[a,c,b],[a,c,d]],[[a,b,c],[a,b,c]],second.map(t=>t.map(p=>[p[0]+.01,p[1],p[2]])),[[a,b,[2,2,.01]],[a,c,d]]]){
  assert.throws(()=>compareHousingMesh(broken,first,1e-6));
 }
});
test('孔的有向边界不允许用相同数量三角填平或改写',()=>{
 const outer=[[0,0,0],[3,0,0],[3,3,0],[0,3,0]],inner=[[1,1,0],[2,1,0],[2,2,0],[1,2,0]];
 const ring=[];for(let i=0;i<4;i++){const j=(i+1)%4;ring.push([outer[i],outer[j],inner[j]],[outer[i],inner[j],inner[i]]);}
 const filled=structuredClone(ring);filled.splice(0,2,[inner[0],inner[1],inner[2]],[inner[0],inner[2],inner[3]]);
 assert.throws(()=>compareHousingMesh(filled,ring,1e-6),/boundary/);
});
test('不接受退化三角或用请求容差吞掉短边',()=>{
 assert.throws(()=>compareHousingMesh([[[0,0,0],[1e-8,0,0],[0,1,0]]],[[[0,0,0],[1e-8,0,0],[0,1,0]]],1e-6),/collapsed/);
});
test('结构/曲面/线回执仍须逐项核对，而不是只比壳体体积',()=>{
 const output={summary:{faces:4},scene:{dimension:3,triangles:first,lines:[],labels:[]},frames:[]};
 const changed=structuredClone(output);changed.scene.dimension=2;
 assert.throws(()=>compareHousingOutputs(changed,output,{geometric_tolerance_m:1e-6}));
 const many=structuredClone(output);many.summary.faces=200000;
 const badCount=structuredClone(many);badCount.summary.faces++;
 assert.throws(()=>compareHousingOutputs(badCount,many,{geometric_tolerance_m:1e-6}),/exact faces/);
});
