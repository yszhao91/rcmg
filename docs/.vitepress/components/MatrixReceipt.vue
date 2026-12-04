<script setup>
import {computed} from 'vue';
const props=defineProps({experiment:Object,value:Object});
const blocks=computed(()=>{
  if(!props.value)return [];
  const {input,output}=props.value,s=output?.summary;
  if(!s)return [];
  // 只重排原字段的显示布局；不在前端乘矩阵或补算 Ax。
  if(props.experiment.entry?.runtime?.case_id==='linear-solve')return [
    {name:'A · 列主序输入 / Column-major',rows:[0,1,2].map(i=>[0,1,2].map(j=>input.matrix[j*3+i]))},
    {name:'x · 原生解 / Native solution',rows:s.solution.map(v=>[v])},
    {name:'Ax · 原生乘积 / Native product',rows:s.Ax.map(v=>[v])},
    {name:'b · 目标 / Target',rows:s.rhs.map(v=>[v])}];
  if(props.experiment.entry?.runtime?.case_id==='tensor-matmul')return [['A',s.a],['B',s.b],['A × B · 原生结果 / Native result',s.product]]
    .map(([name,values])=>({name,rows:[values.slice(0,2),values.slice(2,4)]}));
  return [];
});
const number=value=>Number(value.toPrecision(6));
</script>
<template>
  <div v-if="blocks.length" class="rcmg-matrix-receipt">
    <figure v-for="block in blocks" :key="block.name"><figcaption>{{ block.name }}</figcaption>
      <table><tbody><tr v-for="(row,i) in block.rows" :key="i"><td v-for="(value,j) in row" :key="j">{{ number(value) }}</td></tr></tbody></table>
    </figure>
  </div>
</template>
<style scoped>
.rcmg-matrix-receipt{display:flex;flex-wrap:wrap;gap:10px 24px;margin:16px 0}figure{margin:0}figcaption{font-size:10px;color:var(--vp-c-text-2)}table{display:table!important;margin:5px 0!important;font:12px/1.5 var(--vp-font-family-mono);border-left:2px solid var(--vp-c-divider);border-right:2px solid var(--vp-c-divider)}td{padding:5px 8px!important;border:0!important;text-align:right}tr{background:transparent!important;border:0!important}
</style>
