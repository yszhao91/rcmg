<script setup>
import DefaultTheme from 'vitepress/theme-without-fonts';
import ExampleSidebar from '../components/ExampleSidebar.vue';
const {Layout}=DefaultTheme;
</script>
<template>
 <Layout><template #sidebar-nav-before><ExampleSidebar /></template></Layout>
</template>
