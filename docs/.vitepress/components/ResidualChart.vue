<script setup>
import { computed } from 'vue';
const props = defineProps({ values:Array });
// 仅把原生残差映射到对数显示轴；零残差保留原值，不伪造中间迭代几何。
const finite = computed(() => (props.values || []).map((value,index) => ({value,index})).filter(p => Number.isFinite(p.value) && p.value >= 0));
const points = computed(() => {
  const logs=finite.value.map(p=>Math.log10(Math.max(p.value,1e-15)));
  const lo=Math.min(...logs),hi=Math.max(...logs);
  return finite.value.map((p,i)=>`${46+478*p.index/Math.max(1,props.values.length-1)},${20+94*(hi-logs[i])/Math.max(1,hi-lo)}`).join(' ');
});
</script>
<template>
  <figure v-if="finite.length" class="rcmg-residual-chart">
    <figcaption>残差收敛 / Residual convergence <small>原生记录 · 对数纵轴 / Native samples · log axis</small></figcaption>
    <svg viewBox="0 0 560 148" role="img" aria-label="原生迭代残差曲线 / Native residual history">
      <path d="M46 16V114H528" fill="none" stroke="currentColor" opacity=".4" />
      <polyline :points="points" fill="none" stroke="#148563" stroke-width="2" />
      <text x="46" y="137">0</text><text x="450" y="137">{{ values.length - 1 }} · iteration</text>
      <text x="48" y="12">{{ finite[0].value.toExponential(2) }} → {{ finite.at(-1).value.toExponential(2) }}</text>
    </svg>
  </figure>
</template>
<style scoped>
figure{margin:12px 0;border:1px solid var(--vp-c-divider);border-radius:5px;padding:10px 12px}figcaption{font-size:12px}small{display:block;color:var(--vp-c-text-2);font-size:10px}svg{display:block;width:100%;max-height:170px}text{font:11px monospace;fill:currentColor}
</style>
