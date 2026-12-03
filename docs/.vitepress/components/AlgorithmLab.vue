<script setup>
import { onMounted, ref } from 'vue';
import { loadWasm } from './wasm.mjs';
import { resetCanvas } from './experiments.mjs';

const props = defineProps({ experiment: { type: Object, required: true } });
const canvas = ref();
const input = ref(JSON.stringify(Object.values(props.experiment.presets)[0], null, 2));
const output = ref('');
const code = ref('');
const state = ref('loading');
const status = ref('准备加载真实 WASM…');
const busy = ref(false);

async function run() {
  if (busy.value) return;
  busy.value = true;
  try {
    const api = await loadWasm();
    if (input.value.length > 65536) throw new Error('页面 JSON 输入最多 65,536 字符');
    const value = JSON.parse(input.value);
    code.value = 'import init, * as rcmg from "./pkg/rcmg_ffi.js";\nawait init();\n' + props.experiment.call(value);
    const start = performance.now();
    const returned = props.experiment.run(api, value);
    const result = ArrayBuffer.isView(returned) ? [...returned] : returned;
    const elapsedMs = performance.now() - start;
    props.experiment.draw(canvas.value, value, result);
    output.value = JSON.stringify({ input: value, output: result, elapsedMs }, null, 2);
    status.value = `原核已返回 · ${elapsedMs.toFixed(3)} ms（本次调用，不代表性能达标）`;
    state.value = 'returned';
  } catch (error) {
    state.value = 'error';
    status.value = `本次未产生有效结果：${error}。修改后可重试。`;
    output.value = JSON.stringify({ error: String(error) }, null, 2);
    if (canvas.value) resetCanvas(canvas.value);
  } finally { busy.value = false; }
}
function preset(value) { input.value = JSON.stringify(value, null, 2); run(); }
onMounted(run);
</script>

<template>
  <section :id="experiment.id" class="rcmg-lab" :data-lab="experiment.id" :data-state="state">
    <h2>{{ experiment.title }}</h2><p>{{ experiment.description }}</p>
    <div class="rcmg-lab-grid">
      <form @submit.prevent="run">
        <label :for="`input-${experiment.id}`">输入 JSON</label>
        <textarea :id="`input-${experiment.id}`" v-model="input" spellcheck="false"
          @input="status = '输入已修改；图像仍对应上次运行。'" />
        <div class="rcmg-actions"><button v-for="(value, label) in experiment.presets" :key="label"
          type="button" :disabled="busy" @click="preset(value)">{{ label }}</button>
          <button class="primary" type="submit" :disabled="busy">{{ busy ? '运行中…' : '运行 WASM' }}</button></div>
      </form>
      <div><canvas ref="canvas" width="720" height="400" role="img" :aria-label="experiment.title" />
        <p class="rcmg-status" role="status" aria-live="polite">{{ status }}</p></div>
    </div>
    <details><summary>实际返回数据</summary><pre class="rcmg-result" tabindex="0">{{ output }}</pre></details>
    <details><summary>当前输入对应的 JS 调用</summary><pre tabindex="0">{{ code }}</pre></details>
  </section>
</template>
