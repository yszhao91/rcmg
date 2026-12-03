// 输入预设与显示合同；所有计算都交给原 WASM，不在前端实现算法。
export const experiments = [
  { id: 'transform', title: '齐次矩阵与点变换', api: 'transformPoints4',
    description: '列主序 Mat4<f64> × XYZW。显式保留 w，不自动透视除法。蓝色为原点，绿色为原核返回点。',
    presets: {
      '平移': { matrix: [1,0,0,0,0,1,0,0,0,0,1,0,2,1,0,1], points: [-1,-1,0,1,1,-1,0,1,1,1,0,1,-1,1,0,1], maxWork: 64 },
      '旋转': { matrix: [0,1,0,0,-1,0,0,0,0,0,1,0,0,0,0,1], points: [0,0,0,1,3,0,0,1,2,1,0,1], maxWork: 64 },
    },
    run: (api, v) => api.transformPoints4(new Float64Array(v.matrix), new Float64Array(v.points), v.maxWork),
    call: v => `rcmg.transformPoints4(new Float64Array(${JSON.stringify(v.matrix)}), new Float64Array(${JSON.stringify(v.points)}), ${v.maxWork})`,
  },
  { id: 'bezier', title: '三次曲线与控制点', api: 'sampleBezier3',
    description: '原 NurbsCurve<f64> 的三次、clamped、单位权重表示。蓝色为控制多边形，绿色为原核求值点连线。',
    presets: {
      '拱形': { controls: [0,0,0,1,3,0,3,3,0,4,0,0], samples: 65, maxWork: 1024 },
      '空间曲线': { controls: [0,0,0,0,4,2,4,-2,4,5,1,0], samples: 97, maxWork: 1024 },
    },
    run: (api, v) => api.sampleBezier3(new Float64Array(v.controls), parameters(v.samples, 0, 1), v.maxWork),
    call: v => `rcmg.sampleBezier3(new Float64Array(${JSON.stringify(v.controls)}), Float64Array.from({length:${v.samples}}, (_,i)=>i/${v.samples - 1}), ${v.maxWork})`,
  },
  { id: 'bvh', title: 'BVH 包围体层次与区域查询', api: 'queryBvh',
    description: 'Bounds3 与原 BVH。显示 XY 投影；红色为命中输入对象，绿色为查询框，虚线为内部节点。Z 轴也参与查询。坐标须可精确往返 f32。',
    presets: {
      '局部查询': { bounds: [-4,-2,0,-3,-1,1,-1,-1,0,1,1,1,2,0,0,4,2,1,0,3,0,1,4,1], query: [-2,-2,-1,2,2,2], maxNodes: 64, maxCandidates: 64 },
      '无命中': { bounds: [-4,-2,0,-3,-1,1,-1,-1,0,1,1,1,2,0,0,4,2,1,0,3,0,1,4,1], query: [6,4,-1,8,6,2], maxNodes: 64, maxCandidates: 64 },
    },
    run: (api, v) => api.queryBvh(new Float64Array(v.bounds), new Float64Array(v.query), v.maxNodes, v.maxCandidates),
    call: v => `rcmg.queryBvh(new Float64Array(${JSON.stringify(v.bounds)}), new Float64Array(${JSON.stringify(v.query)}), ${v.maxNodes}, ${v.maxCandidates})`,
  },
  { id: 'roots', title: '多项式实根隔离与终止状态', api: 'isolatePolynomialRoots',
    description: 'Polynomial64 升幂系数与原实根隔离。曲线样本也由原核返回。显示根区间、残差、重数与深度限制；不把终止限制当作收敛。',
    presets: {
      '三互异根': { coefficients: [0,-1,0,1], interval: [-2,2], tolerances: [1e-7,1e-9,1e-12], maxDepth: 64, samples: 161, maxWork: 1024 },
      '重复根': { coefficients: [1,-2,1], interval: [-1,3], tolerances: [1e-7,1e-9,1e-12], maxDepth: 64, samples: 161, maxWork: 1024 },
    },
    run: (api, v) => {
      const parameters_ = parameters(v.samples, ...v.interval);
      return { roots: [...api.isolatePolynomialRoots(new Float64Array(v.coefficients), new Float64Array(v.interval), new Float64Array(v.tolerances), v.maxDepth)],
        parameters: [...parameters_], values: [...api.samplePolynomial(new Float64Array(v.coefficients), parameters_, v.maxWork)] };
    },
    call: v => `rcmg.isolatePolynomialRoots(new Float64Array(${JSON.stringify(v.coefficients)}), new Float64Array(${JSON.stringify(v.interval)}), new Float64Array(${JSON.stringify(v.tolerances)}), ${v.maxDepth})\n// 图线：rcmg.samplePolynomial(coefficients, parameters, maxWork)`,
  },
];

function parameters(count, start, end) {
  if (!Number.isInteger(count) || count < 2 || count > 2048) throw new Error('页面样本数须为 2–2048 的整数');
  if (![start, end].every(Number.isFinite) || !(start < end)) throw new Error('参数区间必须有限且递增');
  return Float64Array.from({length:count}, (_,i) => start + (end - start) * i / (count - 1));
}
