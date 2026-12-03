<script setup>
import { computed, onMounted, ref, shallowRef } from 'vue';
import { loadWasm } from './wasm.mjs';
import { sourceUrl } from './experiments.mjs';
import { exampleCode } from './code_examples.mjs';
import SourceCode from './SourceCode.vue';
import ScenarioPreview from './ScenarioPreview.vue';
import sources from '../generated/example_sources.json';

const props = defineProps({ experiment: { type: Object, required: true } });
const visual = shallowRef(null), ready = ref(false), busy = ref(false), view = ref('compare'), language = ref('ts');
const input = ref(JSON.stringify(Object.values(props.experiment.presets)[0], null, 2));
const submitted = ref(''), output = ref(''), state = ref('loading');
const status = ref('准备加载 / Loading WASM…');
const seed = ref('42');
const dirty = computed(() => submitted.value !== '' && input.value !== submitted.value);
const views = { compare: '对照 / Compare', preview: '预览 / Preview', code: '代码 / Code', result: '结果 / Result' };
const nativeCommand = computed(() => {
  try { return props.experiment.entry?.rust_command?.replace("'<JSON>'", "'" + JSON.stringify(JSON.parse(input.value)).replaceAll("'", "''") + "'"); }
  catch { return '修正 JSON 后生成命令 / Fix JSON first'; }
});
const presetNames = { 平行: 'Parallel', 相交: 'Crossing', 异面: 'Skew', 点退化: 'Point',
  凸多边形: 'Convex', 凹多边形: 'Concave', 单孔: 'One hole', 双孔: 'Two holes',
  平移: 'Translation', 旋转: 'Rotation', 拱形: 'Arch', 空间曲线: '3D curve',
  局部查询: 'Local query', 无命中: 'No hits', 三互异根: 'Distinct roots', 重复根: 'Repeated root' };
const code = computed(() => {
  try {
    if (language.value === 'rust') return sources[props.experiment.entry.id].code;
    if (input.value.length > 65536) throw new Error('Input exceeds 65,536 characters');
    return exampleCode(props.experiment, JSON.parse(input.value), language.value);
  } catch (error) { return `// 请先修正输入 / Fix input before copying a runnable example.\n// ${String(error)}`; }
});

