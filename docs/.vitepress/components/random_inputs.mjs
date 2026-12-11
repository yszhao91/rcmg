// 仅生成调试输入；不求解、不计算几何结果。种子展开使用平台 WebCrypto，避免自建随机算法内核。
import { constraintInput } from './random_constraints.mjs';
import { modelingInput } from './random_modeling.mjs';
export async function randomInput(id, seed, template, preserveScenario=false) {
  if (!Number.isInteger(seed) || seed < 0 || seed > 0xffffffff) throw new Error('种子须为0–4294967295整数 / Seed must be a u32');
  const pool = [];
  for (let block = 0; block < 8; block++) {
    const digest = await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(`rcmg-example-input-v1:${id}:${seed}:${block}`));
    const words = new DataView(digest);
    for (let offset = 0; offset < 32; offset += 4) pool.push(words.getUint32(offset, true) / 4294967296);
  }
  let cursor = 0;
  const real = (low, high) => {
    if (cursor === pool.length) throw new Error('Input generation budget exceeded');
    return low + pool[cursor++] * (high - low);
  };
  const integer = (low, high) => Math.floor(real(low, high + 1));
  const vector = (count, low, high) => Array.from({ length: count }, () => Math.round(real(low, high) * 1000) / 1000);
  const value = structuredClone(template), xyz = () => vector(3, -5, 5);
  if(id==='curve-coincidence-proof'){
    const a=integer(0,4)/16,b=integer(10,16)/16;value.scale_m=integer(2,16);value.origin_m=real(-2,2);
    if(value.kind==='rounded-alias'){value.origin_m=1e16;value.scale_m=4*integer(1,4);value.first_fraction=Number.MIN_VALUE;value.last_fraction=b;value.other_first_fraction=1;value.other_last_fraction=1-b;}
    else{value.first_fraction=a;value.last_fraction=b;value.other_first_fraction=value.kind==='reverse-line'?1-a:a;value.other_last_fraction=value.kind==='reverse-line'?1-b:b;}
    if(value.kind==='different-nurbs')value.second_bend=real(1.2,1.8);value.display_separation=real(.15,.6);return value;
  }
  if(id==='curve-planar-degeneracy'){
    value.scale_exponent=integer(-150,150);value.tolerance_ratio=value.kind==='line'?real(.15,1.8):real(.1,.4);
    if(value.kind==='held-arc'){value.first_fraction=0;value.last_fraction=Number.EPSILON*real(.1,.8);}
    else{value.first_fraction=integer(0,3)/16;value.last_fraction=integer(12,16)/16;}
    return value;
  }
  if(id==='atan2-differentiation'){value.x=real(.5,3)*(integer(0,1)?1:-1);value.y=real(.5,3)*(integer(0,1)?1:-1);return value;}
  if(['topo-manifold-check','topo-winding-check'].includes(id)){
    value.scale_m=real(.5,4);value.height_m=real(.2,4);value.normal_length_m=.35*value.scale_m;
    if(!preserveScenario){if(value.shape==='pinched')value.split_vertex=Boolean(integer(0,1));else value.reverse_second=Boolean(integer(0,1));}
    if(Array.isArray(value.vertices_m)){
      const absolute=value.vertices_m.flat().map(Math.abs);
      if(!absolute.every(x=>Number.isFinite(x)&&x<=1000))throw new Error('Demo author coordinates must remain within ±1000m');
      const scale=real(.5,Math.min(1.5,998/Math.max(1,...absolute))),d=vector(3,-2,2);
      value.vertices_m=value.vertices_m.map(p=>p.map((x,i)=>x*scale+d[i]));
    }
    return value;
  }
  if(['mesh-surface-properties','mesh-mass-properties'].includes(id)){
    value.width_m=real(.5,8);value.height_m=real(.5,8);value.shift_m=real(-8,8);value.cut_ratio=real(.2,.7);
    if(id==='mesh-mass-properties'){value.depth_m=real(.5,8);value.cavity_offset=real(.2,.8);}else value.tilt_degrees=real(-65,65);
    if(Array.isArray(value.vertices_m)){const scale=real(.5,2),d=vector(3,-2,2);value.vertices_m=value.vertices_m.map(p=>p.map((x,i)=>x*scale+d[i]));}
    return value;
  }
  if(['sampled-integral','pi-estimate'].includes(id)){
    value.seed=integer(0,0xffffffff);if(value.count>0)value.count=2**integer(3,8);
    if(Array.isArray(value.samples))value.samples=value.samples.map(p=>p.map(x=>Math.abs(x)>1?x*real(1.01,1.1):Math.max(id==='pi-estimate'?-1:0,Math.min(1,x+real(-.03,.03)))));
    if(id==='sampled-integral'){const a=real(-1,.5),b=real(.8,3);[value.a,value.b]=value.a===value.b?[a,a]:value.a<value.b?[a,b]:[b,a];}
    return value;
  }
  if(id==='integration'){
    const low=real(-1,.5),high=real(.8,3);
    [value.a,value.b]=value.a===value.b?[low,low]:value.a<value.b?[low,high]:[high,low];
    if(value.intervals!==0)value.intervals=2*integer(2,16)+(value.intervals%2?1:0);
    return value;
  }
  if(['polyline-turns','mesh-displacement'].includes(id)){
    const scale=real(.7,1.4),shift=vector(3,-.3,.3),key=id==='polyline-turns'?'points_m':'vertices_m';
    value[key]=value[key].map(p=>p.map((x,i)=>x*scale+(id==='polyline-turns'&&i===2&&value.normal_policy==='cross'?0:shift[i])));
    value.distance_m*=scale;return value;
  }
  if(id==='sample-displacement'){const scale=real(.7,1.4),shift=vector(3,-1,1);value.positions_m=value.positions_m.map(r=>r.map(p=>p.map((x,i)=>x*scale+shift[i])));value.displacements_m=value.displacements_m.map(r=>r.map(p=>p.map(x=>x*scale)));if(value.factor!==0)value.factor=real(.5,1.5);return value;}
  if(id.startsWith('curve-offset-')){
    const factor=real(.7,1.4),parallel=id==='curve-offset-spatial'&&value.control_points_m.every(p=>p[0]===0&&p[1]===0);
    value.control_points_m=value.control_points_m.map(p=>p.map((x,i)=>x*factor+(parallel||i===2&&id!=='curve-offset-spatial'?0:real(-.08,.08)*factor)));
    value.distance_m*=factor*real(.7,1.3);if(Object.hasOwn(value,'distance_change_m'))value.distance_change_m*=factor*real(.7,1.3);
    value.chord_tolerance_m*=factor*real(.5,1.5);return value;
  }
    if(id==='polyline-fillet'){const factor=real(.7,1.4);value.points_m=value.points_m.map(p=>p.map(x=>x*factor+real(-.03,.03)*factor));value.radius_m*=factor*real(.9,1.1);value.chord_tolerance_m*=factor;return value;}
    if(id==='boolean-copy-array'){value.pitch_m=real(.6,1.5);value.thickness_m=real(.1,.4);value.radius_fraction=real(.12,.28);return value;}
    if(id==='boolean-precision'){value.scale_m=real(.75,1.5);if(value.gap_m!==0)value.gap_m=Math.sign(value.gap_m)*real(.00005,.01);return value;}
  if(['radical-inverse','halton-2d','halton-3d','hammersley-2d','hammersley-hemisphere'].includes(id)){
    value.count=integer(8,256);
    if(value.start_index<4294967295)value.start_index=integer(0,id.startsWith('hammersley-')?32:1000000);
    if(id==='radical-inverse'&&value.base>=2)value.base=integer(2,31);
    if(id.startsWith('hammersley-')&&value.set_size>0)value.set_size=value.start_index+value.count*integer(1,2);
    return value;
  }
  if(id.startsWith('registration-')){const s=Math.min(value.scale_m,10);value.offset_x_m=real(.02,.09)*s;value.offset_y_m=real(-.08,.08)*s;value.offset_z_m=real(-.06,.06)*s;value.yaw_rad=real(-.045,.045);value.layers=integer(value.shape==='room'?9:4,value.shape==='room'?12:8);if(value.noise_m)value.noise_m=real(.0001,.003)*Math.min(s,1);return value;}
  if(id==='odometry-rigid'){value.steps=integer(4,30);value.forward_m=real(.1,1);value.turn_rad=real(-.5,.5);return value;}
  if(id.startsWith('gjk-')){value.size_m=real(.2,1.8);value.offset_x_m=real(-4,4);value.offset_y_m=real(-2,2);value.offset_z_m=real(-2,2);return value;}
  if(id.startsWith('topo-')){value.width_m=real(.3,4);value.height_m=real(.3,3);if('bend_ratio'in value&&value.bend_ratio!==0)value.bend_ratio=real(.2,.9);return value;}
  if(id==='adaptive-integration'){value.a=real(-2,0);value.b=value.a+real(.5,2);return value;}
  if(id==='sobol-2d'){value.count=2**integer(3,10);value.shift_x=integer(0,0xffffffff);value.shift_y=integer(0,0xffffffff);return value;}
  if(id==='interval-midpoint'){
    const [a,b]=value.bounds;
    if(preserveScenario&&a===b&&Math.abs(a)<Number.MIN_VALUE*32){const x=Number.MIN_VALUE*integer(1,16)*Math.sign(a);value.bounds=[x,x];}
    else if(preserveScenario&&Math.max(Math.abs(a),Math.abs(b))>1e300){const x=Number.MAX_VALUE*real(.55,.95);value.bounds=a<0?[-x,x]:[x,Number.MAX_VALUE];}
    else{const x=real(-10,10);value.bounds=[x,x+real(.1,8)];}
    return value;
  }
  if(preserveScenario&&['polygon-offset','polygon-material'].includes(id)){
    // 仅构造作者输入：同尺度/平移保留选定并交差、孔洞、狭颈和描边的起始关系，不在JS求布尔或偏移。
    const scale=real(.75,1.25),shift=vector(2,-2,2);
    const paths=rings=>rings.map(ring=>ring.map(p=>p.map((x,axis)=>x*scale+shift[axis])));
    if(id==='polygon-offset'){
      value.paths_m=paths(value.paths_m);value.distance_m*=scale;value.arc_tolerance_m*=scale;value.tolerance_m*=scale;
    }else{value.subject=paths(value.subject);value.clip=paths(value.clip);value.tolerance_m*=scale;}
    return value;
  }
  if(id==='cubic-offset-fit'){
    const scale=real(.8,1.2);value.scale_m*=scale;value.distance_m*=scale;value.tolerance_m*=scale;
    value.shape_ratio=real(.7,1.4);value.weight=real(.5,3);return value;
  }
  if(['curve-split','curve-trim'].includes(id)){
    value.first_fraction=real(.1,.45);value.second_fraction=real(.55,.9);value.scale_m*=real(.8,1.2);value.weight=real(.3,4);return value;
  }
  if(id==='curve-differentiation'||(preserveScenario&&id==='parametric-native')){
    value.scale_m*=real(.8,1.2);if(value.fraction!==0&&value.fraction!==1)value.fraction=real(.05,.95);
    return value;
  }
  if(id.startsWith('constraint-'))return constraintInput(id,value,real,integer);
  if(id.startsWith('model-')) {value.scale=real(.5,2);value.distance=real(.15,1.2);return modelingInput(id,value,real);}
  if(id.startsWith('boolean-exact-')) {
    value.scale=real(.5,2);value.angle=real(.2,.8);value.radius=real(.2,.45);
    if(id.endsWith('-relations')) {value.relation=['overlap','disjoint','contained','equal','touching'][integer(0,4)];value.operation=['union','intersection','difference'][integer(0,2)];}
    if(id.endsWith('-cutters'))value.cutters=integer(1,3);
    return value;
  }
  switch (id) {
    case 'polygon-offset': {
      const w=real(3,8),h=real(3,8),x=real(-2,2),y=real(-2,2);
      const rect=(a,b,c,d)=>[[a,b],[a+c,b],[a+c,b+d],[a,b+d]];
      value.mode=['offset','open-stroke','closed-stroke'][integer(0,2)];
      value.paths_m=value.mode==='offset'?[rect(x,y,w,h),rect(x+w*.25,y+h*.25,w*.5,h*.5)]:[
        [[x,y],[x+w,y+h],[x,y+h],[x+w,y]]];
      value.distance_m=value.mode==='offset'?real(-1,1):real(.1,.9);
      value.join=['miter','bevel','square','round'][integer(0,3)];
      value.cap=['butt','square','round'][integer(0,2)];value.miter_limit=real(1.5,4);break;
    }
    case 'polygon-material': {
      const rect=(x,y,w,h)=>[[x,y],[x+w,y],[x+w,y+h],[x,y+h]];
      const w=real(2,8),h=real(2,8),x=real(-2,2),y=real(-2,2);
      value.subject=[rect(x,y,w,h)];
      if(integer(0,1))value.subject.push(rect(x+w*.25,y+h*.25,w*.5,h*.5));
      value.clip=[rect(real(x-w*.5,x+w*.8),real(y-h*.5,y+h*.8),real(w*.2,w*.9),real(h*.2,h*.9))];
      value.operation=['union','intersection','difference','xor'][integer(0,3)];
      value.fill_rule='evenodd';break;
    }
    case 'parametric-native': {
      value.family=['line','circle','circular-arc','parabola','hyperbola','rational-quadratic','ellipse','elliptic-arc','bezier','bspline'][integer(0,9)];
      value.origin_m=integer(0,1)?16777216:real(-10,10);
      value.scale_m=10**real(-5,3);value.fraction=real(.05,.95);
      value.weight=real(.05,4);value.segments=integer(16,80);break;
    }
    case 'analytic-precision': {
      value.precision=integer(0,1)?'f64':'f32';
      value.scale_m=10**real(-6,3);
      break;
    }
    case 'inner-boundary-assignment': {
      // native UV保持原参数域；世界Frame仅在Rust源数据构造边界使用m。
      value.point_uv = [real(.15,.6),real(.25,.75)];
      value.separator_uv = integer(0,1) ? [.1,.1,1.2,.9] : [.75,.2,1.2,.8];
      value.world_scale_m = real(.2,12); value.skew = real(-.8,.8);
      value.mirror_u = Boolean(integer(0,1)); break;
    }
    case 'segment-distance-2d': {
      value.segments_m=Array.from({length:integer(2,8)},()=>vector(4,-2,2));
      value.queries_m=Array.from({length:integer(2,6)},()=>vector(2,-2,2));
      value.leaf_capacity=integer(1,8);
      value.degenerate_length_squared_m2=0;
      break;
    }
    case 'segments': value.points = Array.from({ length: 4 }, xyz); break;
    case 'polygons': {
      const w = integer(6, 14), h = integer(6, 12), holes = integer(0, 2);
      value.rings = [[[0, 0], [w, 0], [w, h], [0, h]]];
      // 参数化构造互不相交且严格位于外环内的输入孔，不在宿主求交或修复多边形。
      for (let i = 0; i < holes; i++) {
        const x = w * (i === 0 ? .125 : .625), y = h * real(.125, .35);
        const width = w * real(.125, .2), height = h * real(.2, .35);
        value.rings.push([[x,y],[x,y+height],[x+width,y+height],[x+width,y]]);
      }
      break;
    }
    case 'transform': {
      const scale = vector(3, .25, 3), shift = xyz();
      value.matrix = [scale[0],0,0,0,0,scale[1],0,0,0,0,scale[2],0,...shift,1];
      value.points = Array.from({ length: 5 }, () => [...xyz(),1]).flat(); break;
    }
    case 'bezier': value.controls = Array.from({ length: 4 }, xyz).flat(); value.samples = integer(17, 129); break;
    case 'bvh': {
      value.bounds = Array.from({ length: integer(3, 8) }, () => {
        const origin = Array.from({ length: 3 }, () => integer(-6, 3));
        return [...origin, ...origin.map(x => x + integer(1, 3))];
      }).flat();
      const origin = Array.from({ length: 3 }, () => integer(-5, 2));
      value.query = [...origin, ...origin.map(x => x + integer(2, 6))]; break;
    }
    case 'roots': value.coefficients = [integer(-3,3), integer(-3,3), integer(-3,3), 1]; value.interval = [-5,5]; break;
    case 'linear-solve': {
      // 严格对角占优保证此自动生成域非奇异；列主序，与原计算入口一致。
      value.matrix = [real(4,8),real(-.5,.5),real(-.5,.5),real(-.5,.5),real(4,8),real(-.5,.5),real(-.5,.5),real(-.5,.5),real(4,8)];
      value.rhs = xyz(); break;
    }
    case 'integration': value.a = real(-4,1); value.b = value.a + real(.25,6); value.intervals = integer(2,64)*2; break;
    case 'normal-distribution': value.mean = real(-5,5); value.sigma = real(.2,3); break;
    case 'tensor-matmul': value.a = vector(4,-5,5); value.b = vector(4,-5,5); break;
    case 'optimization': value.start = xyz(); value.target = xyz(); value.rate = real(.05,.4); value.iterations = integer(40,160); break;
    case 'bounded-lcp': value.bias = vector(2,-5,3); value.upper = real(.5,5); value.iterations = integer(20,120); break;
    case 'sat-collision': value.offset = vector(2,-3,3); value.size = real(.5,3); break;
    case 'solid-boolean': {
      value.side = integer(2,8)/4;
      value.offset = Array.from({length:3}, () => integer(1,6)*value.side/8);
      value.operation = ['union','intersection','difference','xor'][integer(0,3)]; break;
    }
    case 'noise-field': value.seed = integer(0,1000000); value.frequency = real(.2,8); value.size = integer(6,24); break;
    case 'noise-texture': value.width = integer(6,24); value.height = integer(6,24); value.seed = integer(0,1000000); value.frequency = real(.25,8); value.octaves = integer(1,6); value.lacunarity = real(1,3); value.persistence = real(.2,.8); break;
    case 'ray-batch': value.aabb_near = real(2,10); value.sphere_center_z = real(2,10); value.sphere_radius = real(.25,1.5); value.triangle_z = real(3,14); value.plane_z = real(2,12); value.direction_scale = real(.25,4); value.max_targets = integer(4,32); break;
    case 'polyline-stationing': {
      // 只对作者输入做同尺度变换；长度、截段和采样仍交给Rust唯一内核。
      // 默认7m/17m路径缩放0.5..4倍，用3.5..68m的有限域检查交互与空间折线。
      const scale = real(.5,4), shift = xyz();
      value.points_m = value.points_m.map((coordinate,index) => coordinate * scale + shift[index % 3]);
      value.start_m *= scale; value.end_m *= scale; value.segments = integer(3,64); break;
    }
    case 'graph-path': value.bridge_cost = real(.2,12); break;
    case 'curve-segment': {
      value.kind=['linear','cubic_bezier','cubic_hermite','catmull_rom_uniform'][integer(0,3)];
      value.controls_m=Array.from({length:value.kind==='linear'?2:4},xyz).flat();
      value.segments=integer(16,64);break;
    }
    case 'railway-track': {
      // 生成域约10..20m，候选轨枕间距0.4..1.2m；不在JS执行站位或网格算法。
      value.points_m=[0,0,0,real(3,6),real(0,1),real(2,5),real(8,11),real(1,2),real(6,9)];
      value.sleeper_spacing_m=real(.4,1.2);value.chunk_length_m=real(2,8);break;
    }
    case 'physics-body-data': {
      // 米制作者输入：盒半尺寸0.1..2m；高度场X/Z总跨度2..12m、样本高度-2..2。
      // 仅选择已知单位旋转，不在JS实现四元数归一化或范围计算。
      value.position_m = xyz();
      value.rotation_xyzw = [[0,0,0,1],[0,0,1,0],[0,1,0,0]][integer(0,2)];
      if (value.kind === 'box') value.half_extents_m = vector(3,.1,2);
      else { value.scale_m = [real(2,12),real(.25,3),real(2,12)]; value.heights = vector(value.samples_x*value.samples_z,-2,2); }
      break;
    }
    case 'loop-subdivision': value.iterations = integer(1,3); break;
    case 'nurbs-surface': value.height = real(-3,3); value.resolution = integer(5,18); break;
    case 'simd-lanes': value.a = vector(4,-5,5); value.b = vector(4,-5,5); break;
    case 'pointcloud-normal': value.slope_x = real(-2,2); value.slope_y = real(-2,2); break;
    case 'robot-forward': value.angles = vector(3,-3,3); value.lengths = vector(3,.25,3); break;
    case 'gravity-integration': value.gravity = real(0,12); value.dt = real(.005,.025); value.steps = integer(40,180); value.damping = real(0,.5); break;
    case 'pid-control': value.target = real(-6,6); value.kp = real(.5,6); value.kd = real(.5,5); break;
    case 'cad-extrusion': value.width = real(.25,5); value.height = real(.25,5); value.distance = real(.25,5); break;
    case 'bim-quantities': value.length = real(.5,12); value.height = real(2,6); value.thickness = real(.1,.6); break;
    case 'disjoint-set':
    case 'rollback-set':
    case 'dependency-graph': {
      value.nodes=integer(2,8);
      value.edges=Array.from({length:integer(2,12)},()=>[integer(0,value.nodes-1),integer(0,value.nodes-1)]);
      if(id==='rollback-set')value.checkpoint_after=integer(0,value.edges.length);
      break;
    }
    case 'stable-arena': value.values=vector(integer(2,8),-8,8); value.remove=integer(0,value.values.length-1); value.replacement=real(-8,8); break;
    case 'segment-schedule': {
      value.domain=integer(4,24);
      value.intervals=Array.from({length:integer(2,8)},(_,i)=>{
        const start=integer(0,value.domain-1); return [start,integer(start+1,value.domain),i];
      }); break;
    }
    case 'dynamic-connectivity': {
      value.nodes=integer(2,8);
      const edges=Array.from({length:3},()=>{
        const a=integer(0,value.nodes-1);return[a,(a+integer(1,value.nodes-1))%value.nodes];
      });
      value.operations=[...edges.map(p=>['add',...p]),['query',0,value.nodes-1],
        ...edges.slice(0,2).map(p=>['remove',...p]),['query',0,value.nodes-1],['query',...edges[2]]];break;
    }
    case 'sparse-storage': {
      value.size=integer(2,6); value.vector=vector(value.size,-4,4);
      value.entries=Array.from({length:integer(4,12)},()=>[integer(0,value.size-1),integer(0,value.size-1),real(-4,4)]);break;
    }
    case 'interval-arithmetic': {
      const a=real(-5,2),b=real(-4,2);value.bounds=[a,a+real(.1,6),b,b+real(.1,6)];break;
    }
    case 'spatial-kd':
    case 'spatial-vp':
    case 'spatial-morton': {
      value.points=Array.from({length:integer(4,10)},xyz);
      if(id==='spatial-morton') {value.bounds=[-8,-8,-8,8,8,8];value.depth=integer(1,21);}
      else {value.target=xyz();value.radius=real(.25,8);value.k=integer(1,value.points.length);}
      break;
    }
    case 'spatial-packed':
    case 'spatial-lbvh':
    case 'spatial-dynamic':
    case 'spatial-rstar':
    case 'spatial-octree':
    case 'spatial-grid':
    case 'spatial-sweep': {
      const box=()=>{const lo=Array.from({length:3},()=>integer(-5,3));return [...lo,...lo.map(x=>x+integer(1,3))];};
      value.boxes=Array.from({length:integer(3,7)},box);
      if(id!=='spatial-sweep')value.query=box();
      if(!['spatial-packed','spatial-lbvh'].includes(id))value.move_first=box();
      break;
    }
    case 'spatial-interval': {
      value.intervals=Array.from({length:integer(3,8)},()=>{const lo=real(-5,3);return [lo,lo+real(.1,4)];});
      value.parameter=real(-4,5);const lo=real(-5,1);value.query=[lo,lo+real(.1,6)];break;
    }
    case 'spatial-events': {
      value.events=Array.from({length:integer(3,8)},()=>[real(0,10),real(-3,3)]);
      value.reschedule_id=integer(0,value.events.length-1);value.new_time=real(0,10);
      value.cancel_id=integer(0,value.events.length-1);value.cutoff=real(0,10);break;
    }
    case 'project-parametric-plate': {
      value.width_m=real(.45,1.8);value.height_m=real(.35,1.3);value.thickness_m=real(.015,.08);
      value.slot_count=integer(1,4);value.border_fraction=real(.1,.24);value.slot_width_fraction=real(.035,.075);break;
    }
    default: throw new Error(`缺少随机输入适配 / Missing random input adapter: ${id}`);
  }
  return value;
}
