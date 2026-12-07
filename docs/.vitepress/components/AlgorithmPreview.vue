<script setup>
import { ref, watch, onMounted, onActivated, onDeactivated, onBeforeUnmount } from 'vue';
import { spatialCases } from './view_data.mjs';
const props = defineProps({ experiment: Object, value: Object });
const emit = defineEmits(['error']);
const host = ref(), failure = ref('');
let view, canvas, active = false, generation = 0;
const spatial = spatialCases.has(props.experiment.id) || props.experiment.renderer === 'three';
function dispose() {
  generation++; view?.dispose(); view = undefined;
  canvas?.remove(); canvas = undefined;
}
async function render() {
  const revision = ++generation;
  if (!active || !host.value) return;
  failure.value = '';
  if (!props.value) { dispose(); return; }
  try {
    const backend = spatial ? await import('./three_view.mjs') : null;
    if (!active || revision !== generation) return;
    if (!canvas) {
      canvas = document.createElement('canvas'); canvas.width = 720; canvas.height = 400;
      canvas.setAttribute('role', 'img'); canvas.setAttribute('aria-label', props.experiment.title);
      canvas.tabIndex = 0; host.value.append(canvas);
      if (backend) view = backend.createThreeView(canvas, host.value, props.experiment.upAxis,props.experiment.entry?.view_frame);
    }
    if (spatial) view.update(props.experiment.id, props.value.input, props.value.output);
    else props.experiment.draw(canvas, props.value.input, props.value.output);
  } catch (error) {
    dispose(); failure.value = String(error); emit('error', error);
  }
}
const activate = () => { active = true; render(); };
onMounted(activate); onActivated(activate);
onDeactivated(() => { active = false; dispose(); });
onBeforeUnmount(() => { active = false; dispose(); });
watch(() => props.value, render, { flush: 'post' });
</script>
<template>
  <div class="rcmg-visual" :data-preview-state="failure ? 'error' : value ? 'ready' : 'empty'">
    <div ref="host" class="rcmg-visual-host" />
    <p v-if="failure" role="alert">预览失败 / Preview failed: {{ failure }}</p>
    <div v-if="spatial" class="rcmg-visual-help">
      <span>三维拖动旋转 · 二维拖动平移 · 滚轮缩放 / 3D orbit · 2D pan · Zoom</span>
      <button type="button" :disabled="!value" @click="view?.reset()">重置视角 / Reset view</button>
      <details><summary>图形说明 / About this view</summary><small>Three.js 仅显示；中性色面用于辨认形体，彩色线表达本例数据；坐标归一不改写原结果。<br />Display only. Neutral surfaces and native line data; original coordinates and results remain unchanged.</small></details>
    </div>
  </div>
</template>
<style scoped>
.rcmg-visual-host { position:relative; width: 100%; aspect-ratio: 1.8; min-height: 210px; overflow: hidden; }
.rcmg-visual-host :deep(.rcmg-point-labels) { position:absolute;inset:0;pointer-events:none;overflow:hidden; }
.rcmg-visual-host :deep(.rcmg-point-labels span) { position:absolute;transform:translate(7px,-15px);font:11px/1.3 monospace;color:#172b4d;background:#ffffffd9;border-radius:2px;padding:1px 3px; }
.rcmg-visual-host :deep(canvas) { display: block; width: 100%; height: 100%; touch-action: none; }
.rcmg-visual-help { display: flex; flex-wrap: wrap; gap: 6px 14px; padding: 8px 12px; font-size: 12px; line-height: 1.6; }
.rcmg-visual-help small { flex-basis: 100%; }
.rcmg-visual-help button { border: 1px solid var(--vp-c-divider); padding: 0 8px; border-radius: 4px; }
</style>
