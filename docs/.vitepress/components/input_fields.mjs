// 仅编辑作者输入与解释参数，不在页面复制数学/几何内核。
import {inputControls,conditionalParameter} from './lab_controls.mjs';
const labels={
  min_m:'瓦片最小 XZ（m）',max_m:'瓦片最大 XZ（m）',side:'每轴索引格数',rings_m:'有向边界环（m）',queries_m:'查询点 XZ（m）',
  axes_m:'赤道和极半径（m）',longitude_rad:'东经（rad）',latitude_rad:'北纬（rad）',eye_height_m:'相机椭球高（m）',level:'根级别',heights_m:'地形高度范围（m）',errors_m:'各层几何误差（m）',missing:'未就绪节点',max_visited:'访问节点上限',max_requests:'请求上限',opaque_radius_m:'不透明内球半径（m）',relative_clip_columns:'相机相对裁剪矩阵（列）',max_error_pixels:'允许误差（px）',height_pixels:'画面高度（px）',fov_rad:'垂直视角（rad）',
  x_m:'列坐标 X（m）',z_m:'行坐标 Z（m）',existing_m:'原地面高程（m，X 最快）',design_m:'设计高程（m，X 最快）',
  vertices_m:'原顶点（m）',faces:'有向面环（原顶点索引）',turn_gain:'转角权重（无量纲）',normal_policy:'法向策略',positions_m:'原采样点行（m）',displacements_m:'逐点位移向量（m）',factor:'位移倍率（无量纲）',control_points_m:'原控制点（m）',native_domain:'原生参数域（非长度单位）',reference_direction:'参考方向（无量纲）',with_hole:'保留内孔',branch:'增加第三条支边（拒绝合并）',bend_ratio:'中点偏离比例',max_entries:'最大快照记录数',max_depth:'最大细分深度',max_evaluations:'最大函数求值次数',shift_x:'X维数字移位（u32）',shift_y:'Y维数字移位（u32）',bounds:'区间端点（下界、上界）',width_m:'宽度（m）',height_m:'高度（m）',thickness_m:'厚度（m）',target_width_m:'目标宽度（m）',target_height_m:'目标高度（m）',points:'点坐标',rings:'多边形轮廓',a_m:'轮廓 A（m）',b_m:'轮廓 B（m）',paths_m:'路径坐标（m）',
 lengths_m:'连杆长度（m）',initial_angles_rad:'关节初值（rad）',target:'查询点',radius:'半径',matrix:'矩阵',rhs:'目标向量',a:'输入 A',b:'输入 B',segments_m:'线段（m）',points_m:'点坐标（m）',
 coefficients:'多项式系数',control_points:'控制点',degree:'次数',samples:'采样数',count:'数量',k:'近邻数',
 min:'下界',max:'上界',seed:'随机种子',distance_m:'偏移距离（m）',scale:'尺度',scale_m:'尺寸（m）'};
export const shortLabel=text=>String(text).split(' / ')[0];
export const fieldLabel=key=>labels[key]||String(key).replaceAll('_',' ');
export const advancedKey=key=>/^expected_|budget|toleranc|epsilon|max_work|max_.*(vertices|records|iterations)|iterations|tolerances/.test(key);
export const advancedControl=control=>control.advanced??advancedKey(control.key);
export function parameterControls(experiment,input){
 const id=experiment.entry?.runtime?.case_id||experiment.id;
 const explicit=inputControls(experiment,input),known=new Set(explicit.map(c=>c.key));
 for(const [key,value] of Object.entries(input)){
  if(known.has(key)||conditionalParameter(experiment,key)||value===null||typeof value==='object')continue;
  if(id.startsWith('curve-offset-')&&((input.sampling==='uniform'&&['chord_tolerance_m','initial_segments','max_depth'].includes(key))||(input.sampling==='adaptive'&&key==='sample_points')))continue;
  if(id==='polygon-offset'&&['cap','miter_limit','arc_tolerance_m','fill_rule'].includes(key))continue;
  if(['parametric-native','curve-differentiation','curve-split','curve-trim'].includes(id)&&key==='weight')continue;
  if(id==='curve-coincidence-proof'&&key==='second_bend'&&input.kind!=='different-nurbs')continue;
  if(id==='cubic-offset-fit'&&((input.family==='circle'&&key==='shape_ratio')||key==='weight'))continue;
  if(id==='curve-trim'&&key==='display_separation')continue;
  if(id==='curve-split'&&key==='second_fraction'&&!['circle','ellipse'].includes(input.family))continue;
  const options=[...new Set(Object.values(experiment.presets).map(p=>p[key]).filter(v=>typeof v==='string'))];
  explicit.push({key,label:fieldLabel(key),type:typeof value==='number'?'number':typeof value==='boolean'?'checkbox':options.length>1?'select':'text',options});
 }
 return explicit;
}
export function sliderBounds(control,value){
 if(typeof value!=='number'||!Number.isFinite(value)||advancedControl(control)||!Number.isFinite(control.min)||!Number.isFinite(control.max))return null;
 const min=control.min,max=control.max;
 const step=control.step||((max-min)/100);
 return {min:Math.min(min,value),max:Math.max(max,value),step};
}
export function replaceField(input,path,value,experiment){
 const copy=structuredClone(input);let node=copy;
 for(const key of path.slice(0,-1))node=node[key];
 node[path.at(-1)]=value;
 // 仅在手动切换大小弧时同步合法的互补扫角。直接提交 JSON 仍由原核拒绝非法组合。
 const id=experiment?.entry?.runtime?.case_id||experiment?.id;
 if((id==='civil-viaduct'||id==='civil-pier')&&path.length===1&&path[0]==='pier_type'){
  if(value==='hammerhead'){copy.shaft_flat_m??=1.6;copy.flare_m??=1.08;}
  else {delete copy.shaft_flat_m;delete copy.flare_m;}
 }
 if(id==='civil-portal'&&path.length===1&&path[0]==='portal_type'){
  if(['oblique','three_center'].includes(value))copy.shoulder_ratio??=.48;
  else delete copy.shoulder_ratio;
  if(value==='oblique')copy.cut_slope??=.62;
  else delete copy.cut_slope;
 }
 if(id==='civil-viaduct'&&path[0]==='bridge_type'){
  if(['through_arch','truss'].includes(value))copy.rise_ratio??=.24;
  else delete copy.rise_ratio;
 }
 if(id?.startsWith('constraint-arc-') && path.length===1 && path[0]==='branch'
   && ((value==='minor'&&copy.angle>Math.PI)||(value==='reflex'&&copy.angle<Math.PI))){
  copy.angle=Math.min(6.1,Math.max(.15,2*Math.PI-copy.angle));
 }
 return copy;
}
export function inputChanges(before,after,path=[],rows=[]){
 if(Object.is(before,after))return rows;
 if(before&&after&&typeof before==='object'&&typeof after==='object'){
  for(const key of new Set([...Object.keys(before),...Object.keys(after)]))inputChanges(before[key],after[key],[...path,key],rows);
 }else rows.push({path:path.join('.'),label:path.length===1?fieldLabel(path[0]):path.join(' / '),before,after});
 return rows;
}
