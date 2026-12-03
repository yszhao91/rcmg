<script setup>
import { computed, ref, watch } from 'vue';
import AlgorithmPreview from './AlgorithmPreview.vue';
const props = defineProps({ experiment: Object, value: Object });
const frames = computed(() => props.value?.output?.frames || []);
const selected = ref(0);
watch(() => props.value, () => { selected.value = Math.max(0, frames.value.length - 1); }, { immediate: true });
const active = computed(() => frames.value[selected.value]);
// 只选择同一份原回执中的快照；完整输入、结果及复制代码始终保持原值。
const visual = computed(() => active.value ? { input: props.value.input,
  output: { ...props.value.output, scene: active.value.scene } } : props.value);
</script>
<template>
  <div v-if="frames.length" class="rcmg-step-picker">
    <label>操作步骤 / Operation step
      <select v-model="selected" aria-label="操作步骤 / Operation step">
        <option v-for="(frame, index) in frames" :key="index" :value="index">{{ index + 1 }}. {{ frame.title }}</option>
      </select>
    </label>
    <p>同一场景范围与尺度；原始回执保留全部步骤。 / One scene extent and scale; all steps remain in the raw result.</p>
    <pre v-if="active?.summary" class="rcmg-step-summary">{{ JSON.stringify(active.summary, null, 2) }}</pre>
  </div>
  <AlgorithmPreview :experiment="experiment" :value="visual" />
</template>
<style scoped>
.rcmg-step-picker { padding: 10px 12px; border-bottom: 1px solid var(--vp-c-divider); font-size: 12px; }
.rcmg-step-picker select { max-width: 100%; margin-left: 8px; padding: 4px; border: 1px solid var(--vp-c-divider); }
.rcmg-step-picker p { margin: 4px 0; font-size: 11px; }
.rcmg-step-summary { max-height: 110px; overflow: auto; white-space: pre-wrap; }
</style>
