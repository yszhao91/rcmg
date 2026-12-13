// 只拆读输入/原核回执并平移缩放显示坐标；不在 JS 重新计算任何算法结果。
export const spatialCases = new Set(['segments', 'transform', 'bezier', 'bvh']);
// 这些页面已由原回执显式提供点标记；显示窗口端点不能伪装成算法边界。
const explicitPointCases=new Set(['cubic-offset-fit','linear-domains','curve-linear-query']);
const blue = '#285ed0', green = '#148563', pink = '#bd3657';
function chunks(values, width) {
  return Array.from({ length: values.length / width }, (_, i) => values.slice(i * width, i * width + 3));
}
export function spatialData(id, input, output, viewFrame) {
  if (output?.scene) {
    const lines = [...(output.overlay_scene?.lines || []).map(line => ({...line,color:'#b5bdcc',dots:false})),
      ...output.scene.lines.map(line => ({ ...line, dots: !!line.points_only || !explicitPointCases.has(output.summary?.demo) && output.scene.triangles.length === 0 && line.points.length < 16 }))];
    const triangles = output.scene.triangles;
    const sourceLabels = output.scene.labels || [];
    if(sourceLabels.some(label=>typeof label.text!=='string' || label.text.length>80))throw new Error('Invalid display label');
    // 两个近邻交点仅显示曲线参数，完整双参数仍保留在原回执；文字不遮住交点。
    const labels = output.summary?.demo==='curve-linear-query'
      ? sourceLabels.filter(label=>label.text!=='t=0').map(label=>({...label,text:label.text.replace(/^curve (\S+) \/ line \S+$/,'t=$1')}))
      : sourceLabels;
    // 各步骤共用整个原回执的包围范围，不能逐步自动缩放而掩盖真实变化。
    const reference = (output.frames || []).flatMap(frame => [
      ...frame.scene.lines.flatMap(line => line.points), ...frame.scene.triangles.flat(),
      ...(frame.scene.labels || []).map(label => label.point)]);
    const fixed = displayFrame(input,viewFrame);
    const points = [...reference,...fixed, ...lines.flatMap(line => line.points), ...triangles.flat(), ...labels.map(label=>label.point)];
    if (!points.length || points.some(p => p.length !== 3 || p.some(x => !Number.isFinite(x)))) {
      throw new Error('Invalid Rust example scene');
    }
    if(labels.some(label=>typeof label.text!=='string' || label.text.length>80))throw new Error('Invalid display label');
    const framingPoints=output.scene.display_bounds;
    if(framingPoints&&(framingPoints.length!==2||framingPoints.some(p=>p.length!==3||p.some(x=>!Number.isFinite(x)))))throw new Error('Invalid display window');
    return { lines, triangles, framingPoints, triangleColors:output.scene.triangle_colors, labels, boxes: [], points, dimension: output.scene.dimension,frameKey:fixed.length?JSON.stringify(fixed):output.frames };
  }
  const lines = [], boxes = [];
  if (id === 'segments') {
    lines.push({ points: input.points.slice(0, 2), color: blue },
      { points: input.points.slice(2, 4), color: pink },
      { points: [output.slice(2, 5), output.slice(5, 8)], color: green });
  } else if (id === 'transform') {
    // 原 ABI 保留 XYZW；显示原 XYZ，绝不偷偷做透视除法。
    lines.push({ points: chunks(input.points, 4), color: blue },
      { points: chunks(output, 4), color: green });
  } else if (id === 'bezier') {
    lines.push({ points: chunks(input.controls, 3), color: blue },
      { points: chunks(output, 3), color: green, dots: false });
  } else if (id === 'bvh') {
    const count = output[0], hits = output.slice(4 + count * 9);
    if (!Number.isInteger(count) || count < 0 || output.length !== 4 + count * 9 + output[1]) {
      throw new Error('BVH 返回布局错误 / Invalid BVH receipt');
    }
    for (let i = 0; i < count; i++) {
      const node = output.slice(4 + i * 9, 4 + (i + 1) * 9);
      if (node[8] === -1) boxes.push({ points: [node.slice(0, 3), node.slice(3, 6)], color: '#a2afc5' });
    }
    for (let i = 0; i < input.bounds.length / 6; i++) {
      const box = input.bounds.slice(i * 6, (i + 1) * 6);
      boxes.push({ points: [box.slice(0, 3), box.slice(3, 6)], color: hits.includes(i) ? pink : blue });
    }
    boxes.push({ points: [input.query.slice(0, 3), input.query.slice(3, 6)], color: green });
  } else throw new Error('未知三维案例 / Unknown spatial case');
  const points = [...lines, ...boxes].flatMap(item => item.points);
  if (!points.length || points.some(p => p.length !== 3 || p.some(x => !Number.isFinite(x)))) {
    throw new Error('三维预览要求有限 XYZ / Preview requires finite XYZ');
  }
  return { lines, boxes, points };
}

// 显示参考框来自案例的明确视域合同，不构造/求解几何；保持动画的物理尺度和用户平移缩放。
function displayFrame(input,config) {
  if(!config)return [];
  const scale=config.scale_field?input[config.scale_field]:1;
  if(!Number.isFinite(scale)||scale<=0||config.bounds?.length!==2)throw new Error('Invalid display frame');
  const points=config.bounds.map(p=>p.map(x=>x*scale));
  if(points.some(p=>p.length!==3||p.some(x=>!Number.isFinite(x)))
    ||points[0].some((x,i)=>x>points[1][i]))throw new Error('Invalid display bounds');
  return points;
}

// 顶点数量不能变成函数实参数量；逐项遍历也避免flat/map复制大点集。
function maximumMagnitude(points){
  let maximum=0;
  for(const point of points)for(const value of point)maximum=Math.max(maximum,Math.abs(value));
  return maximum;
}
export function displayCoordinates(points,reference=points) {
  // 同次试验固定基点和比例；输入尺寸改变不能被逐帧归一化抵消。
  const origin=reference[0];
  let magnitude=1;
  let relative=reference.map(p=>p.map((x,i)=>x-origin[i]));
  if(relative.some(p=>p.some(x=>!Number.isFinite(x)))){
    magnitude=maximumMagnitude(reference);
    relative=reference.map(p=>p.map((x,i)=>x/magnitude-origin[i]/magnitude));
  }
  const span=maximumMagnitude(relative)||1;
  const position=point=>point.map((x,i)=>(magnitude===1?x-origin[i]:x/magnitude-origin[i]/magnitude)/span);
  // 只反向映射显示坐标，将鼠标取点交给原WASM Owner；不构造算法结果。
  position.inverse=point=>point.map((x,i)=>magnitude===1?x*span+origin[i]:(x*span+origin[i]/magnitude)*magnitude);
  if(points.some(p=>position(p).some(x=>!Number.isFinite(x))))throw new Error('显示范围超出当前视角，请重置视角 / Reset the view');
  return position;
}
