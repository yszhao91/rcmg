// 输入适配与预设；几何有效性、求解和证书由原 Rust/WASM 接口判定。
export const segmentPresets = {
  parallel: { label: "平行", points: [[0, 0, 0], [4, 0, 0], [1, 2, 0], [3, 2, 0]] },
  crossing: { label: "相交", points: [[-2, 0, 0], [2, 0, 0], [0, -2, 0], [0, 2, 0]] },
  skew: { label: "异面", points: [[-2, 0, 0], [2, 0, 0], [0, -2, 2], [0, 2, 2]] },
  point: { label: "点退化", points: [[1, 2, 0], [1, 2, 0], [-2, 0, 0], [2, 0, 0]] },
};
export const defaultTolerance = [1e-6, 1e-12, 1e-8, 1e-10];
export const polygonPresets = {
  convex: { label: "凸多边形", rings: [[[0, 0], [6, 0], [6, 4], [0, 4]]] },
  concave: { label: "凹多边形", rings: [[[0, 0], [6, 0], [6, 2], [2, 2], [2, 5], [0, 5]]] },
  hole: { label: "单孔", rings: [
    [[0, 0], [6, 0], [6, 6], [0, 6]], [[2, 2], [2, 4], [4, 4], [4, 2]],
  ] },
  holes: { label: "双孔", rings: [
    [[0, 0], [10, 0], [10, 6], [0, 6]],
    [[1, 1], [1, 3], [3, 3], [3, 1]], [[6, 2], [6, 5], [8, 5], [8, 2]],
  ] },
};

export function finiteNumber(value, label) {
  if ((typeof value !== "string" && typeof value !== "number") || String(value).trim() === "") {
    throw new Error(`${label}：请输入数值。`);
  }
  const number = Number(value);
  if (!Number.isFinite(number)) throw new Error(`${label}：必须是有限数值。`);
  return number;
}

export function segmentInput(points, tolerances) {
  if (!Array.isArray(points) || points.length !== 4 || points.some(point => !Array.isArray(point) || point.length !== 3)) {
    throw new Error("需要四个 XYZ 端点。");
  }
  if (!Array.isArray(tolerances) || tolerances.length !== 4) throw new Error("需要四个容差值。");
  const endpoints = new Float64Array(points.flatMap((point, i) =>
    point.map((value, j) => finiteNumber(value, `${["A₀", "A₁", "B₀", "B₁"][i]} ${"XYZ"[j]}`))));
  const tolerance = new Float64Array(tolerances.map((value, i) => finiteNumber(value, `容差 ${i + 1}`)));
  if ([...tolerance].some(value => value < 0)) throw new Error("容差不能为负数；其他准入由 Rust 核验证。");
  return { endpoints, tolerance };
}

export function polygonInput(text, epsilon, budget) {
  if (typeof text !== "string" || text.length > 65536) throw new Error("本演示 JSON 输入最多 65,536 个字符。");
  let rings;
  try { rings = JSON.parse(text); } catch { throw new Error("环 JSON 无效：请使用 [[[x,y],...], ...]。"); }
  if (!Array.isArray(rings) || rings.length === 0) throw new Error("至少需要一个外环。");
  let count = 0;
  const coordinates = [], ends = [];
  for (const [i, ring] of rings.entries()) {
    if (!Array.isArray(ring) || ring.length < 3) throw new Error(`环 ${i} 至少需要三个 XY 顶点。`);
    for (const [j, point] of ring.entries()) {
      if (!Array.isArray(point) || point.length !== 2 || point.some(value => typeof value !== "number")) {
        throw new Error(`环 ${i} 顶点 ${j} 必须是两个 JSON 数值。`);
      }
      coordinates.push(...point.map(value => finiteNumber(value, `环 ${i} 顶点 ${j}`)));
      if (++count > 256) throw new Error("本同步演示最多 256 个顶点；大型任务应在 Web Worker 中调用同一接口。");
    }
    ends.push(count);
  }
  const tolerance = finiteNumber(epsilon, "距离容差");
  const maxWork = finiteNumber(budget, "工作预算");
  if (tolerance <= 0) throw new Error("距离容差必须大于零。");
  if (!Number.isInteger(maxWork) || maxWork < 0 || maxWork > 1_000_000) {
    throw new Error("本演示工作预算为 0–1,000,000 的整数；0 可用于观察原核预算拒绝。");
  }
  return { rings, coordinates: new Float64Array(coordinates), ringEnds: new Uint32Array(ends), tolerance, maxWork };
}
