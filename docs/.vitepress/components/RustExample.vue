<script setup>
import SourceCode from './SourceCode.vue';
import sources from '../generated/example_sources.json';
import {withBase} from 'vitepress';
defineProps({ entry: { type: Object, required: true },standalone:Boolean });
const stateLabels = { passed: '通过 / Passed', not_verified: '待验 / Unverified', failed: '失败 / Failed',
  blocked: '阻碍 / Blocked', not_applicable: '不适用 / N/A' };
</script>
<template>
  <section class="rcmg-rust-example" :data-source-example="entry.id">
    <h2 v-if="!standalone">{{ entry.title }}</h2><p><code>{{ entry.id }}</code> · {{ entry.modules.join(' / ') }}</p>
    <p class="rcmg-domain-notice">此入口展示原始 Rust 示例，尚无当前页面可运行的 WASM 适配。<br />Original Rust example; this page does not claim an interactive Web port.</p>
    <div class="rcmg-badges"><span>Rust 编译 / Compile: {{ stateLabels[entry.checks.rust_compile.status] }}</span>
      <span>Rust 运行 / Runtime: {{ stateLabels[entry.checks.rust_native.status] }}</span>
      <span>Web: {{ stateLabels[entry.checks.wasm_run.status] }}</span></div>
    <p>{{ entry.web_adaptation }}</p>
    <SourceCode :code="sources[entry.id].code" :language="sources[entry.id].language" label="实际源文件 / Original source" />
    <p><a :href="sources[entry.id].url">GitHub 原文件 / Source ↗</a> · <a :href="withBase('/catalog.html')">完整证据 / Evidence</a></p>
  </section>
</template>
