// 从原计算回执提取显示摘要；不实现算法或改变求解状态。
import {curveFacts} from './curve_guides.mjs';
import {robotFacts} from './robot_guide.mjs';
import {normalFacts} from './normal_guide.mjs';
const names = {
  buffer_bytes:'缓冲字节 / Bytes',max_edges:'单格最多边数 / Max edges',
  selected_count:'选中瓦片 / Selected',visited:'已访问 / Visited',coarse_tiles:'粗级回退 / Coarse',complete:'覆盖完整 / Complete',unresolved_leaves:'叶片精度不足 / Unresolved',budget_limited:'预算受限 / Limited',
  cut_m3:'挖方 m³ / Cut',fill_m3:'填方 m³ / Fill',net_cut_m3:'净挖 m³ / Net cut',cells:'格元数 / Cells',
  normalized_residual:'归一残差 / Residual', residual:'残差 / Residual', error:'误差 / Error', iterations:'迭代次数 / Iterations',
  dof_status:'自由度状态 / DOF', termination:'终止原因 / Termination', region_count:'求解区域 / Regions',
  volume:'体积 / Volume', volume_m3:'体积 m³ / Volume', faces:'面 / Faces', solids:'实体 / Solids', shells:'壳 / Shells',
  vertices:'顶点 / Vertices', edges:'边 / Edges', area_m2:'面积 m² / Area', converged:'收敛 / Converged' };
Object.assign(names,{trapezoid:'梯形积分 / Trapezoid',simpson:'Simpson 积分',gauss5:'Gauss 5 积分',analytic:'解析积分 / Analytic',
  trapezoid_error:'梯形绝对误差 / Trapezoid error',simpson_error:'Simpson 绝对误差',gauss5_error:'Gauss 绝对误差',intervals:'分区数 / Intervals'});
Object.assign(names,{midpoint:'中点 / Midpoint',inside:'位于区间内 / Inside',midpoint_bits_hex:'f64位模式 / Bits',regions:'材料区域 / Regions',holes:'孔 / Holes',input_vertices:'输入点 / Input vertices',
  output_vertices:'结果点 / Output vertices',work_units:'工作数 / Work',operation:'操作 / Operation',fill_rule:'填充规则 / Fill rule'});
