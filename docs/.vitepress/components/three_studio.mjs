// 显示专用材质、光照和参照层；不改写原网格、拓扑或计算回执。
import {MeshStandardMaterial,MeshBasicMaterial,HemisphereLight,DirectionalLight,Mesh,PlaneGeometry,
 ShadowMaterial,GridHelper,DoubleSide,PMREMGenerator} from 'three';
import {RoomEnvironment} from 'three/addons/environments/RoomEnvironment.js';
import {toCreasedNormals} from 'three/addons/utils/BufferGeometryUtils.js';
export function environment(renderer){
 const generator=new PMREMGenerator(renderer),room=new RoomEnvironment();
 const target=generator.fromScene(room,.04);room.dispose();generator.dispose();return target;
}
export function resultMesh(geometry,dimension){
 const display=dimension===3?toCreasedNormals(geometry,Math.PI/6):geometry;
 if(display!==geometry)geometry.dispose();
 const material=dimension===2?new MeshBasicMaterial({color:'#19a77a',transparent:true,opacity:.18,side:DoubleSide,depthWrite:false,toneMapped:false}):
  new MeshStandardMaterial({color:'#a3c3d2',metalness:.18,roughness:.34,side:DoubleSide,envMapIntensity:.8});
 material.polygonOffset=true;material.polygonOffsetFactor=1;material.polygonOffsetUnits=1;
 const mesh=new Mesh(display,material);mesh.castShadow=dimension===3;mesh.receiveShadow=dimension===3;return mesh;
}
export function studio(scene,extent,radius,upAxis){
 scene.add(new HemisphereLight('#e5efff','#697485',.8));
 const center=extent.getCenter(extent.min.clone());
 const key=new DirectionalLight('#fff4e8',3.2);
 key.position.copy(center).add(upAxis==='z'?extent.min.clone().set(3,-4,6).multiplyScalar(radius):extent.min.clone().set(3,5,4).multiplyScalar(radius));
 key.target.position.copy(center);key.castShadow=true;key.shadow.mapSize.set(1024,1024);
 const r=radius*2;Object.assign(key.shadow.camera,{left:-r,right:r,top:r,bottom:-r,near:radius*.05,far:radius*20});
 key.shadow.normalBias=.002*radius;key.shadow.bias=-.0001;scene.add(key,key.target);
 const fill=new DirectionalLight('#c9e2ff',1.2);fill.position.copy(center).add(extent.min.clone().set(-3,2,-2).multiplyScalar(radius));fill.target.position.copy(center);scene.add(fill,fill.target);
 const grid=new GridHelper(radius*5,20,'#a5b2c4','#d8e0eb');
 const plane=new Mesh(new PlaneGeometry(radius*8,radius*8),new ShadowMaterial({opacity:.17,depthWrite:false}));
 plane.receiveShadow=true;
 if(upAxis==='z'){grid.rotation.x=Math.PI/2;grid.position.set(center.x,center.y,extent.min.z-radius*.005);plane.position.copy(grid.position);}
 else{grid.position.set(center.x,extent.min.y-radius*.005,center.z);plane.rotation.x=-Math.PI/2;plane.position.copy(grid.position);}
 grid.name='display-reference-grid';plane.name='display-shadow-receiver';scene.add(grid,plane);
}
