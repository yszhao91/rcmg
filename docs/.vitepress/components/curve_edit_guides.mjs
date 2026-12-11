// 切分/截取的界面说明；所有数据仍来自Curve原回执。
const guide=(question,observe,experiment)=>({question,observe,experiment});
export const curveEditGuides={
  'cubic-offset-fit':guide('如何把偏移曲线变成可编辑Bezier？ / Editable offset curves',
    '灰为来源，橙为原库生成的三次Bezier，浅蓝为同Owner的均匀偏移采样参考。可打开控制多边形看实际四控制点；最多显示32个，完整数据在回执中。',
    '改变距离、形状和样点误差请求。容差更紧通常增加分段和Jet数；展开高级参数，将Jet预算改为4可查看原始拒绝，再恢复100000。样点误差不是连续证明，蓝色参考不是独立oracle。'),
  'curve-split':guide('一条曲线如何精确拆成两段？ / Split a curve',
    '灰为原曲线，蓝与橙为切分结果。左右分开只是绘图位移；新曲线的原世界m坐标和原生参数仍在回执中。圆/椭圆要两个切点，返回互补分支。',
    '拖动切分位置，或将绘图分开倍率归零核对重合。切换NURBS查看原生[2,5]域；大坐标预设检查小特征。样本误差不是连续认证。'),
  'curve-trim':guide('保留两个参数之间的曲线，会改变形状吗？ / Keep a subinterval',
    '灰色为完整原曲线，蓝色仅覆盖保留部分。两个参数按升序截取，不代表反向；B样条保原生节点，Bezier/弧段新域为[0,1]。',
    '调节起止参数、族或有理权重；查看真实新曲线及源参数映射。不是用显示折线假装截取，也不修改原曲线。'),
};
export function curveEditFacts(summary){
  if(summary?.demo==='cubic-offset-fit')return summary.accepted?[
    {label:'Bezier分段 / Pieces',value:summary.segments},{label:'控制点 / Controls',value:summary.control_points},
    {label:'Jet求值 / Evaluations',value:summary.evaluations},{label:'实测样点误差 m / Error',value:summary.max_sampled_error_m}]:[
    {label:'结果 / Result',value:'未生成 / Rejected'},{label:'原始原因 / Owner error',value:summary.owner_error}];
  if(['curve-split','curve-trim'].includes(summary?.demo))return [
    {label:'新曲线 / Parts',value:summary.parts.length},
    {label:'原生域 / Native domain',value:summary.source_domain.join(' → ')},
    {label:'采样误差 m / Sample error',value:summary.max_sample_error_m},
    {label:'原曲线 / Source',value:summary.source_unchanged?'未修改 / Unchanged':'已改变 / Changed'}];
  return null;
}
