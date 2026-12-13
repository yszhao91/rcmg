import {perspectiveDistance,viewDirection} from './view_framing.mjs';
// Three.js文档展示层；只读取原回执，坐标、法线和参考网格均不写回算法。
import {Scene,Color,PerspectiveCamera,OrthographicCamera,WebGLRenderer,BufferGeometry,Float32BufferAttribute,
 Points,PointsMaterial,Box3,Box3Helper,Vector3,MOUSE,ACESFilmicToneMapping,SRGBColorSpace,PCFShadowMap} from 'three';
import {OrbitControls} from 'three/addons/controls/OrbitControls.js';
import {Line2} from 'three/addons/lines/Line2.js';
import {LineGeometry} from 'three/addons/lines/LineGeometry.js';
import {ViewHelper} from 'three/addons/helpers/ViewHelper.js';
import {LineMaterial} from 'three/addons/lines/LineMaterial.js';
import {spatialData,displayCoordinates} from './view_data.mjs';
import {environment,resultMesh,studio} from './three_studio.mjs';
export function createThreeView(canvas,host,upAxis='y',viewFrame,onFrame,initialDirection){
 const scene=new Scene(),perspective=new PerspectiveCamera(38,1,.01,1000),orthographic=new OrthographicCamera(-1,1,1,-1,.001,1000);
 if(upAxis==='z')perspective.up.set(0,0,1);
 let camera=perspective;
 const renderer=new WebGLRenderer({canvas,antialias:true,preserveDrawingBuffer:true});
 renderer.setPixelRatio(Math.min(devicePixelRatio||1,2));renderer.outputColorSpace=SRGBColorSpace;
 renderer.toneMapping=ACESFilmicToneMapping;renderer.toneMappingExposure=1;renderer.shadowMap.type=PCFShadowMap;
 let controls=new OrbitControls(camera,canvas);controls.enableDamping=false;
 let disposed=false,dimension=3,center=new Vector3(),radius=1,extent=new Box3();
 let anchor,identity,revision,lastArgs,environmentTarget,displayPosition;
 let labels=[],lineMaterials=[],visibleCorners=[],surfaces=[],surfaceMode='solid';
 const helper=new ViewHelper(camera,canvas);
 const overlay=document.createElement('div');overlay.className='rcmg-point-labels';host.append(overlay);
 function draw(){
  if(disposed)return;
  renderer.render(scene,camera);
  // 助手只叠加深度层，不能自动清空已完成的主画面。
  if(dimension===3){helper.camera=camera;renderer.autoClear=false;try{helper.render(renderer);}finally{renderer.autoClear=true;}}
  onFrame?.({clipped:visibleCorners.some(p=>{const q=p.clone().project(camera);return Math.abs(q.x)>1||Math.abs(q.y)>1;})});
  for(const label of labels){const p=label.point.clone().project(camera);label.element.style.left=`${(p.x+1)*host.clientWidth/2}px`;label.element.style.top=`${(1-p.y)*host.clientHeight/2}px`;label.element.hidden=p.z< -1||p.z>1;}
  canvas.dataset.frames=String(Number(canvas.dataset.frames||0)+1);
 }
 function resize(){
  const width=host.clientWidth,height=host.clientHeight;if(!width||!height||disposed)return;
  renderer.setSize(width,height,false);
  if(camera.isPerspectiveCamera)camera.aspect=width/height;
  else{const half=(camera.top-camera.bottom)/2;camera.left=-half*width/height;camera.right=half*width/height;}
  camera.updateProjectionMatrix();for(const m of lineMaterials)m.resolution.set(width,height);draw();
 }
 function clear(){
  scene.traverse(object=>{object.geometry?.dispose();object.shadow?.dispose();for(const material of [object.material].flat().filter(Boolean))material.dispose();});
  scene.clear();labels=[];lineMaterials=[];surfaces=[];overlay.replaceChildren();
 }
 function fit(){
  const aspect=(host.clientWidth||720)/(host.clientHeight||400),size=extent.getSize(new Vector3());
  if(dimension===2){
   const h=Math.max(size.y/2,size.x/(2*aspect),.1)*1.4;
   Object.assign(camera,{left:-h*aspect,right:h*aspect,top:h,bottom:-h,zoom:1});camera.position.copy(center).add(new Vector3(0,0,radius*5));
  }else{
   const direction=viewDirection(initialDirection??viewFrame?.orientation,upAxis);
   camera.position.copy(center).addScaledVector(direction,perspectiveDistance(extent,direction,camera.up,camera.fov,aspect));
  }
  camera.near=Math.max(radius*.001,1e-5);camera.far=Math.max(radius*1000,100);camera.updateProjectionMatrix();
  controls.target.copy(center);controls.update();
 }
 function update(id,input,output,frameRevision,force=false){
  lastArgs=[id,input,output,frameRevision];
  const data=spatialData(id,input,output,viewFrame),nextDimension=data.dimension||3;
  const fresh=force||id!==identity||frameRevision!==revision||dimension!==nextDimension;
  if(fresh)anchor=(data.framingPoints??data.points).map(p=>[...p]);
  const position=displayCoordinates(data.points,anchor);
  displayPosition=position;
  clear();dimension=nextDimension;camera=dimension===2?orthographic:perspective;if(controls.object!==camera){controls.removeEventListener('change',draw);controls.dispose();controls=new OrbitControls(camera,canvas);controls.addEventListener('change',draw);}
  scene.background=new Color(dimension===2?'#fbfcfe':'#edf1f6');renderer.shadowMap.enabled=dimension===3;
  controls.enableRotate=dimension===3;controls.mouseButtons.LEFT=dimension===2?MOUSE.PAN:MOUSE.ROTATE;
  canvas.dataset.dimension=String(dimension);canvas.dataset.presentation=dimension===2?'diagram':'studio';
  canvas.dataset.displayedLines=String(data.lines.length);
  canvas.dataset.framing=String(frameRevision??0);canvas.dataset.fixedScale=JSON.stringify(anchor[0]);
  extent.setFromPoints(anchor.map(p=>new Vector3(...position(p))));
  center=extent.getCenter(new Vector3());radius=Math.max(extent.getSize(new Vector3()).length()/2,.15);
  controls.minDistance=radius*.05;controls.maxDistance=radius*100;controls.minZoom=.05;controls.maxZoom=100;
  for(const item of data.lines){
   const positions=item.points.flatMap(position);
   if(!item.points_only&&item.points.length>1){
    const geometry=new LineGeometry();geometry.setPositions(positions);
    const material=new LineMaterial({color:item.color,linewidth:item.color==='#b5bdcc'?1.2:dimension===3&&data.triangles?.length?1.15:2.2,toneMapped:false,alphaToCoverage:true});
    material.resolution.set(host.clientWidth||720,host.clientHeight||400);lineMaterials.push(material);
    const line=new Line2(geometry,material);line.computeLineDistances();scene.add(line);
   }
   if(item.dots!==false){const geometry=new BufferGeometry();geometry.setAttribute('position',new Float32BufferAttribute(positions,3));scene.add(new Points(geometry,new PointsMaterial({color:item.color,size:6,sizeAttenuation:false,toneMapped:false})));}
  }
  for(const box of data.boxes)scene.add(new Box3Helper(new Box3(new Vector3(...position(box.points[0])),new Vector3(...position(box.points[1]))),box.color));
  if(data.triangles?.length){
   const geometry=new BufferGeometry();geometry.setAttribute('position',new Float32BufferAttribute(data.triangles.flatMap(t=>t.flatMap(position)),3));geometry.computeVertexNormals();
   const mesh=resultMesh(geometry,dimension);
   if(data.triangleColors){
    if(dimension!==2||data.triangleColors.length!==data.triangles.length||data.triangleColors.some(c=>!/^#[0-9a-f]{6}$/i.test(c)))throw new Error('Invalid per-cell display colors');
    geometry.setAttribute('color',new Float32BufferAttribute(data.triangleColors.flatMap(c=>{const v=new Color(c).toArray();return [...v,...v,...v];}),3));
    mesh.material.vertexColors=true;mesh.material.color.set('#ffffff');mesh.material.opacity=.5;
   }
   mesh.visible=surfaceMode==='solid';surfaces.push(mesh);scene.add(mesh);
  }
  if(dimension===3){
   if(data.triangles?.length&&!environmentTarget)environmentTarget=environment(renderer);
   scene.environment=data.triangles?.length?environmentTarget.texture:null;studio(scene,extent,radius,upAxis);
  }else scene.environment=null;
  const visible=[...data.lines.flatMap(l=>l.points),...data.boxes.flatMap(b=>b.points),...(data.triangles||[]).flat()];
  const bounds=new Box3().setFromPoints(visible.map(p=>new Vector3(...position(p))));
  visibleCorners=visible.length?[0,1,2,3,4,5,6,7].map(mask=>new Vector3(mask&1?bounds.max.x:bounds.min.x,mask&2?bounds.max.y:bounds.min.y,mask&4?bounds.max.z:bounds.min.z)):[];
  labels=(data.labels||[]).map(label=>{const element=document.createElement('span');element.textContent=label.text;overlay.append(element);return {element,point:new Vector3(...position(label.point))};});
  identity=id;revision=frameRevision;
  canvas.dataset.objects=String(scene.children.length);canvas.dataset.surfaceMode=surfaceMode;
  resize();if(fresh)fit();draw();
 }
 const axisHit=event=>{const r=canvas.getBoundingClientRect();return dimension===3&&event.clientX>=r.right-128&&event.clientY>=r.bottom-128;};
 let axisPointer=false;
 const axisDown=event=>{if(axisHit(event)){axisPointer=true;controls.enabled=false;canvas.setPointerCapture(event.pointerId);}};
 const axisUp=event=>{if(axisPointer){helper.center.copy(controls.target);if(helper.handleClick(event))helper.update(10);axisPointer=false;controls.enabled=true;controls.update();draw();}};
 const axisCancel=()=>{axisPointer=false;controls.enabled=true;};
 canvas.addEventListener('pointerdown',axisDown,true);canvas.addEventListener('pointerup',axisUp);canvas.addEventListener('pointercancel',axisCancel);
 controls.addEventListener('change',draw);const observer=new ResizeObserver(resize);observer.observe(host);
 canvas.dataset.renderer='three@0.187.0';canvas.dataset.upAxis=upAxis;canvas.dataset.frames='0';
 function projectPoint(point){const p=new Vector3(...displayPosition(point)).project(camera),r=canvas.getBoundingClientRect();return [r.left+(p.x+1)*r.width/2,r.top+(1-p.y)*r.height/2];}
 function planePoint(x,y){if(dimension!==2)throw new Error('Editing requires the XY display plane');const r=canvas.getBoundingClientRect(),p=new Vector3(2*(x-r.left)/r.width-1,1-2*(y-r.top)/r.height,0).unproject(camera);return displayPosition.inverse([p.x,p.y,0]).slice(0,2);}
 return {update,projectPoint,planePoint,orient(kind){if(dimension!==3)return;const distance=camera.position.distanceTo(controls.target);const direction=viewDirection(kind,upAxis);camera.position.copy(controls.target).addScaledVector(direction,distance);controls.update();draw();},surface(mode){if(mode===surfaceMode)return;surfaceMode=mode;for(const mesh of surfaces)mesh.visible=mode==='solid';canvas.dataset.surfaceMode=mode;draw();},reset(){if(lastArgs)update(...lastArgs,true);},dispose(){disposed=true;observer.disconnect();controls.removeEventListener('change',draw);controls.dispose();canvas.removeEventListener('pointerdown',axisDown,true);canvas.removeEventListener('pointerup',axisUp);canvas.removeEventListener('pointercancel',axisCancel);helper.dispose();clear();environmentTarget?.dispose();renderer.dispose();renderer.forceContextLoss();overlay.remove();}};
}