export function resultFacts(summary) {
  if(summary?.sign==='undetermined'&&Array.isArray(summary.normal))return normalFacts(summary);
  if(summary?.demo==='robot-position-ik')return robotFacts(summary);
  const edit=curveFacts(summary);if(edit)return edit;
  if(summary?.demo==='curve-differentiation')return [
    {label:'原生参数 / Parameter',value:summary.parameter},
    {label:'一阶导 / First',value:summary.first_m_per_parameter.map(x=>Number(x.toPrecision(6))).join(', ')},
    {label:'二阶导 / Second',value:summary.second_m_per_parameter2.map(x=>Number(x.toPrecision(6))).join(', ')},
    {label:'AD与Jet最大差 / Difference',value:summary.max_derivative_difference}];
  if(summary?.constraint==='CurveLength')return [
    {label:'求解 / Solve',value:summary.converged?'收敛 / Converged':'未收敛 / Not converged'},
    {label:'目标 m / Target',value:summary.target_length_m},
    {label:'实际端点距离 m / Actual',value:summary.actual_endpoint_distance_m},
    {label:'距离误差 m / Error',value:summary.endpoint_distance_error_m}];
  if(['topo-manifold-check','topo-winding-check'].includes(summary?.operation))return [
    {label:'所选检查 / Check',value:summary.operation==='topo-manifold-check'?'流形 / Manifold':'局部绕序 / Winding'},
    {label:'结果 / Result',value:summary.accepted?'通过 / Pass':'拒绝 / Rejected'},
    ...(summary.error?[{label:'原始拒绝 / Owner error',value:summary.error}]:[]),
    {label:'原顶点 / Vertices',value:summary.source.vertices_m.length},
    {label:'所选面 / Selected faces',value:summary.shell_faces.length}];
  if (!summary) return [];
  if(['sampled-integral','pi-estimate'].includes(summary.demo))return [
    {label:'原核结果 / Result',value:summary.status==='rejected'?'明确拒绝 / '+summary.error_reason:Number(summary.value.toPrecision(8))},
    {label:'输入样本 / Samples',value:summary.sample_count},
    ...(summary.demo==='sampled-integral'?[{label:'已计算函数值 / Function values',value:summary.evaluations}]:[]),
    ...(summary.status==='rejected'?[]:[{label:'与解析参考的差（非证书） / Difference',value:Number(summary.absolute_difference.toPrecision(5))}])];
  if(summary.demo==='fixed-quadrature')return [
    ...summary.rules.map(r=>({label:({trapezoid:'梯形 / Trapezoid',simpson:'Simpson',gauss5:'五点 Gauss'})[r.method],value:r.status==='rejected'?'明确拒绝 / '+r.error_reason:`${Number(r.value.toPrecision(8))} (${r.evaluations} 次求值)`})),
    {label:'解析参考（非误差证书） / Analytic',value:Number(summary.analytic.toPrecision(8))},
    {label:'预算 / Budget',value:'对每种规则分别计数 / Per rule'}];
  if(['polyline-turns','mesh-displacement'].includes(summary.demo))return [
    {label:'原核状态 / Status',value:summary.status==='rejected'?'明确拒绝 / Rejected':'已位移 / Displaced'},
    ...(summary.error_reason?[{label:'原因 / Reason',value:summary.error_reason}]:[
      {label:'位移基值 m / Displacement',value:summary.distance_m},
      {label:'保留顶点数 / Vertices',value:(summary.result_points_m||summary.result_vertices_m).length},
      ...(summary.demo==='polyline-turns'?[{label:'转角权重（非曲率） / Gain',value:summary.turn_gain}]:[])]),
    {label:'作者及索引 / Original author',value:summary.source_unchanged?'未改写 / Unchanged':'已改变 / Changed'}];
  if(summary.demo==='sample-displacement')return [
      {label:'原核状态 / Status',value:summary.status==='rejected'?'明确拒绝 / Rejected':'已位移 / Displaced'},
      ...(summary.error_reason?[{label:'原因 / Reason',value:summary.error_reason}]:[{label:'保留点数 / Points',value:summary.output_points}]),
      {label:'原作者未改变 / Source unchanged',value:summary.source_unchanged?'是 / Yes':'否 / No'}];
    if(summary.demo==='curve-offset')return [
    {label:'原核状态 / Status',value:summary.status==='rejected'?'明确拒绝 / Rejected':'已采样 / Sampled'},
    ...(summary.error_reason?[{label:'原因 / Reason',value:summary.error_reason}]:[
      {label:'输出点数 / Points',value:summary.output_points},{label:'累计求值 / Evaluations',value:summary.evaluations},
      {label:'实测样点弦差 m / Sample deviation',value:summary.max_sampled_deviation_m===null?'固定点数，无误差估计':Number(summary.max_sampled_deviation_m.toPrecision(5))}]),
    {label:'灰线来源 / Source',value:summary.source_preview==='source_curve'?'原曲线采样':'仅作者控制多边形（域分辨率受限）'}];
  if(summary.demo==='polyline-fillet')return [
    {label:'原核状态 / Status',value:summary.status==='rejected'?'明确拒绝 / '+summary.error_reason:summary.output_points===0?'合法空结果 / Empty':'已圆整 / Rounded'},
    {label:'输出点数 / Points',value:`${summary.output_points}/${summary.max_output_points}`},
    {label:'半径 m / Radius',value:summary.radius_m},{label:'弦高 m / Chord tolerance',value:summary.chord_tolerance_m}];
  const precise=value=>Number(value.toPrecision(6));
  if(summary.constraint==='ChordSagitta'&&summary.arc){
    const arc=summary.arc,locations={Interior:'弧内',Start:'起点',End:'终点',BothEndpoints:'两端等距',Axis:'整弧等距'};
    return [{label:'半径 m / Radius',value:precise(arc.radius_m)},{label:'最近点 / Location',value:locations[arc.location]},
      {label:'原生参数 / Parameter',value:precise(arc.parameter)},{label:'距离 m / Distance',value:precise(arc.distance_m)},
      {label:'剩余自由度 / DOF',value:summary.parameter_dof.remaining}];
  }
  if(summary.demo?.startsWith('civil-'))return [
    ...(summary.demo==='civil-portal'?[
      {label:'洞孔数 / Bores',value:summary.bore_centers_m.length},
      ...(summary.compound?[
        {label:'肩弧半径 m / Shoulder',value:precise(summary.compound.shoulder_radius_m)},
        {label:'顶弧半径 m / Crown',value:precise(summary.compound.crown_radius_m)},
        {label:'拱顶退距 m / Setback',value:precise(summary.compound.toe_m-summary.compound.crown_z_m)}
      ]:[{label:'内拱半径 m / Radius',value:precise(summary.radius_m)}]),
      {label:'拱顶净高 m / Clearance',value:precise(summary.clear_height_m)},
      {label:'开口面积 m² / Opening',value:precise(summary.opening_m2)}]:summary.demo==='civil-railway'?[
        {label:'墩顶标高 m',value:precise(summary.height_m)},
        {label:'正面弧半径 m',value:precise(summary.front_radius_m)},
        {label:'侧面弧半径 m',value:precise(summary.side_radius_m)},
        {label:'垫石外角至帽缘 m',value:precise(summary.pad_edge_clearance_m)}]:[
      {label:'盖梁宽度 m / Cap width',value:precise(summary.cap_width_m)},
      {label:'盖梁顶标高 m / Cap top',value:precise(summary.cap_top_m)},
      ...(summary.arch?[{label:'主拱矢高 m / Rise',value:precise(summary.arch.rise_m)},{label:'拱肋半径 m / Radius',value:precise(summary.arch.radius_m)}]:[]),
      ...(summary.span_count?[{label:'支点数 / Supports',value:summary.support_count},
        {label:'总跨长 m / Span length',value:precise(summary.length_m)}]:[])]),
    {label:'截面剩余自由度 / DOF',value:summary.section.remaining_dof},
    {label:'构件数 / Parts',value:summary.components},
    {label:'构件总体积 m³ / Volume',value:precise(summary.volume_m3)}];
  if(summary.demo==='boolean-flange')return [
    ...(summary.slot?[{label:'槽总长 m / Overall length',value:precise(summary.slot.length_m)},
      {label:'槽草图剩余自由度 / DOF',value:summary.slot.remaining_dof},
      ...(summary.slot.face_references?[{label:'已追踪槽边 / Traced edges',
        value:Object.values(summary.slot.face_references).filter(r=>r.result_faces.length).length+' / '+summary.slot.edges.length}]:[])]:[]),
    {label:'刀具实体 / Tools',value:summary.tool_solids},{label:'结果实体 / Solids',value:summary.final.solids},
    {label:'原生面 / Faces',value:summary.final.faces},{label:'圆柱面 / Cylinders',value:summary.final.cylindrical_faces},
    {label:'体积 m³ / Volume',value:precise(summary.final.volume_m3)}];
  if(summary.demo==='boolean-housing')return [
    {label:'底孔 / Floor holes',value:summary.floor_holes},{label:'原生面 / Faces',value:summary.final.faces},
    {label:'实际体积 m³ / Volume',value:precise(summary.final.volume_m3)},{label:'积分与解析差 m³ / Difference',value:precise(summary.final.volume_error_m3)},
    {label:'请求容差 m / Tolerance',value:precise(summary.geometric_tolerance_m)},{label:'顶点f32间距 m / Spacing',value:precise(summary.f32_vertex_spacing_m)}];
  if(summary.demo==='boolean-copy-array')return [
    {label:'实际复制数 / Copies',value:summary.copy_count},{label:'圆柱内壁面 / Cylindrical faces',value:summary.final.cylindrical_faces},
    {label:'体积 m³ / Volume',value:precise(summary.final.volume_m3)},{label:'积分与解析差 m³ / Difference',value:precise(summary.final.volume_error_m3)}];
  if(summary.demo==='boolean-precision')return [
    {label:'作者 → 存储间隙 m / Gap',value:`${precise(summary.authored_gap_m)} → ${precise(summary.stored_gap_m)}`},
    {label:'局部 f32 间距 m / Spacing',value:precise(summary.f32_spacing_m)},
    {label:'结果实体 / Solids',value:summary.final.solids||'空集 / Empty'},
    {label:'体积 m³ / Volume',value:precise(summary.final.volume_m3)}];
  if(summary.scope?.startsWith('dimensionless; f64 output')||summary.scope?.startsWith('explicit Owner rejection'))return [
    {label:'采样结果 / Sampling',value:summary.status==='rejected'?'拒绝 / '+summary.error:'已返回原点值 / Returned'},
    {label:'显示点数 / Count',value:summary.count},{label:'起始序号 / Index',value:summary.start_index},
    ...(summary.set_size?[{label:'点集总数 / Total',value:summary.set_size}]:[])];
  if(summary.inputs?.source_count)return [
    {label:'结果 / Result',value:summary.status==='rejected'?'拒绝 / '+summary.error:'局部候选 / Local candidate'},
    ...(summary.status==='rejected'?[]:[
    {label:'采样ID RMS m / Authored pairs',value:`${Number(summary.initial_known_pair_rms_m.toPrecision(5))} → ${Number(summary.known_pair_rms_m.toPrecision(5))}`},
    {label:'停止原因 / Termination',value:summary.termination},
    ...(summary.mean_response===undefined?[{label:'对应 RMS m / Correspondence RMS',value:Number(summary.rms_m.toPrecision(5))}]:[{label:'平均响应 / Mean response',value:Number(summary.mean_response.toPrecision(5))}]),
    {label:'迭代次数 / Iterations',value:summary.iterations},
    {label:'覆盖点数 / Covered points',value:`${summary.matched_points}/${summary.source_points}`}])];
  if(Number.isInteger(summary.steps)&&Array.isArray(summary.positions_m))return [
    {label:'累计步数 / Steps',value:summary.steps},
    {label:'最终位置 m / Position',value:summary.positions_m.at(-1).map(x=>Number(x.toPrecision(5))).join(', ')}];
  if(typeof summary.analytic_within_tolerance==='boolean'&&['sphere','aabb'].includes(summary.shapes?.kind)){
    const state={separated:'分离 / Separated',within_tolerance:'容差内 / Within tolerance',unresolved:'尚未判定 / Unresolved'};
    const reason={IterationLimit:'预算耗尽 / Budget exhausted',Stalled:'数值停滞 / Stalled',NumericRange:'数值域未决 / Numeric range'};
    return [{label:'接近状态 / Proximity',value:state[summary.status]},
      {label:'解析间隙 m / Analytic gap',value:Number(summary.analytic_gap_m.toPrecision(6))},
      {label:'支撑查询次数 / Support queries',value:summary.iterations},
      ...(summary.stop_reason?[{label:'未决原因 / Stop reason',value:reason[summary.stop_reason]}]:[])];
  }
  if(summary.precision==='native f64' && summary.f32_comparison)return [
    {label:'曲线族 / Curve',value:summary.family},
    {label:'尺寸 m / Size',value:summary.scale_m},
    {label:'原生参数 / Parameter',value:summary.parameter},
    {label:'f32 结构 / Structure',value:summary.f32_comparison.valid?'有效 / Valid':'窄化退化 / Degenerate'},
    {label:'窄化坐标差 m / Difference',value:summary.f32_comparison.point_difference_m?.join(', ') || '—'}];
  if(summary.parameter_dof)return [
    {label:'剩余自由度 / DOF',value:summary.parameter_dof.remaining},
    {label:'迭代次数 / Iterations',value:summary.iterations},
    {label:'残差 / Residual',value:Number(summary.normalized_residual.toPrecision(5))}];
  const source = summary.final || (Array.isArray(summary.steps)?summary.steps.at(-1):null) || summary;
  const items = Object.keys(names).filter(key => source[key] !== undefined && typeof source[key] !== 'object')
    .map(key => ({ label:names[key], value:typeof source[key] === 'number' ? Number(source[key].toPrecision(6)) : String(source[key]) }));
  for(const [key,label] of Object.entries({initial_overlap:'初始命中 ID / Initial hits',after_move:'移动后 ID / After move',after_remove_last:'删除后 ID / After removal'})) {
    if(Array.isArray(summary[key]) && summary[key].every(value=>Number.isInteger(value))) items.push({label,value:summary[key].length?summary[key].slice(0,12).join(', '):'∅'});
  }
  return items.slice(0,8);
}
