// 仅Three.js预览取景：对归一化显示包围盒求透视距离，不改作者几何或尺寸。
import {Vector3} from 'three';
export function viewDirection(kind,upAxis){
 if(Array.isArray(kind)){
  if(kind.length!==3||kind.some(x=>!Number.isFinite(x)||Math.abs(x)>1e6)||!kind.some(x=>Math.abs(x)>=1e-6))throw new Error('Invalid authored view direction');
  const direction=new Vector3(...kind).normalize(),up=upAxis==='z'?new Vector3(0,0,1):new Vector3(0,1,0);
  if(direction.clone().cross(up).lengthSq()<=1e-12)throw new Error('Authored view direction is parallel to up');
  return direction;
 }
 return (kind==='top'?(upAxis==='z'?new Vector3(.001,0,1):new Vector3(0,1,.001)):
  kind==='front'?(upAxis==='z'?new Vector3(0,-1,0):new Vector3(0,0,1)):new Vector3(1,.8,1.4)).normalize();
}
export function perspectiveDistance(box,direction,up,fovDegrees,aspect){
 if(!(aspect>0)||!(fovDegrees>0&&fovDegrees<180)||box.isEmpty())throw new Error('Invalid preview camera extent');
 const center=box.getCenter(new Vector3()),radius=Math.max(box.getSize(new Vector3()).length()/2,.15);
 const forward=direction.clone().normalize(),right=up.clone().cross(forward).normalize(),vertical=forward.clone().cross(right).normalize();
 const tanV=Math.tan(fovDegrees*Math.PI/360),tanH=tanV*aspect,fill=.82;
 let distance=radius*.1;
 for(let i=0;i<8;i++){
  const p=new Vector3(i&1?box.max.x:box.min.x,i&2?box.max.y:box.min.y,i&4?box.max.z:box.min.z).sub(center);
  const depth=p.dot(forward);
  distance=Math.max(distance,depth+radius*.02,depth+Math.abs(p.dot(right))/(tanH*fill),depth+Math.abs(p.dot(vertical))/(tanV*fill));
 }
 if(!Number.isFinite(distance))throw new Error('Invalid preview camera distance');
 return distance;
}
