// 数值域/绘图窗口解释；点、Jet和完整界直接读原Owner回执。
export const nativeDomainGuides={'native-domain-mapping':{
 question:'已在原生域内的参数，为什么还要参与回绕算术？ / Native parameter precision',
 observe:'只画最后跨度0..5：横轴原生t、纵轴x(m)。灰为开放源，橙为当前源，蓝为真实求值点。大跨度域内直接保留t；周期终点单独标点，不用线段伪装连续。',
 experiment:'把t从4改到5，再切换周期回绕。f64选-10^16起点、f32选-10^8起点，域内值仍须保真。修改终控制点看蓝点移动；完整作者域与界在回执里，不是只剩图中的小窗口。'}};
export function nativeDomainFacts(s){if(s?.demo!=='native-domain-mapping')return null;return[
 {label:'实际 t / Native',value:s.actual_native_parameter},{label:'位置 x m',value:s.point_x_m},
 {label:'完整原生域 / Domain',value:s.source_domain.join(' → ')},{label:'完整界 / Bounds',value:s.window_bounds_m?'已提供 / Available':'未知 / Unknown'}];}
