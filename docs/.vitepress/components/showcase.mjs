// 这是独立 Rust 示例消费者的 WASM，不替代 RCMG 正式语言绑定的覆盖声明。
import { withBase } from 'vitepress';
import catalog from '../../examples/catalog.json';
let pending;
export function loadShowcase() {
  return pending ||= (async () => {
    const api = await import(/* @vite-ignore */ withBase('/demos/showcase/rcmg_showcase.js'));
    await api.default();
    if (typeof api.runExample !== 'function') throw new Error('Missing real Rust example consumer');
    return api;
  })().catch(error => { pending = undefined; throw error; });
}
export const showcaseExperiments = catalog.examples.filter(entry => entry.runtime?.kind === 'showcase').map(entry => ({
  id: entry.id, api: 'runExample', kind: 'showcase', renderer: 'three', title: entry.title, upAxis:entry.view_up_axis,
  description: entry.description, presets: entry.runtime.presets, entry, load: loadShowcase,
  run: (api, input) => JSON.parse(api.runExample(entry.runtime.case_id, JSON.stringify(input))),
}));
