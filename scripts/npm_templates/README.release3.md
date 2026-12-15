
## 0.4.0 的有向弧和约束草图

`ConstraintSketch.equalAnglePoints(ids, branchA, branchB, normal)` 使用六个点下标，每组三个依次为起点、顶点和终点。两组分支分别选 `cw`、`ccw`、`minor` 或 `reflex`。坐标以 m 计，法向无量纲。射线长度必须大于 1e-8 m。

`ConstraintSketch.curveLengthRelation(a,b,ratio,offset_m)` 使用两个参数曲线下标，设定 A 的长度等于 B 的长度乘正比例再加差值（m）。比例 1 且差值 0 表示等长。直段使用 `addCurveLine`，有向圆弧使用 `addCircularArc`。MCP 中对应 `EqualAnglePoints` 与 `CurveLengthRelation`。

`projectCircularArc`、`splitCircularArc` 和 `trimCircularArc` 读取 Float64Array 的 12 项。依次为圆心、起点、终点（m）、法向（无量纲）的 XYZ。方向由 clockwise 指定，原生参数为 [0,1]。投影结果依次为 t、XYZ、距离 m、位置码（0 起点、1 终点、2 内点、3 等距双端、4 圆轴）。裁剪保留两参数间的原方向，分割输出两个 12 项弧，方向沿用输入。非法弧或参数抛出异常。

`intersectCircularArcLine` 为 Float32Array 的 XY 投影入口。第二条线由两端 XY 定义，域码 0 线段、1 射线、2 无限线。结果首项为未解决区间数，其后每个交点给出弧参数、线参数、XY、横截 0 或切向 1 或重合 2。只要存在未解决区间，空候选就不能证明无交。

```js
import { ConstraintSketch } from '@PACKAGE@/node'
const s = new ConstraintSketch()
try {
  const a = s.addPoint(-1, 0, true)
  const b = s.addPoint(1, 0, true)
  const center = s.addPoint(0, 0, false)
  s.arcRadii(center, a, b)
  const height = s.arcSagitta(center, a, b, true, 0.5)
  const first = s.solve()
  try { if (!first.converged) throw Error('initial solve') } finally { first.free() }
  const report = s.editLengths(Uint32Array.of(height), Float32Array.of(1.25))
  try { console.log(report.converged, report.remainingDof, s.pointsM()) } finally { report.free() }
} finally { s.free() }
```

平面草图采用 f32，长度 m，角度 rad，比例无量纲。每图最多 128 点和 512 条约束（含非固定点的平面锁）。建立等半径关系后再添加弧尺寸。弦长使用 distance。lineCircleTangent 和 circleTangent 为支撑线与支撑圆关系。fork 独立保存当前分支，返回值也由调用方释放。完整求解失败不改点，编辑失败整批回滚。diagnostics 每行给出全局约束索引、区域、方程数及残差，pointRegions 返回点与区域索引对。局部报告只覆盖受影响区域。TypedArray 均为副本。
