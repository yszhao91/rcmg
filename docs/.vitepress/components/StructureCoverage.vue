<script setup>
import { computed, onMounted, ref } from 'vue';
import { loadShowcase } from './showcase.mjs';
import catalog from '../../examples/catalog.json';
const index = ref({families:[],backends:[]}), error = ref(''), query = ref(''), state = ref('');
const rows = computed(()=>index.value.backends.filter(row=>(!state.value || (state.value==='implemented' ? row.implementation : !row.implementation))
  && `${row.title} ${row.id} ${row.implementation||''} ${row.owner} ${row.workload}`.toLowerCase().includes(query.value.trim().toLowerCase())));
const implemented = computed(()=>index.value.backends.filter(row=>row.implementation).length);
const related = row=>catalog.examples.filter(entry=>entry.structure_ids?.includes(row.id));
onMounted(async()=>{try{
  index.value=JSON.parse((await loadShowcase()).structureCatalog());
  for(const entry of catalog.examples)for(const id of entry.structure_ids||[]) {
    if(!index.value.backends.some(row=>row.id===id))throw new Error(`${entry.id}: unknown structure ${id}`);
  }
}catch(cause){error.value=String(cause)}});
</script>
<template>
  <details class="rcmg-coverage rcmg-structure-map" :data-structures="index.backends.length">
    <summary>逐项结构目录 / Structure map · {{ index.families.length }} 族 / {{ index.backends.length }} 后端条目</summary>
    <p>{{ implemented }} 项绑定实现类型，{{ index.backends.length-implemented }} 项未绑定；原登记的 Available/Experimental/Planned 保留，不能当作本轮验收。此目录也不是全部算法清单。<br />
      Implementation bindings and registry states are separate from accepted examples. This is not the complete algorithm inventory.</p>
    <p v-if="error" role="alert">目录加载失败 / Failed: {{ error }}</p>
    <div class="rcmg-filters"><label>查具体结构 / Search<input v-model="query" type="search" /></label>
      <label>实现绑定 / Implementation<select v-model="state"><option value="">全部 / All</option><option value="implemented">已绑定类型 / Bound</option><option value="planned">未绑定 / Unbound</option></select></label></div>
    <p role="status">{{ rows.length }} / {{ index.backends.length }}</p>
    <div class="rcmg-coverage-table"><table><thead><tr><th>具体结构 / Backend</th><th>唯一归属与实现 / Owner</th><th>原状态与用途 / Registry</th><th>直接用法 / Usage</th></tr></thead>
      <tbody><tr v-for="row in rows" :key="row.owner+row.id" :data-structure="row.id"><td><strong>{{ row.title }}</strong><small>{{ row.id }}</small></td>
        <td><a :href="`https://github.com/yszhao91/rcmg/tree/HEAD/crates/${row.owner}`">{{ row.owner }}</a><small>{{ row.implementation||'尚无绑定实现 / Unbound' }}</small></td>
        <td>{{ row.maturity }}<small>{{ row.workload }}</small></td><td><template v-if="related(row).length"><a v-for="entry in related(row)" :key="entry.id" :href="'#'+entry.visual_url.split('#')[1]">{{ entry.title }}</a></template><span v-else>缺少直接示例 / No direct example</span></td></tr></tbody></table></div>
  </details>
</template>