async function run() {
  if (busy.value || !ready.value) return;
  busy.value = true;
  state.value = 'running'; status.value = '原核计算中 / Running…';
  try {
    const api = await (props.experiment.load || loadWasm)();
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
async function randomize(fresh = false) {
  if (busy.value || !ready.value) return;
  busy.value = true;
  state.value = 'generating'; status.value = '生成调试输入 / Generating input…';
  try {
    if (fresh) seed.value = String(crypto.getRandomValues(new Uint32Array(1))[0]);
    if (!/^\d+$/.test(seed.value.trim())) throw new Error('种子须为整数 / Integer seed required');
    const { randomInput } = await import('./random_inputs.mjs');
    const id = props.experiment.entry?.runtime?.case_id || props.experiment.id;
    input.value = JSON.stringify(await randomInput(id, Number(seed.value), Object.values(props.experiment.presets)[0]), null, 2);
  } catch (error) {
    state.value = 'error'; status.value = `参数生成失败 / Input generation failed: ${error}`;
    output.value = JSON.stringify({ error: String(error) }, null, 2); visual.value = null;
    busy.value = false; return;
  }
  busy.value = false; await run();
}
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
    <header class="rcmg-lab-title"><div><h2>{{ experiment.title }}</h2><small v-if="experiment.entry?.title_en">{{ experiment.entry.title_en }}</small><code>{{ experiment.api }}</code></div>
      <span class="rcmg-runtime-tag">Rust → WASM</span></header>
    <p class="rcmg-description">{{ experiment.description }}</p>
    <p class="rcmg-unit-note">{{ experiment.entry?.units }} · 原始坐标和预算不自动转换 / No implicit unit conversion.</p>
    <form @submit.prevent="run">
      <div class="rcmg-actions rcmg-presets"><span>预设 / Presets</span>
        <button v-for="(value, label) in experiment.presets" :key="label" type="button" :disabled="busy || !ready"
          @click="preset(value)">{{ label }}<template v-if="presetNames[label]"> / {{ presetNames[label] }}</template></button>
        <button class="primary" type="submit" :disabled="busy || !ready">{{ busy ? '运行中 / Running…' : '运行 WASM / Run' }}</button></div>
      <div class="rcmg-actions rcmg-random">
        <button type="button" :disabled="busy || !ready" @click="randomize(true)">随机参数 / Randomize</button>
        <label>种子 / Seed <input v-model="seed" inputmode="numeric" :disabled="busy || !ready" aria-label="随机种子 / Random seed" /></label>
        <button type="button" :disabled="busy || !ready" @click="randomize(false)">按种子生成 / Replay seed</button>
        <small>生成有效域内的输入；仍可编辑完整 JSON / Bounded inputs; JSON remains editable.</small>
      </div>
      <details class="rcmg-input"><summary>编辑输入 / Edit input · JSON</summary>
        <label :for="`input-${experiment.id}`">完整输入 / Complete input</label>
        <textarea :id="`input-${experiment.id}`" v-model="input" :disabled="!ready || busy" spellcheck="false" /></details>
    </form>
    <p v-if="dirty" class="rcmg-dirty" role="status">输入已修改；预览仍对应上次运行 / Input changed; preview shows the last run.</p>
    <p v-if="visual?.output?.summary?.dof_status && typeof visual.output.summary.converged === 'boolean'" class="rcmg-solver-state" :data-converged="visual.output.summary.converged" role="status">
      {{ visual.output.summary.converged ? '约束已满足 / Constraints satisfied' : '约束尚未满足 / Constraints unresolved' }}
      · {{ visual.output.summary.dof_status }} · {{ visual.output.summary.termination }}
    </p>
    <details v-if="visual?.output?.summary" class="rcmg-metrics" open><summary>计算摘要 / Actual results</summary>
      <dl><template v-for="(value, key) in visual.output.summary" :key="key"><dt>{{ key }}</dt>
        <dd>{{ typeof value === 'object' ? JSON.stringify(value) : value }}</dd></template></dl>
    </details>
    <div class="rcmg-view-tabs" role="tablist" aria-label="案例视图 / Example views" @keydown="tabKey">
      <button v-for="(label, key) in views" :id="`tab-${experiment.id}-${key}`" :key="key" type="button" role="tab"
        :data-view-tab="key"
        :aria-selected="view === key" :aria-controls="`panel-${experiment.id}`" :tabindex="view === key ? 0 : -1"
        :disabled="!ready" @click="view = key">{{ label }}</button></div>
    <div :id="`panel-${experiment.id}`" class="rcmg-lab-grid" :data-view="view" role="tabpanel"
      :aria-labelledby="`tab-${experiment.id}-${view}`">
      <div v-show="view === 'preview' || view === 'compare'" class="rcmg-preview">
        <ScenarioPreview :experiment="experiment" :value="visual" /></div>
      <div v-show="view === 'code' || view === 'compare'" class="rcmg-code-pane">
        <label class="rcmg-code-language">调用语言 / Language <select v-model="language" :disabled="!ready"><option value="ts">TypeScript</option><option value="js">JavaScript</option><option v-if="experiment.kind === 'showcase'" value="rust">Rust · 原计算源码</option></select></label>
        <SourceCode :code="code" :language="language" :label="language === 'rust' ? '原示例源码 / Original example source' : '完整调用 / Complete example'" />
        <p class="rcmg-code-note">JS/TS 保存为 ES module，使用本次生成的 WASM 包；Rust 展示完整示例项目的原计算叶。<br />Use the generated WASM bundle for JS/TS; Rust is the original example project source.</p>
        <p v-if="nativeCommand">PowerShell：<code>{{ nativeCommand }}</code></p></div>
      <div v-show="view === 'result'" class="rcmg-result-pane"><p>原始输入、返回值与耗时 / Exact input, output and elapsed time</p>
        <pre class="rcmg-result" tabindex="0">{{ output }}</pre></div>
    </div>
    <p class="rcmg-status" role="status" aria-live="polite">{{ status }}</p>
    <footer class="rcmg-source-links"><a v-if="experiment.entry?.binding_source" :href="sourceUrl(experiment.entry.binding_source)">Rust 绑定 / Binding ↗</a>
      <a v-for="source in experiment.entry?.kernel_sources || []" :key="source.path" :href="sourceUrl(source)">原算法 / Kernel: {{ source.path.split('/').pop() }} ↗</a>
      <a href="./catalog.html">验证范围 / Verification</a></footer>
  </section>
</template>
<style scoped>
.rcmg-solver-state { border-left:3px solid #b67810; padding:6px 10px; font-size:12px; background:var(--vp-c-bg-soft); }
.rcmg-solver-state[data-converged=true] { border-left-color:#148563; }
</style>
