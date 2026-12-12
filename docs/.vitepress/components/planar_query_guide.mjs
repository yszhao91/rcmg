// 只解释原Curve回执，不在展示层计算相交。
export const planarQueryGuides={
 'planar-line-query':{question:'两条线段到底相交、重叠，还是精度不足？ / Segment relation',observe:'蓝线和灰线是原生f32来源，橙点来自同一RCMG查询。重叠会显示两个边界点并保留未确认范围，不能把它说成两个离散交点。',experiment:'改变角度和中心位置，再比较微小线段、浅角度、端点接触与精度不足。高级参数可改尺寸、容差和原Z；这里计算XY投影，不代表三维空间相交。'},
 'planar-bezier-query':{question:'一条贝塞尔曲线和直线，怎样出现三个交点？ / Multiple curve crossings',observe:'蓝色是一条原生三次Bezier，灰线是竖直查询线段，橙点保留原参数。这个分段候选入口尚无全域覆盖证明，即使没有橙点也不能断言无交。',experiment:'先比较单交点与三交点，再调整弯曲和查询线X。灰线移出曲线后仍明确显示部分结果。计算用m；画布每单位等于显示尺度米，换一组输入会改变真实尺度。'}
};
export function planarQueryFacts(s){if(!['planar-line-query','planar-bezier-query'].includes(s?.demo))return null;return[
 {label:'状态 / Status',value:s.complete_within_tolerance?'误差内已覆盖':'未全部确认'},
 {label:'返回点 / Returned points',value:s.intersections.length},
 {label:'请求误差 m / Tolerance',value:s.tolerance_m},
 {label:'显示尺度 m/单位 / Display scale',value:s.display_scale_m}
];}
