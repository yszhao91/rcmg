<script setup>
import {computed} from 'vue';
import {withBase} from 'vitepress';
import catalog from '../../examples/catalog.json';
import {experiments} from './experiments.mjs';
import {examplePath,scenarios,scenarioTitle} from '../example_routes.mjs';
import AlgorithmLab from './ExperimentLab.vue';
import RustExample from './RustExample.vue';
import SweepComparison from './SweepComparison.vue';
const props=defineProps({entryId:String,scenarioId:String});
const entry=computed(()=>catalog.examples.find(e=>e.id===props.entryId));
const choices=computed(()=>scenarios(entry.value));
const selected=computed(()=>choices.value.find(s=>s.id===props.scenarioId));
const base=computed(()=>experiments.find(e=>e.entry.id===props.entryId));
const comparison=computed(()=>!selected.value&&entry.value.runtime?.case_id==='cad-space-sweep');
const experiment=computed(()=>{
 if(!selected.value)return base.value;
 return {...base.value,id:base.value.id+'--'+selected.value.id,title:scenarioTitle(entry.value,selected.value),
  scenario:selected.value,presets:{[selected.value.preset]:entry.value.runtime.presets[selected.value.preset]}};
});
</script>
<template>
 <article class="rcmg-single-example" :data-example-page="entryId" :data-input-scenario="scenarioId||''">
  <nav class="example-breadcrumb" aria-label="示例路径"><a :href="withBase('/examples.html')">算法示例</a><template v-if="selected"> / <a :href="withBase(examplePath(entry))">{{entry.title}}</a></template></nav>
  <h1>{{scenarioTitle(entry,selected)}}</h1>
  <SweepComparison v-if="comparison" />
  <p v-else-if="entry.runtime?.case_id==='cad-sweep'">
    <a :href="withBase('/examples/showcase-cad-space-sweep.html')">比较空间转角与平面接头</a>
  </p>
  <p v-if="entry.runtime?.case_id==='solid-boolean'" class="flange-link"><a :href="withBase('/examples/showcase-boolean-flange.html')">复杂 3D 布尔 · 齿形法兰与复合刀具 →</a></p>
  <AlgorithmLab v-if="!selected&&entry.runtime?.case_id==='boolean-flange'" :key="experiment.id" :experiment="experiment" standalone />
  <template v-if="!selected&&choices.length">
   <h2 v-if="comparison">逐项查看参数与源码</h2>
   <template v-else><p>{{entry.description}}</p><p v-if="entry.runtime?.case_id!=='boolean-flange'" class="scenario-note">选择一个具体例子。下面是同一算法入口的不同输入情形，各自独立打开；不计作新增算法。</p></template>
   <ul class="scenario-links"><li v-for="scenario in choices" :key="scenario.id"><a :href="withBase(examplePath(entry,scenario))">{{scenario.preset}}</a><p v-if="scenario.goal">{{scenario.goal}}</p></li></ul>
  </template>
  <AlgorithmLab v-else-if="experiment" :key="experiment.id" :experiment="experiment" standalone />
  <RustExample v-else :entry="entry" standalone />
 </article>
</template>
<style scoped>
.example-breadcrumb{font-size:12px;color:var(--vp-c-text-2);margin-bottom:14px}.rcmg-single-example>h1{text-wrap:balance;font-size:24px;line-height:1.4;margin-bottom:16px}
.scenario-note{color:var(--vp-c-text-2);font-size:13px}.scenario-links{list-style:none;padding:0;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:0 24px}.scenario-links li{margin:0;padding:12px 0;border-bottom:1px solid var(--vp-c-divider)}.scenario-links a{font-size:14px;font-weight:600}.scenario-links p{font-size:12px;color:var(--vp-c-text-2);margin:4px 0;line-height:1.5}
@media(max-width:640px){.scenario-links{grid-template-columns:minmax(0,1fr)}}
</style>
