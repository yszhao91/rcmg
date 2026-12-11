// 方向角AD的单位和数值尺度说明；只读取原Owner回执。
const guide=(question,observe,experiment)=>({question,observe,experiment});
export const angleADGuides={
  'atan2-differentiation':guide('相同方向，尺度变化会不会算错导数？ / Scale-safe angle derivatives',
    '蓝线仅显示归一化方向；结果保世界m坐标与原始Jacobian/Hessian。parameters对无量纲系数求导，world对实际世界坐标求导，两者的单位和数值不能混比。',
    '改变X/Y、10的指数和阶数。共同正缩放不应改变方向或参数导数；世界导数随尺度变化。将X/Y都设为0可看原Owner拒绝，再恢复1。极端尺度是数值压力测试，不是现实场景尺寸。'),
};
export function angleADFacts(summary){
  if(summary?.demo==='atan2-differentiation')return summary.accepted?[{label:'方向角 rad / Angle',value:summary.angle_rad},{label:'∂θ/∂y ('+summary.gradient_units+')',value:summary.gradient_yx[0]},{label:'∂θ/∂x ('+summary.gradient_units+')',value:summary.gradient_yx[1]},...(summary.second_order?[{label:'∂²θ/∂y² ('+summary.hessian_units+')',value:summary.hessian_yx[0][0]},{label:'∂²θ/∂x² ('+summary.hessian_units+')',value:summary.hessian_yx[1][1]}]:[])]:[{label:'结果 / Result',value:'未生成 / Rejected'},{label:'原始原因 / Owner error',value:summary.owner_error}];
  return null;
}
