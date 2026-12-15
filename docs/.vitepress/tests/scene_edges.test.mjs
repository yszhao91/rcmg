import test from 'node:test';
import assert from 'node:assert/strict';
import {displayedScene} from '../components/scene_edges.mjs';
test('实体棱线模式只隐藏原Owner标记的接缝，几何相同的未标记作者边必须保留',()=>{
 const points=[[1,0,0],[1,0,1]],seam={points,parameter_seam:true},real={points},partition={points,surface_partition:true};
 const scene={lines:[seam,real,partition],triangles:[],labels:[]},snapshot=structuredClone(scene);
 assert.deepEqual(displayedScene(scene).lines,[real]);
 assert.deepEqual(displayedScene(scene,{seams:true}).lines,[seam,real]);
 assert.deepEqual(displayedScene(scene,{partitions:true}).lines,[real,partition]);
 assert.deepEqual(displayedScene(scene,{seams:true,partitions:true}).lines,scene.lines);
 assert.deepEqual(scene,snapshot);assert.equal(displayedScene(scene).triangles,scene.triangles);
});

test('圆端墩的相切分界线可单独查看，保留墩顶墩底和同位置实体棱线',()=>{
 const points=[[1,0,0],[1,2,0]],rim={points},join={points,tangent_join:true};
 const scene={lines:[rim,join]};
 assert.deepEqual(displayedScene(scene).lines,[rim]);
 assert.deepEqual(displayedScene(scene,{joins:true}).lines,scene.lines);
});
