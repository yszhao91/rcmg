<script setup>
import { computed, onMounted, ref, shallowRef } from 'vue';
import { loadWasm } from './wasm.mjs';
import { sourceUrl } from './experiments.mjs';
import { exampleCode } from './code_examples.mjs';
import SourceCode from './SourceCode.vue';
import AlgorithmPreview from './AlgorithmPreview.vue';

const props = defineProps({ experiment: { type: Object, required: true } });
const visual = shallowRef(null), ready = ref(false), busy = ref(false), view = ref('compare'), language = ref('ts');
const input = ref(JSON.stringify(Object.values(props.experiment.presets)[0], null, 2));
const submitted = ref(''), output = ref(''), state = ref('loading');
const status = ref('准备加载 / Loading WASM…');
const dirty = computed(() => submitted.value !== '' && input.value !== submitted.value);
const views = { compare: '对照 / Compare', preview: '预览 / Preview', code: '代码 / Code', result: '结果 / Result' };
const presetNames = { 平行: 'Parallel', 相交: 'Crossing', 异面: 'Skew', 点退化: 'Point',
  凸多边形: 'Convex', 凹多边形: 'Concave', 单孔: 'One hole', 双孔: 'Two holes',
  平移: 'Translation', 旋转: 'Rotation', 拱形: 'Arch', 空间曲线: '3D curve',
  局部查询: 'Local query', 无命中: 'No hits', 三互异根: 'Distinct roots', 重复根: 'Repeated root' };
const code = computed(() => {
  try {
    if (input.value.length > 65536) throw new Error('Input exceeds 65,536 characters');
    return exampleCode(props.experiment, JSON.parse(input.value), language.value);
  } catch (error) { return `// 请先修正输入 / Fix input before copying a runnable example.\n// ${String(error)}`; }
});

async function run() {
  if (busy.value || !ready.value) return;
  busy.value = true;
  try {
    const api = await loadWasm();
    if (input.value.length > 65536) throw new Error('页面 JSON 输入最多 65,536 字符 / Input too large');
    const value = JSON.parse(input.value);
    const start = performance.now();
    const returned = props.experiment.run(api, value);
    const result = ArrayBuffer.isView(returned) ? [...returned] : returned;
    const elapsedMs = performance.now() - start;
    visual.value = { input: value, output: result };
    output.value = JSON.stringify({ input: value, output: result, elapsedMs }, null, 2);
    status.value = `原核返回 / Returned · ${elapsedMs.toFixed(3)} ms · 单次调用，不是性能认证 / not a benchmark`;
    submitted.value = input.value;
    state.value = 'returned';
  } catch (error) {
    state.value = 'error';
    status.value = `本次失败，可修改重试 / Failed, edit and retry: ${error}`;
    output.value = JSON.stringify({ error: String(error) }, null, 2);
    visual.value = null;
  } finally { busy.value = false; }
}
function preset(value) { input.value = JSON.stringify(value, null, 2); run(); }
function tabKey(event) {
  const keys = Object.keys(views);
  const index = keys.indexOf(event.target.closest('[role=tab]')?.dataset.viewTab || view.value);
  const next = { ArrowRight: (index + 1) % keys.length, ArrowLeft: (index + keys.length - 1) % keys.length,
    Home: 0, End: keys.length - 1 }[event.key];
  if (next === undefined) return;
  event.preventDefault(); view.value = keys[next];
  event.currentTarget.querySelectorAll('[role=tab]')[next].focus();
}
onMounted(() => { ready.value = true; run(); });
</script>

<template>
  <section :id="experiment.id" class="rcmg-lab" :data-lab="experiment.id" :data-state="state" :aria-busy="busy">
    <header class="rcmg-lab-title"><div><h2>{{ experiment.title }}</h2><code>{{ experiment.api }}</code></div>
      <span class="rcmg-runtime-tag">Rust → WASM</span></header>
    <p class="rcmg-description">{{ experiment.description }}</p>
    <p class="rcmg-unit-note">输入统一单位 · 原始坐标和预算不自动转换 / Consistent input units; explicit budgets.</p>
    <form @submit.prevent="run">
      <div class="rcmg-actions rcmg-presets"><span>预设 / Presets</span>
        <button v-for="(value, label) in experiment.presets" :key="label" type="button" :disabled="busy || !ready"
          @click="preset(value)">{{ label }} / {{ presetNames[label] || label }}</button>
        <button class="primary" type="submit" :disabled="busy || !ready">{{ busy ? '运行中 / Running…' : '运行 WASM / Run' }}</button></div>
      <details class="rcmg-input"><summary>编辑输入 / Edit input · JSON</summary>
        <label :for="`input-${experiment.id}`">完整输入 / Complete input</label>
        <textarea :id="`input-${experiment.id}`" v-model="input" :disabled="!ready || busy" spellcheck="false" /></details>
    </form>
    <p v-if="dirty" class="rcmg-dirty" role="status">输入已修改；预览仍对应上次运行 / Input changed; preview shows the last run.</p>
    <div class="rcmg-view-tabs" role="tablist" aria-label="案例视图 / Example views" @keydown="tabKey">
      <button v-for="(label, key) in views" :id="`tab-${experiment.id}-${key}`" :key="key" type="button" role="tab"
        :data-view-tab="key"
        :aria-selected="view === key" :aria-controls="`panel-${experiment.id}`" :tabindex="view === key ? 0 : -1"
        :disabled="!ready" @click="view = key">{{ label }}</button></div>
    <div :id="`panel-${experiment.id}`" class="rcmg-lab-grid" :data-view="view" role="tabpanel"
      :aria-labelledby="`tab-${experiment.id}-${view}`">
      <div v-show="view === 'preview' || view === 'compare'" class="rcmg-preview">
        <AlgorithmPreview :experiment="experiment" :value="visual" /></div>
      <div v-show="view === 'code' || view === 'compare'" class="rcmg-code-pane">
        <label class="rcmg-code-language">调用语言 / Language <select v-model="language" :disabled="!ready"><option value="ts">TypeScript</option><option value="js">JavaScript</option></select></label>
        <SourceCode :code="code" :language="language" />
        <p class="rcmg-code-note">将代码存为 ES module，旁边放置本次生成的 <code>pkg/</code> JS、WASM 和类型文件。<br />Save as an ES module beside the generated <code>pkg/</code> bundle.</p></div>
      <div v-show="view === 'result'" class="rcmg-result-pane"><p>原始输入、返回值与耗时 / Exact input, output and elapsed time</p>
        <pre class="rcmg-result" tabindex="0">{{ output }}</pre></div>
    </div>
    <p class="rcmg-status" role="status" aria-live="polite">{{ status }}</p>
    <footer class="rcmg-source-links"><a v-if="experiment.entry?.binding_source" :href="sourceUrl(experiment.entry.binding_source)">Rust 绑定 / Binding ↗</a>
      <a v-for="source in experiment.entry?.kernel_sources || []" :key="source.path" :href="sourceUrl(source)">原算法 / Kernel: {{ source.path.split('/').pop() }} ↗</a>
      <a href="./catalog.html">验证范围 / Verification</a></footer>
  </section>
</template>
