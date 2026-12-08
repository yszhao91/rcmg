<script setup>
import {computed,ref} from 'vue';
import ParameterField from './ParameterField.vue';
import {fieldLabel} from './input_fields.mjs';
const props=defineProps({value:null,path:{type:Array,default:()=>[]},depth:{type:Number,default:0}});
const emit=defineEmits(['edit','invalid']);const limit=ref(6);
const entries=computed(()=>Object.entries(props.value||{}));
</script>
<template>
 <div v-if="value!==null&&typeof value==='object'" class="input-tree" :class="{'scalar-array':Array.isArray(value)&&entries.every(([,v])=>v===null||typeof v!=='object')}">
  <template v-for="[key,item] in entries.slice(0,limit)" :key="key">
   <details v-if="item!==null&&typeof item==='object'" :open="depth<1 || key==='0' || (Array.isArray(item)&&item.length<=4&&item.every(v=>v===null||typeof v!=='object'))" class="input-branch">
    <summary>{{Array.isArray(value)?'第 '+(Number(key)+1)+' 项':fieldLabel(key)}} <small>{{Object.keys(item).length}} 项</small></summary>
    <InputTree :value="item" :path="[...path,key]" :depth="depth+1" @edit="(...args)=>emit('edit',...args)" @invalid="path=>emit('invalid',path)" />
   </details>
   <ParameterField v-else-if="item!==null" :control="{key,label:Array.isArray(value)?'['+key+']':fieldLabel(key),type:typeof item==='number'?'number':typeof item==='boolean'?'checkbox':'text'}" :value="item" :path="[...path,key]" @edit="(...args)=>emit('edit',...args)" @invalid="path=>emit('invalid',path)" />
   <p v-else>{{fieldLabel(key)}}：空值</p>
  </template>
  <button v-if="entries.length>limit" type="button" @click="limit+=12">展开更多（还有 {{entries.length-limit}} 项）</button>
 </div>
</template>
<style scoped>
.input-tree{display:grid;gap:10px;padding:8px 0}.input-branch{min-width:0;border-left:2px solid var(--vp-c-divider);padding-left:8px}.input-branch summary{cursor:pointer;font-size:12px}.input-branch small{color:var(--vp-c-text-2);font-weight:400}.input-tree button{font-size:12px;color:var(--vp-c-brand-1);text-align:left}
.scalar-array{grid-template-columns:repeat(3,minmax(0,1fr))}.input-tree :deep(.parameter-slider){display:none}
</style>
