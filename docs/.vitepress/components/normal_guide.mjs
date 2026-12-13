// 同一PCA输出的阅读说明；正负号不冒充朝向证书。
export const normalGuide={
 question:'点集倾斜后，PCA法线是否仍垂直于它？ / Point-cloud PCA normal',
 observe:'蓝线是五个实际样本的外边界，绿线是原PCA返回的单位法线，显示长度1m。平面为z=slope_x·x+slope_y·y；坡度是无量纲m/m。法线正负都合法。',
 experiment:'拖动X/Y坡度，观察法线与点集一起变化。原始回执保留真实法线XYZ；必要时点击适配画面。这是五个共面样本的局部法线，不宣称噪声云、邻域搜索或全点云一致朝向。'
};
export function normalFacts(summary){return [
 {label:'法线 XYZ / Unit normal',value:summary.normal.map(x=>Number(x.toPrecision(5))).join(', ')},
 {label:'方向合同 / Orientation',value:'正负未定 / Sign undetermined'}
];}
