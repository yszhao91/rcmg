<script setup>
import {computed} from 'vue';
import ParameterField from './ParameterField.vue';
import InputTree from './InputTree.vue';
import {parameterControls,advancedControl} from './input_fields.mjs';
const props=defineProps({experiment:Object,input:Object,presetName:String,automatic:Boolean,busy:Boolean,ready:Boolean,error:String});
const emit=defineEmits(['edit','invalid','preset','randomize','run','automatic','reset']);
const controls=computed(()=>parameterControls(props.experiment,props.input));
const primary=computed(()=>controls.value.filter(c=>!advancedControl(c)));
const advanced=computed(()=>controls.value.filter(c=>advancedControl(c)));
const structured=computed(()=>Object.fromEntries(Object.entries(props.input).filter(([,v])=>v!==null&&typeof v==='object')));
</script>
<template>
 <aside class="lab-parameters" aria-label="调节参数">
  <form novalidate @submit.prevent="emit('run')"><div class="parameter-heading"><h3>调节参数</h3><label><input type="checkbox" :checked="automatic" @change="emit('automatic',$event.target.checked)" />自动更新</label></div>
  <label v-if="!experiment.scenario||Object.keys(experiment.presets).length>1" class="preset-choice">示例预设<select aria-label="示例预设 / Preset" :value="presetName" :disabled="!ready" @change="emit('preset',$event.target.value)">
   <option v-for="(_,name) in experiment.presets" :key="name" :value="name">{{name}}</option></select></label>
  <div class="primary-parameters">
   <ParameterField v-for="control in primary.slice(0,6)" :key="control.key" :control="control" :value="input[control.key]" :path="[control.key]" @edit="(...args)=>emit('edit',...args)" @invalid="p=>emit('invalid',p)" />
  </div>
  <details v-if="primary.length>6"><summary>更多参数（{{primary.length-6}}）</summary><div class="primary-parameters"><ParameterField v-for="control in primary.slice(6)" :key="control.key" :control="control" :value="input[control.key]" :path="[control.key]" @edit="(...args)=>emit('edit',...args)" @invalid="p=>emit('invalid',p)" /></div></details>
  <details v-if="Object.keys(structured).length" class="structured-parameters" :open="primary.length<=1">
   <summary>点、矩阵与结构参数 <small>{{Object.keys(structured).length}} 组</small></summary>
   <InputTree :value="structured" @edit="(...args)=>emit('edit',...args)" @invalid="p=>emit('invalid',p)" />
  </details>
  <details v-if="advanced.length" class="advanced-parameters"><summary>精度与计算预算</summary>
   <div class="primary-parameters"><ParameterField v-for="control in advanced" :key="control.key" :control="control" :value="input[control.key]" :path="[control.key]" @edit="(...args)=>emit('edit',...args)" @invalid="p=>emit('invalid',p)" /></div>
  </details>
  <div class="parameter-actions"><button type="button" :disabled="!ready||busy" @click="emit('randomize')">换一组输入</button><button type="button" :disabled="!ready" @click="emit('reset')">重置</button></div>
  <p v-if="error" class="parameter-error" role="alert">{{error}}</p>
  <button class="parameter-run" type="submit" :disabled="!ready||busy" >{{busy?'计算中…':'更新结果 / Run'}}</button>
  <slot /></form>
 </aside>
</template>
<style scoped>
.lab-parameters{min-width:0;padding:16px;border:1px solid var(--vp-c-divider);border-radius:6px;align-self:start;background:var(--vp-c-bg-alt)}
.parameter-heading{display:flex;justify-content:space-between;align-items:center;gap:8px}.parameter-heading h3{margin:0;font-size:15px}.parameter-heading label{font-size:11px;display:flex;gap:4px;align-items:center}
.preset-choice{display:grid;gap:5px;font-size:12px;margin:14px 0}.preset-choice select{min-width:0;width:100%;padding:6px;border:1px solid var(--vp-c-divider);background:var(--vp-c-bg);border-radius:4px;font-size:12px}
.primary-parameters{display:grid;gap:14px;margin:14px 0}.lab-parameters details{border-top:1px solid var(--vp-c-divider);margin-top:12px;padding-top:10px;font-size:12px}.lab-parameters summary{cursor:pointer}.lab-parameters small{color:var(--vp-c-text-2)}
.parameter-actions{display:flex;gap:8px;margin-top:16px}.parameter-actions button,.parameter-run{border:1px solid var(--vp-c-divider);border-radius:4px;padding:6px 10px;font-size:12px;background:var(--vp-c-bg)}.parameter-run{width:100%;margin-top:8px;background:var(--vp-c-brand-1);color:white}.parameter-actions button{flex:1}.lab-parameters button:disabled{opacity:.5}.parameter-error{color:var(--vp-c-danger-1);font-size:12px;overflow-wrap:anywhere}
.lab-parameters :deep(:focus-visible){outline:2px solid var(--vp-c-brand-1);outline-offset:2px}
</style>
