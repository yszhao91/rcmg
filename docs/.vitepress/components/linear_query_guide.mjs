// 只解释Owner回执；不参与求交计算。
export const linearQueryGuides={
 'linear-domains':{question:'线段、射线和无限线，交集有什么区别？',observe:'蓝色和灰色是两条来源；橙色显示交点或连续重叠。无限方向用箭头提示，画布只截取显示窗口，计算仍使用原无限域。',experiment:'先切换唯一交点、整线重合与反向射线，再改变方向、原点和两个参数域。没有有限边界的整线重合不能被误读为空交集。'},
 'curve-linear-query':{question:'直线改成射线后，哪些交点还在？',observe:'蓝色只有一条原曲线；灰色是查询线，橙色保留原曲线参数与直线原两点参数。非线性搜索仍明确显示未全部确认。',experiment:'调整直线高度，再切换整线、射线、线段。分别看两处横交、相切、移出曲线与微小尺度；不会把空候选说成无交证明。'}
};
export function linearQueryFacts(s){if(!['linear-domains','curve-linear-query'].includes(s?.demo))return null;return[
 s.demo==='linear-domains'?{label:'关系 / Relation',value:({point:'一个交点',overlap:'连续重叠',disjoint:'不相交'})[s.relation]}:{label:'候选交点 / Points',value:s.intersections.length},
 {label:'状态 / Status',value:s.storage_unresolved?'关系已确认；存储精度不足':s.complete_relation?'线性集合已确认':s.complete_within_tolerance?'误差内覆盖':'未全部确认'},
 {label:'请求误差 m',value:s.tolerance_m},
 {label:'显示尺度 m/单位',value:s.display_scale_m}
];}
