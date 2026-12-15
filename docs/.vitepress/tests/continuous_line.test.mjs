import assert from 'node:assert/strict';
import test from 'node:test';
import {continuousLine} from '../components/three_view.mjs';

test('大弧、闭圆和直线共用原生连续线，保留每个输入点且不生成侧面',()=>{
 for(const points of [[-1,0,0,1,0,0], ...[1.5,2].map(k=>
  Array.from({length:129},(_,i)=>[Math.cos(k*Math.PI*i/128),Math.sin(k*Math.PI*i/128),0]).flat())]){
  const line=continuousLine(points,'#009977');
  assert.equal(line.type,'Line');
  assert.equal(line.material.type,'LineBasicMaterial');
  assert.equal(line.geometry.index,null);
  assert.deepEqual(Object.keys(line.geometry.attributes),['position']);
  assert.deepEqual(line.geometry.attributes.position.array,Float32Array.from(points));
 }
});
