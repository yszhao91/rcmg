<script setup>
import {computed} from 'vue';
import {inputChanges,shortLabel} from './input_fields.mjs';
import {resultFacts} from './lab_guides.mjs';
const props=defineProps({current:Object,previous:Object});
const changes=computed(()=>props.previous&&props.current?inputChanges(props.previous.input,props.current.input):[]);
const metrics=computed(()=>resultFacts(props.current?.output?.summary).slice(0,4).map(fact=>({...fact,before:resultFacts(props.previous?.output?.summary).find(old=>old.label===fact.label)?.value})));
const pretty=value=>typeof value==='number'?Number(value.toPrecision(7)):value===undefined?'—':String(value);
</script>
<template>
 <div v-if="current" class="change-feedback" role="status" aria-live="polite">
  <div class="changed-input" v-if="changes.length"><strong>刚才改变了</strong><span v-for="item in changes.slice(0,2)" :key="item.path">{{item.label}}：{{pretty(item.before)}} → <b>{{pretty(item.after)}}</b></span><small v-if="changes.length>2">另 {{changes.length-2}} 项</small></div>
  <div class="changed-metrics" v-if="metrics.length"><span v-for="fact in metrics" :key="fact.label"><small>{{shortLabel(fact.label)}}</small><strong><del v-if="fact.before!==undefined&&fact.before!==fact.value">{{pretty(fact.before)}} → </del>{{pretty(fact.value)}}</strong></span></div>
  <p v-if="!changes.length&&!metrics.length">调整右侧参数，直接观察图形变化。</p>
 </div>
</template>
<style scoped>
.change-feedback{padding:6px 0 10px;font-size:12px}.changed-input{display:flex;flex-wrap:wrap;gap:5px 14px;margin-bottom:5px;color:var(--vp-c-text-2)}.changed-input>strong{color:var(--vp-c-brand-1)}.changed-metrics{display:flex;flex-wrap:wrap;gap:8px 24px}.changed-metrics span{display:inline-flex;align-items:baseline;gap:7px}.changed-metrics small{color:var(--vp-c-text-2)}.changed-metrics strong{font-size:15px;font-variant-numeric:tabular-nums}.changed-metrics del{text-decoration:none;color:var(--vp-c-text-3);font-size:12px;font-weight:400}.change-feedback p{margin:0;font-size:12px}
</style>
