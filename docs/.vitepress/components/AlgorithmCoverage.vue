<script setup>
// 能力归属直接读取 Rust 注册表，示例关系只读原 catalog；不建立第二份算法清单。
import { computed, onMounted, ref } from 'vue';
import catalog from '../../examples/catalog.json';
import { loadShowcase } from './showcase.mjs';
const rows = ref([]), error = ref(''), query = ref(''), missing = ref(false);
const examples = id => catalog.examples.filter(entry => entry.capability_ids?.includes(id));
const interactive = entry => entry.kind === 'web_lab';
const visible = computed(() => rows.value.filter(row => (!missing.value || !examples(row.id).some(interactive))
  && `${row.id} ${row.owner} ${row.path}`.toLowerCase().includes(query.value.trim().toLowerCase())));
const demonstrated = computed(() => rows.value.filter(row => examples(row.id).some(interactive)).length);
onMounted(async () => {
  try {
    const api = await loadShowcase();
    const values = JSON.parse(api.capabilityCatalog());
    const ids = new Set(values.map(row => row.id));
    if (!values.length || ids.size !== values.length) throw new Error('Invalid Rust capability registry');
    for (const entry of catalog.examples) for (const id of entry.capability_ids || []) {
      if (!ids.has(id)) throw new Error(`${entry.id}: unknown capability ${id}`);
    }
    rows.value = values;
  } catch (cause) { error.value = String(cause); }
});
</script>
<template>
  <details class="rcmg-coverage" :data-capabilities="rows.length" :data-demonstrated="demonstrated">
    <summary>全库能力与示例缺口 / Capability coverage · {{ rows.length || '…' }} 类注册能力，{{ demonstrated }} 类有交互示例</summary>
    <p>能力条目来自原 Rust 注册表。注册不代表实现完成；一个示例也不代表该类全部算法已演示或达到生产要求。<br />
      Registered families are not implementation certification. A representative case does not cover every algorithm in its family.</p>
    <p v-if="error" role="alert">能力表加载失败 / Failed to load: {{ error }}</p>
    <div class="rcmg-filters">
      <label>查能力或所属库 / Search<input v-model="query" type="search" placeholder="owner, capability, path" /></label>
      <label><input v-model="missing" type="checkbox" /> 仅缺少交互示例 / Without interactive examples</label>
    </div>
    <p role="status">{{ visible.length }} / {{ rows.length }} · {{ rows.length - demonstrated }} 类尚无交互示例 / without interactive examples</p>
    <div class="rcmg-coverage-table" tabindex="0" aria-label="全库能力表 / Capability table">
      <table><thead><tr><th>能力 / Family</th><th>唯一归属 / Owner</th><th>实际示例 / Examples</th></tr></thead>
        <tbody><tr v-for="row in visible" :key="row.id" :data-capability="row.id">
          <td><strong>{{ row.id }}</strong><small>{{ row.path }}</small></td>
          <td><a :href="`https://github.com/yszhao91/rcmg/tree/HEAD/crates/${row.owner}`">{{ row.owner }}</a></td>
          <td><template v-if="examples(row.id).length"><a v-for="entry in examples(row.id)" :key="entry.id"
            :href="`#${entry.visual_url?.split('#')[1] || entry.id}`">{{ entry.title }} · {{ interactive(entry) ? 'WASM' : 'Rust source' }}</a></template>
            <span v-else>缺少直接示例 / No direct example</span></td>
        </tr></tbody>
      </table>
    </div>
  </details>
</template>
