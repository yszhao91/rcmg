<script setup>
import { onMounted, ref, watch } from 'vue';
const props = defineProps({ code: { type: String, default: '' }, language: { type: String, default: 'ts' },
  label: { type: String, default: '完整调用 / Complete example' } });
const html = ref(''), ready = ref(false), message = ref('');
let revision = 0;
async function render() {
  const current = ++revision;
  html.value = '';
  if (!ready.value) return;
  try {
    const { highlight } = await import('./highlight.mjs');
    const result = await highlight(props.code, props.language);
    if (current === revision) html.value = result;
  } catch { if (current === revision) message.value = '高亮加载失败，原代码仍可复制 / Highlight unavailable'; }
}
async function copy() {
  try { await navigator.clipboard.writeText(props.code); message.value = '已复制 / Copied'; }
  catch { message.value = '剪贴板不可用，请选择代码复制 / Select the code to copy'; }
}
onMounted(() => { ready.value = true; render(); });
watch([() => props.code, () => props.language], render);
</script>
<template>
  <section class="rcmg-code" :aria-label="label">
    <div class="rcmg-code-header"><span>{{ label }} · {{ language.toUpperCase() }}</span>
      <button type="button" :disabled="!ready || !code" @click="copy">复制 / Copy</button></div>
    <div v-if="html" class="rcmg-code-highlight" v-html="html" />
    <pre v-else tabindex="0"><code>{{ code }}</code></pre>
    <span class="rcmg-copy-status" role="status" aria-live="polite">{{ message }}</span>
  </section>
</template>
