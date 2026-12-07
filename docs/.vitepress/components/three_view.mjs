// 临时文档显示后端。Three.js 只消费 Rust/WASM 回执，不进入 RCMG 的计算依赖。
import { Scene, Color, PerspectiveCamera, WebGLRenderer, BufferGeometry, Float32BufferAttribute,
  Line, LineBasicMaterial, Points, PointsMaterial, Box3, Box3Helper, Vector3, AxesHelper,
  Mesh, MeshLambertMaterial, AmbientLight, DirectionalLight, DoubleSide, MOUSE } from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { spatialData, displayCoordinates } from './view_data.mjs';

export function createThreeView(canvas, host, upAxis='y', viewFrame) {
  const scene = new Scene();
  scene.background = new Color('#f8faff');
  const camera = new PerspectiveCamera(42, 1, 0.01, 100);
  if(upAxis==='z')camera.up.set(0,0,1);
  const renderer = new WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio || 1, 2));
  const controls = new OrbitControls(camera, canvas);
  controls.enableDamping = false;
  controls.minDistance = 0.1; controls.maxDistance = 30;
  let disposed = false;
  let center = new Vector3(), radius = 1;
  let dimension = 3;
  let frameKey;
  const overlay=document.createElement('div'); overlay.className='rcmg-point-labels';host.append(overlay);
  let labels=[];
  const draw = () => {
    if (disposed) return;
    renderer.render(scene, camera);
    for(const label of labels) {
      const p=label.point.clone().project(camera);
      label.element.style.left=`${(p.x+1)*host.clientWidth/2}px`;
      label.element.style.top=`${(1-p.y)*host.clientHeight/2}px`;
      label.element.hidden=p.z < -1 || p.z > 1;
    }
    canvas.dataset.frames = String(Number(canvas.dataset.frames || 0) + 1);
  };
  const resize = () => {
    const width = host.clientWidth, height = host.clientHeight;
    if (!width || !height || disposed) return;
    renderer.setSize(width, height, false); camera.aspect = width / height;
    camera.updateProjectionMatrix(); draw();
  };
  const clear = () => {
    scene.traverse(object => {
      object.geometry?.dispose();
      for (const material of [object.material].flat().filter(Boolean)) material.dispose();
    });
    scene.clear();
    labels=[];overlay.replaceChildren();
  };
  const reset = () => {
    const halfVertical = camera.fov * Math.PI / 360;
    const halfHorizontal = Math.atan(Math.tan(halfVertical) * camera.aspect);
    const distance = radius * 1.15 / Math.sin(Math.min(halfVertical, halfHorizontal));
    camera.position.copy(center).addScaledVector((dimension === 2 ? new Vector3(0, 0, 1) : new Vector3(1, 0.8, 1.4).normalize()), distance);
    controls.target.copy(center);
    controls.update(); draw();
  };
  controls.addEventListener('change', draw);
  const observer = new ResizeObserver(resize); observer.observe(host);
  canvas.dataset.renderer = 'three@0.187.0';
  canvas.dataset.upAxis=upAxis;
  canvas.dataset.frames = '0';
  return {
    update(id, input, output) {
      const data = spatialData(id, input, output,viewFrame), position = displayCoordinates(data.points);
      const preserveView=!!data.frameKey && data.frameKey===frameKey && dimension===(data.dimension||3);
      clear();
      labels=(data.labels||[]).map(label=>{
        const element=document.createElement('span');element.textContent=label.text;overlay.append(element);
        return {element,point:new Vector3(...position(label.point))};
      });
      dimension = data.dimension || 3; controls.enableRotate = dimension !== 2;
      canvas.dataset.dimension=String(dimension);
      controls.mouseButtons.LEFT = dimension === 2 ? MOUSE.PAN : MOUSE.ROTATE;
      const extent = new Box3().setFromPoints(data.points.map(p => new Vector3(...position(p))));
      center = extent.getCenter(new Vector3());
      radius = Math.max(extent.getSize(new Vector3()).length() * 0.5, 0.15);
      controls.minDistance = radius * 0.15; controls.maxDistance = radius * 100;
      for (const item of data.lines) {
        const geometry = new BufferGeometry();
        geometry.setAttribute('position', new Float32BufferAttribute(item.points.flatMap(position), 3));
        scene.add(new Line(geometry, new LineBasicMaterial({ color: item.color })));
        if (item.dots !== false) {
          // 单独几何体避免两个对象共同拥有 GPU 资源。
          scene.add(new Points(geometry.clone(), new PointsMaterial({ color: item.color, size: 7, sizeAttenuation: false })));
        }
      }
      for (const box of data.boxes) {
        scene.add(new Box3Helper(new Box3(new Vector3(...position(box.points[0])),
          new Vector3(...position(box.points[1]))), box.color));
      }
      if (data.triangles?.length) {
        const geometry = new BufferGeometry();
        geometry.setAttribute('position', new Float32BufferAttribute(data.triangles.flatMap(t => t.flatMap(position)), 3));
        geometry.computeVertexNormals();
        scene.add(new Mesh(geometry, new MeshLambertMaterial({ color:'#b9cee5', side:DoubleSide,
          flatShading:true,polygonOffset:true,polygonOffsetFactor:1,polygonOffsetUnits:1 })));
        scene.add(new AmbientLight(0xffffff,1.7));
        const light=new DirectionalLight(0xffffff,2);light.position.set(2,4,6);scene.add(light);
      }
      // 三维方向辅助不作为二维算法数据，避免其颜色被误读为计算结果曲线。
      if (dimension === 3) scene.add(new AxesHelper(0.35));
      canvas.dataset.objects = String(scene.children.length);
      resize();if(!preserveView)reset();frameKey=data.frameKey;
    },
    reset,
    dispose() {
      disposed = true; observer.disconnect(); controls.removeEventListener('change', draw);
      controls.dispose(); clear(); renderer.dispose(); renderer.forceContextLoss();
      overlay.remove();
    },
  };
}
