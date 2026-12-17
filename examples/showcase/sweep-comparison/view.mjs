// 只显示 RCMG WASM 返回的三角面和特征线。四视口共享相机姿态与物理比例。
import {WebGLRenderer,Scene,Vector3,Mesh,MeshStandardMaterial,LineSegments,LineBasicMaterial,
  OrthographicCamera,BufferGeometry,Float32BufferAttribute,DirectionalLight,HemisphereLight,Box3} from 'three';
import init,{runExample} from 'showcase';
const get=id=>document.getElementById(id);
const embedded=window.self!==window.top;
if(embedded)document.documentElement.classList.add('embedded');
const message=get('message');
const board=get('board'),canvas=board.querySelector('canvas');
const sections=[...board.querySelectorAll('section')];
const angle=get('angle'),wall=get('wall'),limit=get('limit');
const rad=Math.PI/180;
let spatial=false;
const planarLabels=sections.map(el=>[el.id,el.querySelector('h2').firstChild.data,el.querySelector('span').textContent,el.querySelector('p').textContent]);
const spatialLabels=[
  ['round','Round','外圆角','以折点为轴心，仅外侧转圆，内侧求交。'],
  ['fillet','Fillet','相切弯道','直段裁至切点，整个截面沿圆弧转弯。'],
  ['mixed','Mixed','逐点混用','首弯用 Round，抬升段用 Fillet。'],
  ['miter','Miter','尖角','延长两侧直壁至交线，保留折角。'],
];
if(embedded)get('help').textContent='拖动同步旋转，Shift + 滚轮缩放。俯视时打开透视孔道，检查内壁走向。';
const flatNote=get('note').textContent;
function configure(space){
  spatial=space;
  get('space').setAttribute('aria-pressed',space);
  get('first').textContent=space?'末段抬升':'转向角';
  get('last').textContent=space?'弯道半径':'尖长比上限';
  get('note').textContent=space?'空间折线  ·  两处 90° 转向  ·  体积为网格近似值':flatNote;
  Object.assign(angle,space?{min:3,max:8,step:.1,value:6}:{min:-130,max:130,step:1,value:90});
  Object.assign(limit,space?{min:4,max:6,value:5}:{min:1,max:4,value:2});
  (space?spatialLabels:planarLabels).forEach(([id,name,label,hint],i)=>{
    const el=sections[i];el.id=id;
    el.querySelector('h2').firstChild.data=name;
    el.querySelector('span').textContent=label;
    el.querySelector('p').textContent=hint;
  });
}
let azimuth=28,elevation=39,zoom=1,see=false;
const read=control=>control.valueAsNumber;
const geometry=points=>{
  const result=new BufferGeometry();
  result.setAttribute('position',new Float32BufferAttribute(points,3));
  return result;
};
function makeScene(element){
  const scene=new Scene();
  const sun=new DirectionalLight(0xfff8e9,2.1);
  sun.position.set(-5,11,6);
  scene.add(new HemisphereLight(0xe9fbff,0x7d959b,1.85),sun);
  const body=new Mesh(new BufferGeometry(),new MeshStandardMaterial({
    color:0x9bced0,roughness:.78,polygonOffset:true,polygonOffsetFactor:1,polygonOffsetUnits:1
  }));
  const lines=new LineSegments(new BufferGeometry(),new LineBasicMaterial({color:0x164856}));
  scene.add(body,lines);
  const camera=new OrthographicCamera(-10,10,10,-10,.1,100);
  return {element,scene,body,lines,camera,figure:element.querySelector('figure')};
}
async function main(){
  if(OFFLINE){
    const bytes=Uint8Array.from(atob(WASM_GZIP),c=>c.charCodeAt(0));
    const stream=new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
    await init({module_or_path:await new Response(stream).arrayBuffer()});
  } else {
    await init();
  }
  const renderer=new WebGLRenderer({canvas,antialias:true,alpha:true});
  const views=sections.map(makeScene);
  const bounds=new Box3(), center=new Vector3();
  function draw(){
    const rect=board.getBoundingClientRect();
    const pixelRatio=Math.min(2,window.devicePixelRatio||1);
    if(renderer.getPixelRatio()!==pixelRatio)renderer.setPixelRatio(pixelRatio);
    if(canvas.width!==Math.floor(rect.width*pixelRatio)||canvas.height!==Math.floor(rect.height*pixelRatio)){
      renderer.setSize(rect.width,rect.height,false);
    }
    renderer.setScissorTest(false);
    renderer.clear();
    renderer.setScissorTest(true);
    const yaw=azimuth*rad, pitch=elevation*rad;
    const direction=new Vector3(Math.sin(yaw)*Math.cos(pitch),Math.sin(pitch),Math.cos(yaw)*Math.cos(pitch));
    // 同一投影范围覆住四种连接，避免将较短的切角放大后造成误判。
    const size=bounds.getSize(new Vector3());
    const across=Math.abs(size.x*Math.cos(yaw))+Math.abs(size.z*Math.sin(yaw));
    const high=Math.abs(size.y*Math.cos(pitch))+Math.abs(Math.sin(pitch))*(Math.abs(size.x*Math.sin(yaw))+Math.abs(size.z*Math.cos(yaw)));
    for(const {scene,camera,figure,body,lines} of views){
      const frame=figure.getBoundingClientRect();
      const {width:w,height:h}=frame;
      const x=frame.left-rect.left,y=rect.bottom-frame.bottom;
      renderer.setViewport(x,y,w,h);renderer.setScissor(x,y,w,h);
      const units=Math.max(across/w,high/h)*1.16/zoom;
      camera.left=-w*units/2;camera.right=-camera.left;
      camera.top=h*units/2;camera.bottom=-camera.top;
      camera.position.copy(center).addScaledVector(direction,48);
      camera.lookAt(center);camera.updateProjectionMatrix();
      if(body.material.transparent!==see){
        body.material.transparent=see;body.material.opacity=see ? .24 : 1;
        body.material.depthWrite=!see;body.material.needsUpdate=true;
        lines.material.depthTest=!see;lines.material.depthWrite=!see;
        lines.material.transparent=see;lines.material.needsUpdate=true;
        lines.renderOrder=see?2:0;
      }
      renderer.render(scene,camera);
    }
  }
  function refresh(){
    const wall_m=read(wall),turn_deg=read(angle),miter_limit=read(limit);
    get('degrees').textContent=turn_deg+(spatial?' m':'°');
    get('metres').textContent=wall_m.toFixed(2)+' m';
    get('ratio').textContent=miter_limit.toFixed(1)+(spatial?' m':'');
    const s=wall_m*10;
    get('profile').setAttribute('d',`M0 0H60V30H0Z M${s} ${s}H${30-s/2}V${30-s}H${s}Z M${30+s/2} ${s}H${60-s}V${30-s}H${30+s/2}Z`);
    try {
      const models=views.map(({element})=>JSON.parse(runExample(spatial?'cad-space-sweep':'cad-sweep',
        JSON.stringify(spatial?{mode:element.id,wall_m,rise_m:turn_deg,radius_m:miter_limit,miter_limit:2}:{join:element.id,wall_m,turn_deg,miter_limit,arc_tolerance_m:.002}))));
      bounds.makeEmpty();
      views.forEach(({element,body,lines},i)=>{
        const {summary,scene}=models[i];
        element.querySelector('strong').textContent=summary.volume_m3.toFixed(3)+' m³';
        if(spatial){
          const info=document.createElement('small');
          info.textContent=summary.revolved_faces+' 个旋转面 · '+summary.arc_rails+' 条圆弧';
          element.querySelector('strong').append(info);
        }
        element.dataset.applied=summary.applied_join??summary.mode;
        if(!spatial&&element.id==='miter') element.querySelector('span').textContent=summary.applied_join==='square'?'超限，已方切':'尖角';
        body.geometry.dispose();lines.geometry.dispose();
        body.geometry=geometry(scene.triangles.flat(2));body.geometry.computeVertexNormals();
        body.geometry.computeBoundingBox();bounds.union(body.geometry.boundingBox);
        lines.geometry=geometry(scene.lines.flatMap(line=>line.points.flat()));
      });
      bounds.getCenter(center);draw();message.hidden=true;
    }catch(e){message.hidden=false;message.textContent='无法生成，请重置参数。'+String(e);}
  }
  function orient(kind){
    get('top').setAttribute('aria-pressed',kind==='top');
    get('iso').setAttribute('aria-pressed',kind==='iso');
    if(kind){azimuth=kind==='top'?0:28;elevation=kind==='top'?89.999:39;zoom=1;}
    get('see').setAttribute('aria-pressed',see);
    draw();
  }
  let drag;
  canvas.onpointerdown=e=>{drag=[e.clientX,e.clientY,azimuth,elevation];canvas.setPointerCapture(e.pointerId);};
  canvas.onpointermove=e=>{
    if(!drag)return;
    azimuth=drag[2]-(e.clientX-drag[0])*.4;
    elevation=Math.max(-89.99,Math.min(89.99,drag[3]+(e.clientY-drag[1])*.4));orient(null);
  };
  canvas.onlostpointercapture=()=>{drag=null;};
  // 内嵌视图让普通滚轮继续滚动文档，按住 Shift 才缩放。
  canvas.onwheel=e=>{
    if(embedded&&!e.shiftKey)return;
    e.preventDefault();zoom=Math.max(.55,Math.min(2.8,zoom*Math.exp(-(e.deltaY||e.deltaX)*.001)));draw();
  };
  canvas.onkeydown=e=>{
    if(!e.key.startsWith('Arrow'))return;
    e.preventDefault();azimuth+=e.key==='ArrowLeft'?-5:e.key==='ArrowRight'?5:0;
    elevation=Math.max(-89.99,Math.min(89.99,elevation+(e.key==='ArrowUp'?5:e.key==='ArrowDown'?-5:0)));orient(null);
  };
  for(const kind of ['iso','top'])get(kind).onclick=()=>orient(kind);
  get('see').onclick=()=>{see=!see;get('see').setAttribute('aria-pressed',see);draw();};
  get('space').onclick=()=>{configure(!spatial);refresh();orient('iso');};
  get('reset').onclick=()=>{configure(spatial);wall.value=.5;see=false;refresh();orient('iso');};
  for(const input of [angle,wall,limit])input.oninput=refresh;
  configure(SPATIAL_DEFAULT);refresh();
  new ResizeObserver(draw).observe(board);
}
main().catch(e=>{message.textContent='无法加载演示，请在支持 WebGL 2 的新版浏览器中打开。'+String(e);});
