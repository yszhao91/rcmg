// 两个独立证书实验；只解释原三态，不用渲染点生成几何结论。
export const curveCertificateGuides={
 'curve-coincidence-proof':{
  question:'世界点看起来重合，两个区间就一定相同吗？ / Interval identity',
  observe:'蓝/橙为两条来源的native区间，橙色分开仅为显示。原表示相同或精确反向Line可获证书；未知不代表不重合。舍入别名情形中世界点可同，原参数仍不满足精确对应。',
  experiment:'改变A/B范围，或把显示间距归零。反向Line的对应参数须精确互补，普通舍入的1-u不一定满足；别名情形把A起点改0，可观察证书变化。不同NURBS可在高级区将B弯曲倍率改1。'},
 'curve-planar-degeneracy':{
  question:'整个XY区间有多小，能只看两个端点吗？ / Complete XY interval',
  observe:'灰为完整来源、橙为选中区间，蓝为容差长度标尺。结果分已证退化、已证非退化、未认证。XY投影恒定并不表示三维长度为0；闭合Bezier端点同也不能推断整段为常量。',
  experiment:'改变范围、尺度和容差比例。Line可证明真假，Bezier/NURBS界太宽时保未知；显式弧端点平台沿原表示策略。数值范围未获证书不能改成无曲线，采样只是显示。'},
};
export function curveCertificateFacts(s){
 if(s?.demo==='curve-coincidence-proof')return [{label:'完整区间 / Interval',value:s.certificate===true?'已证同一 / Certified same':s.certificate===false?'已证不同 / Different':'未认证 / Unresolved'},
  {label:'A native',value:s.source_range.join(' → ')},{label:'B native',value:s.other_range.join(' → ')},{label:'两端采样重合 / Endpoint alias',value:s.sampled_endpoints_alias?'是（非证明） / Yes':'否 / No'}];
 if(s?.demo==='curve-planar-degeneracy')return [{label:'完整XY区间 / XY interval',value:s.certificate===true?'已证退化 / Degenerate':s.certificate===false?'已证非退化 / Nondegenerate':'未认证 / Unresolved'},
  {label:'原native范围 / Range',value:s.source_range.join(' → ')},{label:'绝对容差 m / Tolerance',value:s.tolerance_m}];
 return null;
}
