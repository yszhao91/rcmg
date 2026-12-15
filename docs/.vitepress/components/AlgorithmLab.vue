<script setup>
import { computed, onMounted, onBeforeUnmount, onActivated, onDeactivated, ref, shallowRef } from 'vue';
import { loadWasm } from './wasm.mjs';
import { sourceUrl } from './experiments.mjs';
import { exampleCode } from './code_examples.mjs';
import SourceCode from './SourceCode.vue';
import ScenarioPreview from './ScenarioPreview.vue';
import sources from '../generated/example_sources.json';
import { labGuide } from './lab_guides.mjs';
import {recallInput,rememberInput} from './lab_memory.mjs';
import {slotHistory} from './slot_history.mjs';
import CivilSection from './CivilSection.vue';
import SlotSketch from './SlotSketch.vue';
import LabParameters from './LabParameters.vue';
import ChangeFeedback from './ChangeFeedback.vue';
import {replaceField} from './input_fields.mjs';
import ResidualChart from './ResidualChart.vue';
import {withBase} from 'vitepress';
import MatrixReceipt from './MatrixReceipt.vue';
import RasterReceipt from './RasterReceipt.vue';

const props = defineProps({ experiment: { type: Object, required: true },standalone:Boolean });
const recalled=recallInput(props.experiment.id);let active=true;
const visual = shallowRef(null), ready = ref(false), busy = ref(false), view = ref('preview'), language = ref('ts');
const input = ref(recalled?.input||JSON.stringify(Object.values(props.experiment.presets)[0], null, 2));
const submitted = ref(''), output = ref(''), state = ref('loading');
const status = ref('准备加载 / Loading WASM…');
const seed = ref(recalled?.seed||'42');
const automatic=ref(true),invalidFields=ref(new Set()),previous=shallowRef(null),framing=ref(0);
const presetName=ref(recalled?.presetName||Object.keys(props.experiment.presets)[0]);
let timer,queued=false,runEpoch=0;
function cancelActive(showStatus=true){
 if(!props.experiment.cancel)return;
 runEpoch++;props.experiment.cancel();busy.value=false;queued=false;
 if(showStatus){state.value='cancelled';status.value=visual.value?'计算已停止，保留上次预览 / Stopped; previous preview retained':'计算已停止 / Computation stopped';}
}
const guide=computed(()=>labGuide(props.experiment));
const parameters=computed(()=>{try{return JSON.parse(input.value);}catch{return visual.value?.input||Object.values(props.experiment.presets)[0];}});
// 只有返回成功的三维结果可推进历史，草图拖动期间没有三维请求。
const slot=computed(()=>props.experiment.entry?.runtime?.case_id==='boolean-flange'&&Object.hasOwn(parameters.value,'slot_width_m'));
const history=slotHistory(), historyTick=ref(0), draft=ref(null);
const canUndo=computed(()=>historyTick.value>0&&history.undo);
const canRedo=computed(()=>historyTick.value>0&&history.redo);
let sliderId;
function beginSlot(){
 if(draft.value!==null)return;
 clearTimeout(timer);
 if(busy.value)cancelActive(false);
 draft.value=input.value;state.value='preview';
}
function finishSlot(commit){
 if(draft.value===null)return;
 const origin=draft.value;
 draft.value=null;sliderId=undefined;
 if(!commit)input.value=origin;
 state.value=input.value===submitted.value?'returned':'pending';
 if(state.value==='pending'&&automatic.value&&commit)run();
}
function startSlider(event){
 if(!slot.value||event.target?.dataset?.slider===undefined||draft.value!==null||!event.isPrimary||event.button!==0)return;
 sliderId=event.pointerId;beginSlot();
}
function releaseSlider(event){
 if(sliderId!==undefined&&sliderId===event.pointerId)finishSlot(event.type==='pointerup');
}
function resetSlider(event){
 if(sliderId!==undefined&&(event.key==='Escape'||event.type==='blur'))finishSlot(false);
}
function restoreSlot(){
 if(!submitted.value)return;
 clearTimeout(timer);invalidFields.value.clear();input.value=submitted.value;state.value='returned';
}
function goSlot(direction){
 const target=history.adjacent(direction);
 if(!target||busy.value)return;
 clearTimeout(timer);invalidFields.value.clear();input.value=target;run(direction);
}
function schedule(){if(draft.value!==null)return;if(busy.value&&props.experiment.cancel)cancelActive(false);clearTimeout(timer);if(automatic.value){state.value='pending';status.value='正在更新…';timer=setTimeout(run,180);}}
function editField(path,value){
 try{input.value=JSON.stringify(replaceField(JSON.parse(input.value),path,value,props.experiment),null,2);invalidFields.value.delete(path.join('.'));schedule();}
 catch(error){status.value=String(error);state.value='error';}
}
function invalidField(path){if(busy.value&&props.experiment.cancel)cancelActive(false);invalidFields.value.add(path.join('.'));clearTimeout(timer);state.value='error';status.value='请补全数值，图形保留上次有效结果。';}
function requireCompleteNumbers(){if(invalidFields.value.size)throw new Error('请补全数值输入 / Complete the numeric input before running');}
const dirty = computed(() => submitted.value !== '' && input.value !== submitted.value);
const views = { preview: '预览 / Preview', code: '代码 / Code', result: '结果 / Result', compare: '图形与代码 / View + code' };
const nativeCommand = computed(() => {
  try { return props.experiment.entry?.rust_command?.replace("'<JSON>'", "'" + JSON.stringify(JSON.parse(input.value)).replaceAll("'", "''") + "'"); }
  catch { return '修正 JSON 后生成命令 / Fix JSON first'; }
});
const code = computed(() => {
  try {
    if (language.value === 'rust') return sources[props.experiment.entry.id].code;
    requireCompleteNumbers();
    if (input.value.length > 65536) throw new Error('Input exceeds 65,536 characters');
    return exampleCode(props.experiment, JSON.parse(input.value), language.value);
  } catch (error) { return `// 请先修正输入 / Fix input before copying a runnable example.\n// ${String(error)}`; }
});

