import { experiments } from './labs_cases.mjs';
import { drawExperiment, resetCanvas } from './labs_draw.mjs';

let api;
const json = value => JSON.stringify(value, null, 2);
const panels = new Map();
for (const experiment of experiments) {
  const section = document.createElement('section');
  section.id = experiment.id;
  section.innerHTML = `<header><h2></h2><p></p></header><div class="grid"><form novalidate>
    <label>输入 JSON</label><textarea spellcheck="false" aria-label="输入 JSON"></textarea>
    <p class="presets"></p><button type="submit" disabled>运行 WASM</button>
    <details><summary>实际 JavaScript 调用</summary><pre class="code"></pre></details></form>
    <div class="viewer"><canvas width="720" height="400" role="img"></canvas>
    <p class="status" role="status" aria-live="polite"></p><pre class="result" tabindex="0"></pre></div></div>`;
  section.querySelector('h2').textContent = experiment.title;
  section.querySelector('header p').textContent = experiment.description;
  const canvas = section.querySelector('canvas');
  canvas.setAttribute('aria-label', experiment.title);
  const input = section.querySelector('textarea');
  const status = section.querySelector('.status');
  const result = section.querySelector('.result');
  const run = () => {
    try {
      if (!api) throw new Error('WASM 尚未初始化');
      if (input.value.length > 65536) throw new Error('页面输入上限为 65,536 字符');
      const value = JSON.parse(input.value);
      section.querySelector('.code').textContent = 'import init, * as rcmg from "./pkg/rcmg_ffi.js";\nawait init();\n' + experiment.call(value);
      const started = performance.now();
      const raw = experiment.run(api, value);
      const output = ArrayBuffer.isView(raw) ? [...raw] : raw;
      const elapsedMs = performance.now() - started;
      drawExperiment(canvas, experiment.id, value, output);
      result.textContent = json({ status: 'returned', input: value, output, elapsedMs });
      status.textContent = `原核已返回 · ${elapsedMs.toFixed(3)} ms（本次调用耗时）`;
      status.dataset.state = section.dataset.state = 'returned';
    } catch (error) {
      status.dataset.state = section.dataset.state = 'error';
      status.textContent = `本次未产生有效展示：${error}。修改后可重试。`;
      result.textContent = json({status:'error',error:String(error)});
      resetCanvas(canvas);
    }
  };
  for (const [label, preset] of Object.entries(experiment.presets)) {
    const button = document.createElement('button');
    button.type = 'button'; button.textContent = label; button.disabled = true;
    button.addEventListener('click', () => {input.value = json(preset);run();});
    section.querySelector('.presets').append(button);
  }
  input.value = json(Object.values(experiment.presets)[0]);
  input.addEventListener('input', () => {status.textContent = '输入已修改；图像仍对应上次执行。';});
  section.querySelector('form').addEventListener('submit', event => {event.preventDefault();run();});
  document.querySelector('#experiments').append(section);
  panels.set(experiment.id, run);
}
try {
  api = await import('./pkg/rcmg_ffi.js');
  await api.default();
  for (const experiment of experiments) if (typeof api[experiment.api] !== 'function') throw new Error(`当前WASM缺少 ${experiment.api}`);
  document.querySelectorAll('button').forEach(button => {button.disabled = false;});
  for (const run of panels.values()) run();
  document.querySelector('#load-status').textContent = '已加载真实 RCMG WASM；四类实验可交互。';
  document.documentElement.dataset.ready = 'true';
} catch (error) {
  document.querySelector('#load-status').textContent = `加载失败：${error}。检查产物版本后刷新重试。`;
  document.documentElement.dataset.ready = 'failed';
}
