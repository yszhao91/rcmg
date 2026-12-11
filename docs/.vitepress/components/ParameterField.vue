<script setup>
import {useId} from 'vue';
import {sliderBounds,shortLabel} from './input_fields.mjs';
const props=defineProps({control:Object,value:[String,Number,Boolean],path:Array});
const emit=defineEmits(['edit','invalid']);const id=useId();
const options={offset:'材料内外偏移', 'open-stroke':'开放线加宽','closed-stroke':'闭合线加宽',miter:'尖角',bevel:'斜角',square:'方角',round:'圆角',butt:'平端',union:'并集',intersection:'交集',difference:'差集',xor:'异或',evenodd:'奇偶填充',nonzero:'非零填充',cylinder:'圆柱',rectangle:'矩形'};
function change(event){
 const type=props.control.type;
 const value=type==='checkbox'?event.target.checked:['number','range'].includes(type)?event.target.valueAsNumber:event.target.value;
 if(['number','range'].includes(type)&&!Number.isFinite(value)){emit('invalid',props.path);return;}
 emit('edit',props.path,value);
}
</script>
<template>
 <div class="parameter-field" :title="control.label">
  <label :for="id">{{shortLabel(control.label)}}</label>
  <select :id="id" v-if="control.type==='select'" :data-parameter="path.length===1?control.key:undefined" :data-input-path="path.join('.')" :value="value" @change="change">
   <option v-for="option in control.options" :key="option" :value="option">{{options[option]||option}}</option>
  </select>
  <input :id="id" v-else-if="control.type==='checkbox'" type="checkbox" :checked="value" :data-input-path="path.join('.')" @change="change" />
  <template v-else>
   <input :id="id" :type="control.type==='range'?'number':control.type" :data-parameter="path.length===1?control.key:undefined" :data-input-path="path.join('.')" :value="value" step="any" autocomplete="off" :name="path.join('.')" @input="change" />
   <input v-if="sliderBounds(control,value)" class="parameter-slider" type="range" :aria-label="shortLabel(control.label)+' 滑块'" :data-slider="path.join('.')" :value="value" v-bind="sliderBounds(control,value)" @input="change" />
  </template>
 </div>
</template>
<style scoped>
.parameter-field{display:grid;gap:5px;min-width:0;font-size:12px}.parameter-field>label{font-weight:500}
.parameter-field input:not([type=checkbox]),.parameter-field select{width:100%;min-width:0;padding:6px 8px;border:1px solid var(--vp-c-divider);background:var(--vp-c-bg);border-radius:4px;font-size:13px;font-variant-numeric:tabular-nums}
.parameter-field input.parameter-slider{padding:0;border:0;accent-color:var(--vp-c-brand-1);cursor:ew-resize;height:18px;touch-action:pan-y}
.parameter-field select{appearance:auto;color:var(--vp-c-text-1)}
.parameter-field input:focus-visible,.parameter-field select:focus-visible{outline:2px solid var(--vp-c-brand-1);outline-offset:2px}
</style>
