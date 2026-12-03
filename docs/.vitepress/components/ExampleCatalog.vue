<script setup>
import { computed, onMounted, ref } from 'vue';
import { withBase } from 'vitepress';
import catalog from '../../examples/catalog.json';

const query = ref(''), category = ref(''), stage = ref('');
// SSR 尚未接管交互时禁用控件，避免用户输入被首次 hydration 覆盖。
const ready = ref(false);
onMounted(() => { ready.value = true; });
const stages = { rust_compile: 'Rust 编译', rust_native: 'Rust 运行', wasm_compile: 'WASM 编译',
  wasm_run: 'WASM 运行', visual_interaction: '交互', pages_online: '线上' };
const states = { not_verified: '待验', passed: '通过', failed: '失败', blocked: '阻碍', not_applicable: '不适用' };
const categories = [...new Set(catalog.examples.map(e => e.category))];
const visible = computed(() => catalog.examples.filter(e => (!category.value || e.category === category.value)
  && (!query.value || JSON.stringify(e).toLowerCase().includes(query.value.trim().toLowerCase()))
  && (!stage.value || e.checks[stage.value].status === 'passed')));
const source = entry => 'https://github.com/yszhao91/rcmg/blob/HEAD/' + (entry.exported_source || entry.source.path);
const visual = entry => withBase('/labs.html#' + entry.visual_url.split('#')[1]);
</script>
<template>
  <p>{{ catalog.examples.length }} 个示例入口，{{ catalog.capability_groups.length }} 个子库。状态仅覆盖对应证据与输入，数量不是全库完成率。</p>
  <div class="rcmg-filters" :aria-busy="!ready">
    <label>搜索<input v-model="query" :disabled="!ready" type="search" placeholder="名称、模块、数据结构" /></label>
    <label>分类<select v-model="category" :disabled="!ready"><option value="">全部分类</option><option v-for="name in categories" :key="name">{{ name }}</option></select></label>
    <label>已验阶段<select v-model="stage" :disabled="!ready"><option value="">全部状态</option><option v-for="(label, key) in stages" :key="key" :value="key">{{ label }}</option></select></label>
  </div>
  <p role="status">显示 {{ visible.length }} / {{ catalog.examples.length }} 个示例</p>
  <article v-for="entry in visible" :key="entry.id" class="rcmg-entry" :data-example="entry.id">
    <h2>{{ entry.title }}</h2><p>{{ entry.category }} · {{ entry.modules.join(' / ') }}</p>
    <p v-if="entry.description">{{ entry.description }}</p>
    <div class="rcmg-badges"><span v-for="(label, key) in stages" :key="key" :data-state="entry.checks[key].status"
      :title="entry.checks[key].scope">{{ label }}：{{ states[entry.checks[key].status] }}</span></div>
    <p>{{ entry.web_adaptation }}</p>
    <p><a :href="source(entry)">原源码</a><template v-if="entry.visual_url"> · <a :href="visual(entry)">操作实验</a></template></p>
    <details><summary>验证范围与原始证据</summary><pre tabindex="0">{{ JSON.stringify(entry.checks, null, 2) }}</pre></details>
  </article>
  <h2>数据结构与算法归属</h2>
  <article v-for="group in catalog.capability_groups" :key="group.id" class="rcmg-entry" :data-module="group.id">
    <h3>{{ group.id }} · {{ group.title }}</h3><p>数据：{{ group.data_structures }}</p>
    <p>算法：{{ group.algorithm_entrypoints }}</p><p>{{ group.gap }}</p>
    <a :href="source(group)">模块源码</a>
  </article>
</template>
