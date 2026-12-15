<script setup>
import { computed, ref, watch } from 'vue';
import AlgorithmPreview from './AlgorithmPreview.vue';
import {displayedScene} from './scene_edges.mjs';
const props = defineProps({ experiment: Object, value: Object });
const frames = computed(() => props.value?.output?.frames || []);
const selected = ref(0);
// 约束与偏移先展示原始/结果差异；灰色参考只用于呈现，原始回执不修改。
const overlay = ref(props.experiment.entry?.navigation_group === 'constraints'
  || ['polygon-offset','planar-offset-api','planar-stroke-api'].includes(props.experiment.entry?.runtime?.case_id));
const showPartitions = ref(false);
const showSeams = ref(false);
const showJoins = ref(false);
watch(() => props.value, () => { selected.value = Math.max(0, frames.value.length - 1); }, { immediate: true });
const active = computed(() => frames.value[selected.value]);
const scene = computed(() => active.value?.scene || props.value?.output?.scene);
const partitionCount = computed(() => scene.value?.lines.filter(line => line.surface_partition).length || 0);
const seamCount = computed(() => scene.value?.lines.filter(line => line.parameter_seam).length || 0);
const joinCount = computed(() => scene.value?.lines.filter(line => line.tangent_join).length || 0);
const featureCount = computed(() => scene.value?.lines.filter(line => !line.parameter_seam&&!line.surface_partition&&!line.tangent_join).length || 0);
const displayed=scene=>displayedScene(scene,{partitions:showPartitions.value,seams:showSeams.value,joins:showJoins.value});
// 只选择同一份原回执中的快照；完整输入、结果及复制代码始终保持原值。
const visual = computed(() => scene.value ? { ...props.value, input: props.value.input,
  output: { ...props.value.output, scene: displayed(scene.value),
    ...(overlay.value && selected.value > 0 ? {overlay_scene:displayed(frames.value[0].scene)} : {}) } } : props.value);
</script>
<template>
  <AlgorithmPreview :experiment="experiment" :value="visual" />
  <div v-if="joinCount" class="rcmg-edge-presentation">
    <label><input v-model="showJoins" type="checkbox" data-tangent-joins />显示相切分界线（{{joinCount}}）</label>
  </div>
  <details v-if="seamCount" class="rcmg-edge-presentation"><summary>周期曲面拓扑诊断</summary>
    <label><input v-model="showSeams" type="checkbox" />显示参数接缝（诊断）</label><p>{{seamCount}} 条参数接缝属于同一周期面，不是实体棱线。切换只影响显示，不删除原拓扑边。</p>
  </details>
  <div v-if="partitionCount" class="rcmg-edge-presentation">
    <label><input v-model="showPartitions" type="checkbox" />显示共面分片边 / Show coplanar partitions</label>
    <p>几何棱线 {{ featureCount }} · 原始拓扑边 {{ scene.lines.length }}。
      仅切换显示，原始面、边与回执保留。 / Display only; original topology is retained.</p>
  </div>
  <div v-if="frames.length" class="rcmg-step-picker">
    <label>操作步骤 / Operation step
      <select v-model="selected" aria-label="操作步骤 / Operation step">
        <option v-for="(frame, index) in frames" :key="index" :value="index">{{ index + 1 }}. {{ frame.title }}</option>
      </select>
    </label>
    <label v-if="frames.length > 1" class="rcmg-overlay-toggle"><input v-model="overlay" type="checkbox" />叠加初始轮廓 / Overlay initial outline</label>

    <details v-if="active?.summary"><summary>本步原生数据 / Step receipt</summary><pre class="rcmg-step-summary">{{ JSON.stringify(active.summary, null, 2) }}</pre></details>
  </div>
</template>
<style scoped>
.rcmg-step-picker { padding: 10px 12px; border-bottom: 1px solid var(--vp-c-divider); font-size: 12px; }
.rcmg-edge-presentation {padding:8px 12px;border-bottom:1px solid var(--vp-c-divider);font-size:12px;}
.rcmg-edge-presentation p {margin:4px 0;color:var(--vp-c-text-2);font-size:11px;}
.rcmg-step-picker select { max-width: 100%; margin-left: 8px; padding: 4px; border: 1px solid var(--vp-c-divider); }
.rcmg-overlay-toggle{display:inline-flex;align-items:center;gap:5px;margin:8px}
.rcmg-step-picker p { margin: 4px 0; font-size: 11px; }
.rcmg-step-summary { max-height: 110px; overflow: auto; white-space: pre-wrap; }
</style>
