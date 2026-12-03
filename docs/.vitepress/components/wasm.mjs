// 多个 Vue 组件共享一个真实 WASM 实例；失败不污染下一次重试。
import { withBase } from 'vitepress';
let pending;
export function loadWasm() {
  if (!pending) pending = (async () => {
    const source = withBase('/demos/pkg/rcmg_ffi.js');
    const api = await import(/* @vite-ignore */ source);
    await api.default();
    for (const name of ['segmentClosestPair', 'triangulatePolygon', 'transformPoints4',
      'sampleBezier3', 'queryBvh', 'isolatePolynomialRoots', 'samplePolynomial']) {
      if (typeof api[name] !== 'function') throw new Error(`当前 WASM 缺少 ${name}`);
    }
    return api;
  })().catch(error => { pending = undefined; throw error; });
  return pending;
}
