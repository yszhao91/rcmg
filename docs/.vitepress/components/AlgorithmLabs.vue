<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import catalog from '../../examples/catalog.json';
import { experiments, categories } from './experiments.mjs';
import AlgorithmLab from './AlgorithmLab.vue';
import RustExample from './RustExample.vue';
import AlgorithmCoverage from './AlgorithmCoverage.vue';
import StructureCoverage from './StructureCoverage.vue';
import PublicApiBrowser from './PublicApiBrowser.vue';

const ready = ref(false), query = ref(''), group = ref(''), mode = ref(''), topic=ref('');
const selected = ref(experiments[0].entry.id);
const byEntry = new Map(experiments.map(experiment => [experiment.entry.id, experiment]));
const ordered = [...catalog.examples].sort((a, b) => Number(byEntry.has(b.id)) - Number(byEntry.has(a.id)));
const groups = computed(() => catalog.problem_groups || Object.entries(categories).map(([id, title]) => ({ id, title,
  module_ids: catalog.examples.filter(entry => entry.category === id).flatMap(entry => entry.modules) })));
const visible = computed(() => ordered.filter(entry => {
  const active = groups.value.find(item => item.id === group.value);
  return (!active || entry.modules.some(module => active.module_ids.includes(module)))
    && (!mode.value || byEntry.has(entry.id) === (mode.value === 'web'))
    && (!topic.value || entry.scenario_group === topic.value)
    && (!query.value || `${entry.id} ${entry.title} ${entry.title_en || ''} ${entry.modules.join(' ')} ${(entry.rustdoc_paths||[]).join(' ')} ${(entry.structure_ids||[]).join(' ')}`.toLowerCase().includes(query.value.trim().toLowerCase()));
}));
const entry = computed(() => catalog.examples.find(item => item.id === selected.value));
const activeExperiment = computed(() => byEntry.get(selected.value));
function select(item) {
  selected.value = item.id;
  if (ready.value) history.replaceState(null, '', '#' + (byEntry.get(item.id)?.id || item.id));
}
function fromHash() {
  const hash = location.hash.slice(1);
  const matching = experiments.find(item => item.id === hash)?.entry || catalog.examples.find(item => item.id === hash);
  if (matching) selected.value = matching.id;
}
onMounted(() => { ready.value = true; fromHash(); window.addEventListener('hashchange', fromHash); });
onUnmounted(() => window.removeEventListener('hashchange', fromHash));
</script>
<template>
  <div class="rcmg-browser-summary"><span>{{ catalog.examples.length }} 个原始入口 / source entries</span>
    <span>{{ experiments.length }} 个交互案例 / interactive cases</span><a href="./catalog.html">逐项状态 / Evidence ↗</a></div>
  <details class="rcmg-full-map"><summary>查全部条目与缺例 / Full inventory and missing examples</summary>
    <AlgorithmCoverage /><StructureCoverage /><PublicApiBrowser />
  </details>
  <div class="rcmg-example-browser">
    <aside class="rcmg-example-sidebar" aria-label="查找案例 / Find an example">
      <label>搜索案例 / Search<input v-model="query" :disabled="!ready" type="search" placeholder="名称、模块 / name, module" /></label>
      <label>解决什么问题 / Capability<select v-model="group" :disabled="!ready"><option value="">全部问题 / All capabilities</option>
        <option v-for="item in groups" :key="item.id" :value="item.id">{{ item.title }} · {{ item.title_en || item.id }}</option></select></label>
      <label>演示方式 / Availability<select v-model="mode" :disabled="!ready"><option value="">全部入口 / All entries</option>
        <option value="web">可交互 WASM / Interactive</option><option value="source">Rust 源码 / Source examples</option></select></label>
      <label>重点示例 / Focus<select v-model="topic" :disabled="!ready"><option value="">全部主题 / All topics</option>
        <option v-for="item in catalog.scenario_groups || []" :key="item.id" :value="item.id">{{ item.title }} · {{ item.title_en }}</option></select></label>
      <p class="rcmg-list-count" role="status">{{ visible.length }} / {{ catalog.examples.length }} · 去重入口 / unique entries</p>
      <nav class="rcmg-example-list" aria-label="案例列表 / Examples">
        <button v-for="item in visible" :key="item.id" type="button" :data-select-example="item.id" :disabled="!ready"
          :aria-pressed="selected === item.id" @click="select(item)">
          <span>{{ item.title }}</span><small>{{ item.id }}</small><em>{{ byEntry.has(item.id) ? '● WASM' : 'Rust source' }}</em></button>
        <p v-if="!visible.length">没有匹配项 / No matching examples</p></nav>
    </aside>
    <main class="rcmg-example-content" aria-label="当前案例 / Selected example">
      <KeepAlive :max="catalog.examples.length">
        <AlgorithmLab v-if="activeExperiment" :key="activeExperiment.id" :experiment="activeExperiment" />
        <RustExample v-else :key="entry.id" :entry="entry" />
      </KeepAlive>
    </main>
  </div>
</template>
