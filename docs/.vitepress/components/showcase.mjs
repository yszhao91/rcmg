// 这是独立 Rust 示例消费者的 WASM，不替代 RCMG 正式语言绑定的覆盖声明。
import { withBase } from 'vitepress';
import catalog from '../../examples/catalog.json';
import {createShowcaseWorkerClient} from './showcase_worker_client.mjs';
let pending;
let workerApi;
function loadWorkerShowcase(){
 workerApi ||= createShowcaseWorkerClient(()=>new Worker(new URL('./showcase_worker.mjs',import.meta.url),{type:'module'}),
  new URL(withBase('/demos/showcase/rcmg_showcase.js'),location.href).href);
 return Promise.resolve(workerApi);
}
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
  description: entry.description, presets: entry.runtime.presets, entry,
  load:entry.runtime.execution==='worker'?loadWorkerShowcase:loadShowcase,
  cancel:entry.runtime.execution==='worker'?()=>workerApi?.cancel(entry.runtime.case_id):undefined,
  run: (api, input) => {const result=api.runExample(entry.runtime.case_id,JSON.stringify(input));return entry.runtime.execution==='worker'?result.then(JSON.parse):JSON.parse(result);},
}));
