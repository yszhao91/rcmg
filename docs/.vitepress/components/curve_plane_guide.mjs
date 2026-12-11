// 独立问题说明，结果直接读Owner回执，不在JS求交。
export const planeGuides={'curve-plane-search':{
 question:'两端在平面同侧，中间仍能穿过吗？ / Curve–plane crossings',
 observe:'灰为曲线，蓝为平面截线，橙为残差复验候选，红为未解决参数域。完整指保守排除或几何容差内覆盖，不是根数/重根阶/重合拓扑证明。',
 experiment:'改变平面高度观察两点→相切→无交。把区域预算降到1，再恢复4096；高级区可撤去保守界或提高原生参数阈值，未知域必须保留。NURBS的native域为[2,5]。'}};
export function planeFacts(s){if(s?.demo!=='curve-plane-search')return null;return[
 {label:'覆盖 / Coverage',value:s.complete_within_tolerance?'已完成 / Complete':'未完成 / Unresolved'},
 {label:'候选 / Candidates',value:s.candidate_count},{label:'未知域 / Regions',value:s.unresolved_count},
 {label:'访问 / Visited',value:s.visited_regions},{label:'原生域 / Native domain',value:s.source_domain.join(' → ')}];}
