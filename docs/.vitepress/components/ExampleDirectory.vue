<script setup>
import { computed, onMounted, ref } from 'vue';
import { withBase } from 'vitepress';
import catalog from '../../examples/catalog.json';
import { exampleDirectory } from './example_directory.mjs';
const query = ref('');
const ready = ref(false);
onMounted(()=>{ready.value=true;});
const groups = computed(() => exampleDirectory(catalog, catalog.examples.filter(entry =>
  `${entry.title} ${entry.title_en || ''} ${entry.modules.join(' ')}`.toLowerCase().includes(query.value.trim().toLowerCase()))));
const href = entry => withBase(entry.visual_url ? '/labs.html#' + entry.visual_url.split('#')[1] : '/labs.html#' + entry.id);
</script>
<template>
  <div class="rcmg-directory">
    <label>查找示例 / Find examples<input v-model="query" :disabled="!ready" type="search" placeholder="名称或模块 / Name or module" /></label>
    <nav class="rcmg-directory-jumps" aria-label="示例分类 / Example categories">
      <a v-for="group in groups" :key="group.id" :href="'#examples-' + group.id">{{ group.title }} <small>{{ group.entries.length }}</small></a>
    </nav>
    <section v-for="group in groups" :id="'examples-' + group.id" :key="group.id" class="rcmg-directory-group">
      <h2>{{ group.title }} <small>{{ group.title_en }}</small></h2><p>{{ group.description }}</p>
      <ul><li v-for="entry in group.entries" :key="entry.id">
        <a :href="href(entry)">{{ entry.title }}<small>{{ entry.title_en }}</small></a>
        <span>{{ entry.presentation_tier === 'workflow' ? '综合 / Workflow' : entry.kind === 'web_lab' ? '单项 / Atomic' : '源码 / Source' }}</span>
      </li></ul>
    </section>
    <p v-if="!groups.length" role="status">没有匹配案例 / No matches</p>
  </div>
</template>
<style scoped>
.rcmg-directory>label{display:grid;gap:8px;font-size:13px}.rcmg-directory input{padding:8px 12px;border:1px solid var(--vp-c-divider);border-radius:5px}
.rcmg-directory-jumps{display:flex;flex-wrap:wrap;gap:8px;margin:20px 0}.rcmg-directory-jumps a{border:1px solid var(--vp-c-divider);border-radius:5px;padding:4px 10px;font-size:12px}
.rcmg-directory-group{scroll-margin-top:80px}.rcmg-directory-group h2 small{display:block;font-size:13px;color:var(--vp-c-text-2);font-weight:400}
.rcmg-directory-group>p{font-size:13px;color:var(--vp-c-text-2)}.rcmg-directory-group ul{padding:0;list-style:none;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:0 20px}
.rcmg-directory-group li{display:flex;justify-content:space-between;align-items:center;gap:8px;padding:9px 0;border-bottom:1px solid var(--vp-c-divider);font-size:13px;margin:0}
.rcmg-directory-group li small{display:block;font-size:11px;color:var(--vp-c-text-2)}.rcmg-directory-group li span{font-size:10px;white-space:nowrap;color:var(--vp-c-text-2)}
@media(max-width:600px){.rcmg-directory-group ul{grid-template-columns:minmax(0,1fr)}}
</style>
