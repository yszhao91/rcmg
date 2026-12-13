## 0.2 区域、点集和对偶 / Regions, point sets and duality

除原七个函数外，0.2显式支持`polygonBoolean/polygonOffset/polylineStroke`、
`DelaunayGraph`原身份编辑/查询，以及同源Voronoi与凹/孔域裁剪。
类和枚举也是出站合同，不是额外算法计数。以下代码放在上文浏览器`await init()`之后；
Node使用根导入时已同步初始化，不调用浏览器init。

```ts
import * as rcmg from '@PACKAGE@'; // Node；浏览器改为上文 /web 初始化
const options = new rcmg.DelaunayOptions();
const graph = new rcmg.DelaunayGraph(new Float64Array([0,0, 2,0, 0,2]),
  new BigUint64Array([10n,20n,30n]), options);
options.free();
graph.insert(18446744073709551615n, 0.5, 0.5).free();
const dual = graph.voronoi(1024*1024);
const primal = dual.takePrimal(); // 原图仅转移一次
console.log(primal.sourceIds, dual.edgeKinds, dual.zeroLengths);
primal.free(); dual.free(); graph.free();

const offset = new rcmg.PlanarOffsetOptions(1e-9);
offset.join = rcmg.PlanarJoin.Miter;
const result = rcmg.polygonOffset(new Float64Array([0,0, 10,0, 10,6, 0,6]),
  new Uint32Array([4]), -1, offset);
const material = result.takeMaterial(), normalized = result.takeNormalizedInput();
console.log(material.estimatedAreaM2, result.generatedSourceKinds); // 面积约32m²
material.free(); normalized.free(); result.free(); offset.free();
```

坐标为m，数量/字节/工作预算分开；`bigint/BigUint64Array`不经Number传原身份。
getter复制，副本在free后有效；`take*`只转移一次，关系索号不能跨图/修订编辑。
共圆零长、射线与整线分别表达。坐标估计/区间包围与精确判号不同，
有限裁剪的构造包围须满足显式材料容差。圆连接弦高也与焊接容差分开。
完整合同与可改参数/种子/复制代码的独立演示在[使用说明](https://yszhao91.github.io/rcmg/docs/WEB_AND_RUST_USAGE.html)。

**English.** Release0.2 adds formal material Booleans/offsets/strokes, editable Delaunay ownership
and the same-graph Voronoi dual with finite concave/holed clipping. ESM/CJS Node entry points
forward identical class/function instances; Web initialization remains asynchronous. Identity uses
bigint, getters copy, and `take*` transfers once. Coordinates use metres; counts, packed bytes,
work and geometric tolerances are separate budgets. Checked signs do not imply exact algebraic
coordinates. This surface does not expose every Rust crate or imply industrial/all-input maturity.
