<script setup>
import {onMounted,ref} from 'vue';
import {withBase} from 'vitepress';
import AlgorithmLabs from './AlgorithmLabs.vue';
import ExampleDirectory from './ExampleDirectory.vue';
import catalog from '../../examples/catalog.json';
import {legacyExample,examplePath} from '../example_routes.mjs';
const debugging=ref(false);
onMounted(()=>{
 debugging.value=new URLSearchParams(location.search).get('debug')==='1';
 const entry=legacyExample(catalog,location.hash);
 if(!debugging.value&&entry)location.replace(withBase(examplePath(entry)));
});
</script>
<template><AlgorithmLabs v-if="debugging" /><ExampleDirectory v-else /></template>
