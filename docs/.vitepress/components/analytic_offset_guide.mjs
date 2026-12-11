// 只展示原Curve返回的解析类型、符号和拒绝；不在页面实现几何计算。
export const analyticOffsetGuides={
 'analytic-line-offset':{question:'偏移以后为什么还是一条可编辑的直线？ / Preserve the line',observe:'灰色是原Line，橙色是同类型结果，蓝点给出支持线侧向距离。反向原线后，同一正距离会落到另一侧。拾取点可以在端点以外；距离不会被钳到端点。',experiment:'修改距离、方向和原线角度，再切换小尺度f32/大尺度f64。计算与原始坐标用m；画布1单位明确等于scale_m米，显示缩放不参与算法。'},
 'analytic-circular-offset':{question:'同一个正偏移，何时向内、何时向外？ / Directed circular offset',observe:'圆/圆弧保留原解析类型和参数域。正值沿Z×T左侧；顺逆方向和normal决定内外。半径降到0或以下明确拒绝，不输出反转圆或假成功。',experiment:'先切圆向内/向外，再比较顺逆时针弧。改变距离、弧端角和法向；蓝点读支持圆的径向距离，不是有限弧最近点证明。画布1单位=scale_m米，回执保真实m。'}
};
export function analyticOffsetFacts(s){if(!['analytic-line-offset','analytic-circular-offset'].includes(s?.demo))return null;return[
 {label:'结果 / Result',value:s.status==='offset'?({line:'直线 / Line',circle:'圆 / Circle',arc:'圆弧 / Arc'}[s.result_kind]||s.result_kind):s.error==='InvalidDomain'&&s.demo==='analytic-circular-offset'?'半径消失，未创建 / Collapsed':s.error},{label:'左向距离 m / Left offset',value:s.distance_m},
 {label:'拾取距离 m / Probe',value:s.picked_signed_distance_m},{label:'显示尺度 m/单位 / m per unit',value:s.display_scale_m}];}
