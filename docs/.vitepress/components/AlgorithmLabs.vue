<script setup>
import { experiments } from './experiments.mjs';
import AlgorithmLab from './AlgorithmLab.vue';
</script>
<template>
  <p>长度使用输入自身的统一单位，图像是有限采样或固定投影。算法结果、交互验收和线上状态在示例目录分别记录。</p>
  <nav class="rcmg-actions" aria-label="算法实验"><a v-for="experiment in experiments" :key="experiment.id"
    :href="`#${experiment.id}`">{{ experiment.title }}</a></nav>
  <AlgorithmLab v-for="experiment in experiments" :key="experiment.id" :experiment="experiment" />
</template>