async function run(step=0) {
  if(draft.value!==null)return;
  if(step!==1&&step!==-1)step=0;
  clearTimeout(timer);
  if (!ready.value||!active) return;
  if(busy.value){queued=true;return;}
  queued=false;busy.value = true;
  const epoch=++runEpoch;
  state.value = 'running'; status.value = '原核计算中 / Running…';
  try {
    requireCompleteNumbers();
    const snapshot=input.value;
    const value=JSON.parse(snapshot);
    const api = await (props.experiment.load || loadWasm)();
    if (input.value.length > 65536) throw new Error('页面 JSON 输入最多 65,536 字符 / Input too large');
    if(!active||epoch!==runEpoch)return;
    if(snapshot!==input.value||invalidFields.value.size){queued=automatic.value;state.value='pending';status.value='输入已修改，请更新结果 / Input changed';return;}
    const start = performance.now();
    const returned = await props.experiment.run(api, value);
    const result = ArrayBuffer.isView(returned) ? [...returned] : returned;
    const elapsedMs = performance.now() - start;
    if(!active||epoch!==runEpoch)return;
    if(snapshot!==input.value){queued=automatic.value;state.value='pending';status.value='输入已修改，请更新结果 / Input changed';return;}
    const serialized=JSON.stringify({ input: value, output: result, elapsedMs }, null, 2);
    if(!visual.value||JSON.stringify(visual.value.input)!==snapshot)previous.value=visual.value;
    const presented=props.experiment.present?props.experiment.present(api,value,result):result;
    // 两个尺寸例子的方向与长度可跨越初始显示范围，成功返回后按完整几何重新取景。
    if(props.experiment.entry?.runtime?.case_id?.startsWith('civil-')||['constraint-arc-sagitta-points','constraint-distance-relation-points','constraint-curve-weight','constraint-normal-axis','constraint-curve-direction','constraint-equal-angle-points','constraint-curve-length-relation'].includes(props.experiment.entry?.runtime?.case_id))framing.value++;
    visual.value = { input: value, output: presented,frameRevision:framing.value };
    if(slot.value){history.accept(snapshot,step);historyTick.value++;}
    output.value = serialized;
    status.value = `原核返回 / Returned · ${elapsedMs.toFixed(3)} ms · 单次调用，不是性能认证 / not a benchmark`;
    submitted.value = snapshot;
    state.value = 'returned';
  } catch (error) {
    if(!active||epoch!==runEpoch)return;
    state.value = 'error';
    status.value = `本次失败，可修改重试 / Failed, edit and retry: ${error}`;
    if(slot.value&&submitted.value){
      input.value=submitted.value;invalidFields.value.clear();
      status.value='重建失败，已还原上次提交。'+String(error);
    }else output.value = JSON.stringify({ error: String(error) }, null, 2);
  } finally { if(epoch===runEpoch){busy.value = false;if(queued)timer=setTimeout(run,0);} }
}
function preset(name){if(busy.value&&props.experiment.cancel)cancelActive(false);presetName.value=name;invalidFields.value.clear();framing.value++;input.value=JSON.stringify(props.experiment.presets[name],null,2);run();}
async function randomize(fresh = false) {
  if (busy.value || !ready.value) return;
  busy.value = true;
  state.value = 'generating'; status.value = '生成调试输入 / Generating input…';
  try {
    if (fresh) seed.value = String(crypto.getRandomValues(new Uint32Array(1))[0]);
    if (!/^\d+$/.test(seed.value.trim())) throw new Error('种子须为整数 / Integer seed required');
    const { randomInput } = await import('./random_inputs.mjs');
    const id = props.experiment.entry?.runtime?.case_id || props.experiment.id;
    invalidFields.value.clear();framing.value++;
    const template=props.experiment.presets[presetName.value]||Object.values(props.experiment.presets)[0];
    input.value = JSON.stringify(await randomInput(id, Number(seed.value), template,Boolean(props.experiment.scenario)), null, 2);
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
onMounted(() => {
 if(props.experiment.entry?.runtime?.case_id==='boolean-flange'){
  for(const e of ['pointerup','pointercancel'])window.addEventListener(e,releaseSlider);
  for(const e of ['blur','keydown'])window.addEventListener(e,resetSlider);
 }
 ready.value = true; run();
});
onBeforeUnmount(()=>{
 for(const e of ['pointerup','pointercancel'])window.removeEventListener(e,releaseSlider);
 for(const e of ['blur','keydown'])window.removeEventListener(e,resetSlider);
 finishSlot(false);
});
onDeactivated(()=>{finishSlot(false);active=false;queued=false;cancelActive(false);clearTimeout(timer);});
onActivated(()=>{if(!active){active=true;if(!busy.value&&ready.value&&automatic.value&&(!visual.value||dirty.value))schedule();}});
onBeforeUnmount(()=>{active=false;queued=false;cancelActive(false);clearTimeout(timer);rememberInput(props.experiment.id,{input:input.value,seed:seed.value,presetName:presetName.value});});
</script>

<template>
  <section :id="experiment.id" class="rcmg-lab" :data-lab="experiment.id" :data-state="state" :aria-busy="busy">
    <header v-if="!standalone" class="rcmg-lab-title"><div><h2>{{ experiment.title }}</h2><small v-if="experiment.entry?.title_en">{{ experiment.entry.title_en }}</small></div></header>
    <p class="rcmg-observation">{{ experiment.scenario?.goal||guide.question.split(' / ')[0] }}</p>

    <div class="rcmg-lab-workspace" @pointerdown.capture="startSlider"><LabParameters :experiment="experiment" :input="parameters" :preset-name="presetName" :automatic="automatic" :busy="busy" :ready="ready" :error="state==='error'?status:''"
      @edit="editField" @invalid="invalidField" @preset="preset" @randomize="randomize(true)" @reset="preset(presetName)" @run="run" @automatic="automatic=$event;automatic&&schedule()">
      <button v-if="busy&&experiment.cancel" type="button" class="rcmg-stop" @click="cancelActive(true)">停止 / Stop</button>
      <details class="rcmg-seed-replay"><summary>按种子重放</summary>
       <label>种子<input v-model="seed" inputmode="numeric" aria-label="随机种子 / Random seed" /></label>
       <button type="button" :disabled="busy" @click="randomize(false)">按种子生成 / Replay seed</button>
      </details>
      <details class="rcmg-input"><summary>JSON 与高级输入</summary><label :for="`input-${experiment.id}`">完整输入 / Complete input</label>
       <textarea :id="`input-${experiment.id}`" v-model="input" :disabled="busy" spellcheck="false" @input="invalidFields.clear();schedule()" /></details>
    </LabParameters><div class="rcmg-lab-output">
    <SlotSketch v-if="slot" :input="parameters" :disabled="busy" :incomplete="invalidFields.size>0" :dirty="dirty||invalidFields.size>0"
      :automatic="automatic" :can-undo="canUndo" :can-redo="canRedo"
      @begin="beginSlot" @edit="editField" @finish="finishSlot" @restore="restoreSlot" @history="goSlot"/>
    <ChangeFeedback :current="visual" :previous="previous" />
    <p v-if="dirty&&slot" class="rcmg-dirty" role="status">三维视图保留上次提交。</p>
    <p v-else-if="dirty" class="rcmg-dirty" role="status">输入已修改；预览仍对应上次运行 / Input changed; preview shows the last run.</p>
    <div class="rcmg-view-tabs" role="tablist" aria-label="案例视图 / Example views" @keydown="tabKey">
      <button v-for="(label, key) in views" :id="`tab-${experiment.id}-${key}`" :key="key" type="button" role="tab"
        :data-view-tab="key"
        :aria-selected="view === key" :aria-controls="`panel-${experiment.id}`" :tabindex="view === key ? 0 : -1"
        :disabled="!ready" @click="view = key">{{ label }}</button></div>
    <div :id="`panel-${experiment.id}`" class="rcmg-lab-grid" :data-view="view" role="tabpanel"
      :aria-labelledby="`tab-${experiment.id}-${view}`">
      <div v-show="view === 'preview' || view === 'compare'" class="rcmg-preview">
        <MatrixReceipt :experiment="experiment" :value="visual" />
        <RasterReceipt :summary="visual?.output?.summary" />
        <ScenarioPreview :experiment="experiment" :value="visual" /><p class="lab-reading" :title="guide.observe">{{guide.observe.split('。')[0]}}</p>
        <CivilSection v-if="visual?.output?.summary?.demo?.startsWith('civil-')" :value="visual" /></div>
      <div v-if="view === 'code' || view === 'compare'" class="rcmg-code-pane">
        <label class="rcmg-code-language">调用语言 / Language <select v-model="language" :disabled="!ready"><option value="ts">TypeScript</option><option value="js">JavaScript</option><option v-if="experiment.kind === 'showcase'" value="rust">Rust · 原计算源码</option></select></label>
        <SourceCode :code="code" :language="language" :label="language === 'rust' ? '原示例源码 / Original example source' : '完整调用 / Complete example'" />
        <p class="rcmg-code-note">JS/TS 保存为 ES module，使用本次生成的 WASM 包；Rust 展示完整示例项目的原计算叶。<br />Use the generated WASM bundle for JS/TS; Rust is the original example project source.</p>
        <p v-if="nativeCommand">PowerShell：<code>{{ nativeCommand }}</code></p></div>
      <div v-show="view === 'result'" class="rcmg-result-pane"><p>原始输入、返回值与耗时 / Exact input, output and elapsed time</p>
        <pre class="rcmg-result" tabindex="0">{{ output }}</pre></div>
    </div>
    <p v-if="visual?.output?.summary?.dof_status && typeof visual.output.summary.converged === 'boolean'" class="rcmg-solver-state" :data-converged="visual.output.summary.converged" role="status">
      {{ visual.output.summary.converged ? '约束已满足 / Constraints satisfied' : '约束尚未满足 / Constraints unresolved' }}
    </p>
    <details v-if="visual?.output?.summary" class="rcmg-metrics"><summary>全部原生诊断 / All native diagnostics</summary>
      <dl><template v-for="(value, key) in visual.output.summary" :key="key"><dt>{{ key }}</dt>
        <dd>{{ typeof value === 'object' ? JSON.stringify(value) : value }}</dd></template></dl>
    </details>
    <details v-if="experiment.entry?.presentation_tier === 'workflow' && visual?.output?.summary?.residual_history" class="rcmg-metrics"><summary>求解诊断 / Solver diagnostics</summary>
      <ResidualChart :values="visual.output.summary.residual_history" /></details>
    <ResidualChart v-else :values="visual?.output?.summary?.residual_history" />
    <p v-if="busy || state==='error'" class="rcmg-status" role="status" aria-live="polite">{{ status }}</p>
    <details class="rcmg-scope"><summary>用途、单位与验证边界 / Scope and verification</summary>
      <p>{{ guide.observe }}</p><p>{{ guide.experiment }}</p><p>{{ experiment.description }}</p><p>{{ experiment.entry?.units }}</p>
      <p>图形和数值来自 Rust/WASM 原计算。成功返回不等于正确性或性能认证；结合步骤、残差和原始结果核对。独立自动判定尚未覆盖全部案例。 / A returned result is not a correctness or performance certificate; independent checks do not cover every case.</p>
    </details>
    </div></div>
    <details class="rcmg-source-links"><summary>算法源码与验证</summary><a v-if="experiment.entry?.binding_source" :href="sourceUrl(experiment.entry.binding_source)">Rust 绑定 / Binding ↗</a>
      <a v-for="source in experiment.entry?.kernel_sources || []" :key="source.path" :href="sourceUrl(source)">原算法 / Kernel: {{ source.path.split('/').pop() }} ↗</a>
      <a :href="withBase('/catalog.html')">验证范围 / Verification</a></details>
  </section>
</template>
<style scoped>
.rcmg-solver-state { border-left:3px solid #b67810; padding:6px 10px; font-size:12px; background:var(--vp-c-bg-soft); }
.rcmg-solver-state[data-converged=true] { border-left-color:#148563; }
.rcmg-stop{width:100%;padding:6px 10px;margin-top:8px;border:1px solid var(--vp-c-divider);border-radius:4px;font:inherit;cursor:pointer}
</style>
