// 解释原生自交报告；没有浏览器端几何内核。
export const selfQueryGuides={
 'planar-self-query':{
  question:'同一条曲线，哪里走到了同一个位置？ / One location, two parameters',
  observe:'蓝色只有一条曲线。橙点标出两次经过同一位置的参数；可打开控制线查看回折原因。单调情形有原Owner证明，其它情形即使没有橙点也保留未确认范围。',
  experiment:'先拖动末端X，再改变回折控点X。比较回折自交、单调证明、首尾闭合和不同Z的XY投影；高级参数能改真实尺度、误差和方向，换一组输入可以按种子重放。'
 }
};
export function selfQueryFacts(s){if(s?.demo!=='planar-self-query')return null;return[
 {label:'状态 / Status',value:s.complete_within_tolerance?'单调证明：无自交':'未全部确认'},
 {label:'自交候选 / Candidates',value:s.intersections.length},
 {label:'请求误差 m / Tolerance',value:s.tolerance_m},
 {label:'显示尺度 m/单位 / Display scale',value:s.display_scale_m}
];}
