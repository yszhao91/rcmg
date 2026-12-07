<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { useRouter } from 'vitepress';
import catalog from '../../examples/catalog.json';
import { experiments, categories } from './experiments.mjs';
import AlgorithmLab from './AlgorithmLab.vue';
import RustExample from './RustExample.vue';
import AlgorithmCoverage from './AlgorithmCoverage.vue';
import StructureCoverage from './StructureCoverage.vue';
import PublicApiBrowser from './PublicApiBrowser.vue';
import { exampleDirectory } from './example_directory.mjs';

const ready = ref(false), query = ref(''), group = ref(''), mode = ref(''), topic=ref('');
const selected = ref('showcase-constraint-system-rectangle'), directoryOpen=ref(false);
const router=useRouter();
let media, pagePath, previousPageLoad;
const resizeDirectory=()=>{directoryOpen.value=media.matches;};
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
const directory = computed(() => exampleDirectory(catalog,visible.value));
const entry = computed(() => catalog.examples.find(item => item.id === selected.value));
const activeExperiment = computed(() => byEntry.get(selected.value));
function select(item) {
  selected.value = item.id;
  if(ready.value && window.innerWidth<=720)directoryOpen.value=false;
  // URL和历史由原VitePress链接路由持有；不能再push一次导致后退停在同一个案例。
}
function fromHash() {
  const hash = location.hash.slice(1);
  const matching = experiments.find(item => item.id === hash)?.entry || catalog.examples.find(item => item.id === hash);
  selected.value = matching?.id || 'showcase-constraint-system-rectangle';
}
async function preserveCase(href) {
  if(await previousPageLoad?.(href) === false)return false;
  if(new URL(href,location.origin).pathname !== pagePath)return;
  // 原路由公开hook阻止同页hash回退重装；输入仍只由原KeepAlive组件持有。
  fromHash();return false;
}
onMounted(() => { ready.value = true;pagePath=location.pathname;previousPageLoad=router.onBeforePageLoad;router.onBeforePageLoad=preserveCase;media=window.matchMedia('(min-width:721px)');resizeDirectory();media.addEventListener('change',resizeDirectory); fromHash(); window.addEventListener('hashchange', fromHash); });
onUnmounted(() => {if(router.onBeforePageLoad===preserveCase)router.onBeforePageLoad=previousPageLoad;window.removeEventListener('hashchange', fromHash);media?.removeEventListener('change',resizeDirectory);});
</script>
<template>
  <div class="rcmg-example-browser">
    <aside class="rcmg-example-sidebar" aria-label="查找案例 / Find an example">
      <details class="rcmg-mobile-directory" :open="directoryOpen" @toggle.self="directoryOpen=$event.target.open"><summary>目录与筛选 / Browse examples</summary>
      <label>查找案例 / Find an example<input v-model="query" :disabled="!ready" type="search" name="example-search" autocomplete="off" placeholder="名称、算法或模块…" /></label>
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
        <a v-for="item in section.entries" :key="item.id" :data-select-example="item.id"
          :href="'#' + (byEntry.get(item.id)?.id || item.id)" :title="item.title_en"
          :aria-current="selected === item.id ? 'page' : undefined"
          @click="!$event.ctrlKey && !$event.metaKey && !$event.shiftKey && select(item)">
          <span>{{ item.title }}</span><em v-if="!byEntry.has(item.id)">源码 / Source</em></a></details>
        <p v-if="!visible.length">没有匹配项 / No matching examples</p></nav></details>
    </aside>
    <section class="rcmg-example-content" aria-label="当前案例 / Selected example">
      <KeepAlive :max="catalog.examples.length">
        <AlgorithmLab v-if="activeExperiment" :key="activeExperiment.id" :experiment="activeExperiment" />
        <RustExample v-else :key="entry.id" :entry="entry" />
      </KeepAlive>
    </section>
  </div>
  <details class="rcmg-full-map"><summary>查全部条目与缺例 / Full inventory and missing examples</summary>
    <AlgorithmCoverage /><StructureCoverage /><PublicApiBrowser />
  </details>
</template>
