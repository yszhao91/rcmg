// 多个 Vue 组件共享一个真实 WASM 实例；失败不污染下一次重试。
import { withBase } from 'vitepress';
import catalog from '../../examples/catalog.json';
let pending;
export function loadWasm() {
  if (!pending) pending = (async () => {
    const source = withBase('/demos/pkg/rcmg_ffi.js');
    const api = await import(/* @vite-ignore */ source);
    await api.default();
    for (const name of new Set(catalog.examples.flatMap(entry=>entry.javascript_exports||[]))) {
      if (typeof api[name] !== 'function') throw new Error(`当前 WASM 缺少 ${name}`);
    }
    return api;
  })().catch(error => { pending = undefined; throw error; });
  return pending;
}
