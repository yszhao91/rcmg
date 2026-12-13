<script setup>
import {useId} from 'vue';
import {sliderBounds,shortLabel} from './input_fields.mjs';
const props=defineProps({control:Object,value:[String,Number,Boolean],path:Array});
const emit=defineEmits(['edit','invalid']);const id=useId();
const options={offset:'材料内外偏移', 'open-stroke':'开放线加宽','closed-stroke':'闭合线加宽',miter:'尖角',bevel:'斜角',square:'方角',round:'圆角',butt:'平端',union:'并集',intersection:'交集',difference:'差集',xor:'异或',evenodd:'奇偶填充',nonzero:'非零填充',cylinder:'圆柱',rectangle:'矩形',
 pair:'共边 / Shared edge',pinched:'夹点 / Pinched',hole_overuse:'孔边三面 / Overuse',bad_reference:'坏引用 / Bad ID',hole_pair:'孔壁 / Hole wall',
 u:'凹形U / U-shape',hole:'带孔 / Holed',triangle:'三角形 / Triangle',cube:'长方体 / Box',tetrahedron:'四面体 / Tetrahedron',cavity:'偏心空腔 / Cavity',reversed:'反向边界 / Reversed',open:'开放边界 / Open'};
function change(event){
 const type=props.control.type;
 if(type==='select'){
  // DOM的value都是字符串；按选项原值回传，不能把数值枚举改成字符串。
  const value=props.control.options.find(option=>String(option)===event.target.value);
  if(value===undefined){emit('invalid',props.path);return;}
  emit('edit',props.path,value);return;
 }
 const value=type==='checkbox'?event.target.checked:['number','range'].includes(type)?event.target.valueAsNumber:event.target.value;
 if(['number','range'].includes(type)&&!Number.isFinite(value)){emit('invalid',props.path);return;}
 emit('edit',props.path,value);
}
</script>
<template>
 <div class="parameter-field" :title="control.label">
  <label :for="id">{{shortLabel(control.label)}}</label>
  <select :id="id" v-if="control.type==='select'" :data-parameter="path.length===1?control.key:undefined" :data-input-path="path.join('.')" :value="value" @change="change">
   <option v-for="option in control.options" :key="option" :value="option">{{control.optionLabels?.[option]||options[option]||option}}</option>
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
