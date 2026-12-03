// 浏览器与 Node 共用的独立返回值验收，不替代 Rust 生产算法。
export function verify(binding) {
  const check = (condition, message) => { if (!condition) throw new Error(message); };
  const expectError = (call, marker) => {
    let thrown = false;
    try { call(); } catch (error) { thrown = String(error).includes(marker); }
    check(thrown, `没有传递预期错误：${marker}`);
  };
  const endpoints = new Float64Array([0, 0, 0, 1, 0, 0, 0, 2, 0, 1, 2, 0]);
  const tolerance = new Float64Array([1e-6, 1e-12, 1e-8, 1e-10]);
  const pair = binding.segmentClosestPair(endpoints, tolerance);
  check(pair.length === 11 && pair[8] <= 4 && pair[9] >= 4, "距离区间应包含 4");
  const xy = new Float64Array([0, 0, 4, 0, 4, 4, 0, 4, 1, 1, 1, 3, 3, 3, 3, 1]);
  const rings = new Uint32Array([4, 8]);
  const indices = binding.triangulatePolygon(xy, rings, 1e-9, 100000);
  check(indices.length === 24, "带孔方形应产生 8 个三角形");
  let area = 0;
  const used = new Set();
  for (let i = 0; i < indices.length; i += 3) {
    const points = [...indices.slice(i, i + 3)].map(index => {
      check(index < 8, "输出必须保留原顶点索引");
      used.add(index);
      return [xy[2 * index], xy[2 * index + 1]];
    });
    const [a, b, c] = points;
    const signed = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2;
    check(signed > 0, "三角形必须保持正绕序");
    area += signed;
    const x = (a[0] + b[0] + c[0]) / 3;
    const y = (a[1] + b[1] + c[1]) / 3;
    check(!(x > 1 && x < 3 && y > 1 && y < 3), "孔内不能被填面");
  }
  check(area === 12 && used.size === 8, "材料面积或原边界顶点不正确");
  expectError(() => binding.segmentClosestPair(endpoints.slice(0, 9), tolerance), "ExpectedFourXyzEndpoints");
  endpoints[0] = NaN;
  expectError(() => binding.segmentClosestPair(endpoints, tolerance), "NonFiniteInput");
  expectError(() => binding.triangulatePolygon(xy, rings, 1e-9, 0), "WorkBudgetExceeded");
  expectError(() => binding.triangulatePolygon(xy, new Uint32Array([8, 4]), 1e-9, 100000), "InvalidRingLayout");
  return { status: "passed", distanceSquared: [...pair.slice(8, 10)], triangles: indices.length / 3, area, xy, indices };
}
