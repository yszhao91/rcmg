<script setup>
// 公开路径来自编译器 Rustdoc；相关示例导航继续读取唯一 catalog。
import { computed, ref } from 'vue';
import { withBase } from 'vitepress';
import catalog from '../../examples/catalog.json';
const query = ref(''), kind = ref(''), page = ref(0);
const index = ref({items:[]}), error = ref('');
let pending;
async function loadIndex(event) {
  if (!event.target.open || index.value.items.length) return;
  try {
    const value = await (pending ||= import('../generated/public_api.json'));
    if (!value.default.items?.length) throw new Error('Empty public API index');
    index.value = value.default; error.value = '';
  } catch (cause) { error.value = String(cause); pending = undefined; }
}
const labels = {struct:'结构 / Struct',enum:'枚举 / Enum',fn:'函数 / Function',trait:'接口 / Trait',type:'别名 / Alias',constant:'常量 / Constant',macro:'宏 / Macro',union:'联合 / Union'};
const related = row => catalog.examples.filter(entry => entry.rustdoc_paths?.includes(row.id));
const filtered = computed(() => index.value.items.filter(row => (!kind.value || row.kind === kind.value)
  && row.name.toLowerCase().includes(query.value.trim().toLowerCase())));
const current = computed(() => filtered.value.slice(page.value*50,(page.value+1)*50));
</script>
<template>
  <details class="rcmg-coverage rcmg-api-map" :data-public-paths="index.items.length" @toggle="loadIndex">
    <summary>具体类型与函数入口 / Public API map · {{ index.items.length || '展开检索 / Expand' }}</summary>
    <p v-if="error" role="alert">公开入口加载失败 / Load failed: {{ error }}</p>
    <p>从本次资源阶段根库 façade 的 Rustdoc 生成，包含别名、错误和辅助类型，不能算成算法数量。方法继续在各类型文档中查阅。
      相关用法不代表该类型所有方法已演示；没有用法链接的具体条目仍待补例。<br />
      Root-facade Rustdoc paths, including aliases and helpers. Not an algorithm count. Related usage does not demonstrate every method.</p>
    <div class="rcmg-filters"><label>搜索具体名称 / Search<input v-model="query" type="search" @input="page=0" /></label>
      <label>条目类型 / Kind<select v-model="kind" @change="page=0"><option value="">全部 / All</option><option v-for="(label,key) in labels" :key="key" :value="key">{{ label }}</option></select></label></div>
    <p role="status">{{ filtered.length }} 个匹配路径 · {{ page+1 }} / {{ Math.max(1,Math.ceil(filtered.length/50)) }}</p>
    <div class="rcmg-coverage-table"><table><thead><tr><th>具体入口 / Item</th><th>类型 / Kind</th><th>已有用法 / Related usage</th></tr></thead>
      <tbody><tr v-for="row in current" :key="row.id" :data-public-item="row.id"><td><a :href="withBase('/api/rcmg/'+row.id)">{{ row.name }}</a></td>
        <td>{{ labels[row.kind] }}</td><td><template v-if="related(row).length"><a v-for="entry in related(row)" :key="entry.id" :href="'#'+(entry.visual_url?.split('#')[1]||entry.id)">{{ entry.title }}</a></template>
          <span v-else>缺少关联示例 / No linked example</span></td></tr></tbody></table></div>
    <div class="rcmg-actions"><button type="button" :disabled="page===0" @click="page--">上一页 / Previous</button>
      <button type="button" :disabled="(page+1)*50>=filtered.length" @click="page++">下一页 / Next</button>
      <a :href="withBase('/api/rcmg/all.html')">原编译文档 / Original Rustdoc ↗</a></div>
  </details>
</template>
