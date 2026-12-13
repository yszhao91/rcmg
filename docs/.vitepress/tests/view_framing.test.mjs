import test from 'node:test';
import assert from 'node:assert/strict';
import {Box3,Vector3,PerspectiveCamera} from 'three';
import {perspectiveDistance,viewDirection} from '../components/view_framing.mjs';
test('显示包围盒八角在横竖屏透视中完整可见，细长模型不会被包围球过度缩小',()=>{
 for(const size of [[2.4,1.3,1.2],[20,.01,.01],[.01,20,.01],[1,1,1]])for(const aspect of [.5,1,1.8,3])for(const kind of ['front','top','iso',[-1,1,2]]){
  const box=new Box3(new Vector3(-size[0]/2,-size[1]/2,-size[2]/2),new Vector3(size[0]/2,size[1]/2,size[2]/2));
  const camera=new PerspectiveCamera(38,aspect,.000001,10000);camera.up.set(0,0,1);const dir=viewDirection(kind,'z');
  camera.position.copy(dir).multiplyScalar(perspectiveDistance(box,dir,camera.up,38,aspect));camera.lookAt(0,0,0);camera.updateMatrixWorld();
  let maximum=0;
  for(let i=0;i<8;i++){const p=new Vector3(i&1?box.max.x:box.min.x,i&2?box.max.y:box.min.y,i&4?box.max.z:box.min.z).project(camera);assert.ok(Math.abs(p.x)<=.820000001&&Math.abs(p.y)<=.820000001&&p.z>-1&&p.z<1);maximum=Math.max(maximum,Math.abs(p.x),Math.abs(p.y));}
  // 端视细杆受近裁剪安全距离限制；这里只要求可展开的正视长轴充分占屏。
  if(kind==='front'&&size[0]>=size[1])assert.ok(maximum>.79,JSON.stringify({size,aspect,kind,maximum}));
 }
});
test('案例取景方向不能为零、非有限或平行up，也不改变原向量',()=>{
 const input=[-1,1,2],copy=[...input];assert.ok(Math.abs(viewDirection(input,'y').length()-1)<1e-14);assert.deepEqual(input,copy);
 for(const value of [[0,0,0],[NaN,0,1],[Infinity,1,0],[0,1,0],[1e300,0,1],[1,2]])assert.throws(()=>viewDirection(value,'y'));
});
