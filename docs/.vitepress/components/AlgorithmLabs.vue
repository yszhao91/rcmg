<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import catalog from '../../examples/catalog.json';
import { experiments, categories } from './experiments.mjs';
import AlgorithmLab from './AlgorithmLab.vue';
import RustExample from './RustExample.vue';
import AlgorithmCoverage from './AlgorithmCoverage.vue';
import StructureCoverage from './StructureCoverage.vue';
import PublicApiBrowser from './PublicApiBrowser.vue';
import { exampleDirectory } from './example_directory.mjs';

const ready = ref(false), query = ref(''), group = ref(''), mode = ref(''), topic=ref('');
const workflows = catalog.examples.filter(entry => entry.presentation_tier === 'workflow').sort((a,b)=>a.showcase_order-b.showcase_order);
const selected = ref(workflows[0].id), scope = ref('workflows'), directoryOpen=ref(false);
let media;
const resizeDirectory=()=>{directoryOpen.value=media.matches;};
const byEntry = new Map(experiments.map(experiment => [experiment.entry.id, experiment]));
const ordered = [...catalog.examples].sort((a, b) => Number(byEntry.has(b.id)) - Number(byEntry.has(a.id)));
const groups = computed(() => catalog.problem_groups || Object.entries(categories).map(([id, title]) => ({ id, title,
  module_ids: catalog.examples.filter(entry => entry.category === id).flatMap(entry => entry.modules) })));
const browseAll=computed(()=>scope.value==='all' || !!query.value || !!group.value || !!mode.value || !!topic.value);
const visible = computed(() => ordered.filter(entry => {
  const active = groups.value.find(item => item.id === group.value);
  return (browseAll.value || entry.presentation_tier === 'workflow')
    && (!active || entry.modules.some(module => active.module_ids.includes(module)))
    && (!mode.value || byEntry.has(entry.id) === (mode.value === 'web'))
    && (!topic.value || entry.scenario_group === topic.value)
    && (!query.value || `${entry.id} ${entry.title} ${entry.title_en || ''} ${entry.modules.join(' ')} ${(entry.rustdoc_paths||[]).join(' ')} ${(entry.structure_ids||[]).join(' ')}`.toLowerCase().includes(query.value.trim().toLowerCase()));
}));
const directory = computed(() => browseAll.value ? exampleDirectory(catalog,visible.value) : [{id:'workflows',title:'综合工作流',entries:workflows}]);
const entry = computed(() => catalog.examples.find(item => item.id === selected.value));
const activeExperiment = computed(() => byEntry.get(selected.value));
function select(item) {
  selected.value = item.id;
  if(ready.value && window.innerWidth<=720)directoryOpen.value=false;
  if (ready.value) history.replaceState(null, '', '#' + (byEntry.get(item.id)?.id || item.id));
}
function fromHash() {
  const hash = location.hash.slice(1);
  const matching = experiments.find(item => item.id === hash)?.entry || catalog.examples.find(item => item.id === hash);
  if (matching) {selected.value = matching.id;if(matching.presentation_tier!=='workflow')scope.value='all';}
}
function browse(value) {scope.value=value;query.value='';group.value='';mode.value='';topic.value='';if(value==='workflows' && entry.value.presentation_tier!=='workflow')select(workflows[0]);}
onMounted(() => { ready.value = true;media=window.matchMedia('(min-width:721px)');resizeDirectory();media.addEventListener('change',resizeDirectory); fromHash(); window.addEventListener('hashchange', fromHash); });
onUnmounted(() => {window.removeEventListener('hashchange', fromHash);media?.removeEventListener('change',resizeDirectory);});
</script>
<template>
  <div class="rcmg-example-browser">
    <aside class="rcmg-example-sidebar" aria-label="查找案例 / Find an example">
      <details class="rcmg-mobile-directory" :open="directoryOpen" @toggle.self="directoryOpen=$event.target.open"><summary>目录与筛选 / Browse examples</summary>
      <div class="rcmg-browse-scope"><button type="button" aria-label="综合演示 / Workflows" :aria-pressed="!browseAll" @click="browse('workflows')">综合演示 · {{ workflows.length }}</button>
        <button type="button" aria-label="全部实验 / All labs" :aria-pressed="browseAll" @click="browse('all')">全部实验 · {{ catalog.examples.length }}</button></div>
      <label>搜索案例 / Search<input v-model="query" :disabled="!ready" type="search" placeholder="名称、模块 / name, module" /></label>
      <details class="rcmg-filter-options"><summary>更多筛选 / More filters</summary><label>解决什么问题 / Capability<select v-model="group" :disabled="!ready"><option value="">全部问题 / All capabilities</option>
        <option v-for="item in groups" :key="item.id" :value="item.id">{{ item.title }} · {{ item.title_en || item.id }}</option></select></label>
      <label>演示方式 / Availability<select v-model="mode" :disabled="!ready"><option value="">全部入口 / All entries</option>
        <option value="web">可交互 WASM / Interactive</option><option value="source">Rust 源码 / Source examples</option></select></label>
      <label>重点示例 / Focus<select v-model="topic" :disabled="!ready"><option value="">全部主题 / All topics</option>
        <option v-for="item in catalog.scenario_groups || []" :key="item.id" :value="item.id">{{ item.title }} · {{ item.title_en }}</option></select></label>
      </details><p class="rcmg-list-count" role="status">{{ visible.length }} / {{ catalog.examples.length }} · 去重入口 / unique entries</p>
      <nav class="rcmg-example-list" aria-label="案例列表 / Examples">
        <details v-for="section in directory" :key="section.id" :data-example-group="section.id"
          :open="!!query || !!group || !!topic || section.entries.some(item => item.id === selected)">
          <summary>{{ section.title }} <small>{{ section.entries.length }}</small></summary>
        <button v-for="item in section.entries" :key="item.id" type="button" :data-select-example="item.id" :disabled="!ready"
          :aria-pressed="selected === item.id" @click="select(item)">
          <span>{{ item.title }}</span><small>{{ item.title_en }}</small><em v-if="!byEntry.has(item.id)">源码样例 / Source</em></button></details>
        <p v-if="!visible.length">没有匹配项 / No matching examples</p></nav></details>
    </aside>
    <main class="rcmg-example-content" aria-label="当前案例 / Selected example">
      <KeepAlive :max="catalog.examples.length">
        <AlgorithmLab v-if="activeExperiment" :key="activeExperiment.id" :experiment="activeExperiment" />
        <RustExample v-else :key="entry.id" :entry="entry" />
      </KeepAlive>
    </main>
  </div>
  <details class="rcmg-full-map"><summary>查全部条目与缺例 / Full inventory and missing examples</summary>
    <AlgorithmCoverage /><StructureCoverage /><PublicApiBrowser />
  </details>
</template>
