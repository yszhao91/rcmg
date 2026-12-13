<script setup>
// 不同交互工作流各自负责UI，沿同一目录和示例导航，不糅合为一个巨大案例。
import {defineAsyncComponent} from 'vue';
import AlgorithmLab from './AlgorithmLab.vue';
const DelaunayLab=defineAsyncComponent(()=>import('./DelaunayLab.vue'));
defineProps({experiment:Object,standalone:Boolean});
</script>
<template><DelaunayLab v-if="['delaunay','voronoi'].includes(experiment.editorKind)" :key="experiment.id" :experiment="experiment" :standalone="standalone" /><AlgorithmLab v-else :experiment="experiment" :standalone="standalone" /></template>
