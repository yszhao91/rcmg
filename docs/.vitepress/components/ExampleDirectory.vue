<script setup>
import { computed, onMounted, ref } from 'vue';
import { withBase } from 'vitepress';
import catalog from '../../examples/catalog.json';
import { exampleDirectory } from './example_directory.mjs';
import {examplePath,scenarios} from '../example_routes.mjs';
const props=defineProps({initialMode:{type:String,default:'atomic'}});
const mode=ref(props.initialMode);
const query = ref('');
const ready = ref(false);
onMounted(()=>{ready.value=true;});
const kind=entry=>entry.presentation_tier==='workflow'?'workflow':entry.kind==='web_lab'?'atomic':'source';
const types=[{id:'atomic',title:'单项算法'},{id:'workflow',title:'综合流程'},{id:'source',title:'Rust源码'},{id:'all',title:'全部入口'}];
const matches=entry=>`${entry.title} ${entry.title_en||''} ${entry.modules.join(' ')} ${scenarios(entry).map(s=>s.preset).join(' ')}`.toLowerCase().includes(query.value.trim().toLowerCase());
const groups = computed(() => exampleDirectory(catalog, catalog.examples.filter(entry=>(mode.value==='all'||kind(entry)===mode.value)&&matches(entry))));
const href = entry => withBase(examplePath(entry));
const variants=entry=>scenarios(entry).filter(s=>!query.value||matches({...entry,input_scenarios:[]})||s.preset.toLowerCase().includes(query.value.toLowerCase()));
</script>
<template>
  <div class="rcmg-directory">
    <div class="directory-controls"><label>查找示例 / Find examples<input v-model="query" :disabled="!ready" type="search" placeholder="算法、输入情形或模块" /></label>
    <label>示例类型<select v-model="mode" aria-label="示例类型" :disabled="!ready"><option v-for="type in types" :key="type.id" :value="type.id">{{type.title}}（{{type.id==='all'?catalog.examples.length:catalog.examples.filter(e=>kind(e)===type.id).length}}）</option></select></label></div>
    <nav class="rcmg-directory-jumps" aria-label="示例分类 / Example categories">
      <a v-for="group in groups" :key="group.id" :href="'#examples-' + group.id">{{ group.title }} <small>{{ group.entries.length }}</small></a>
    </nav>
    <section v-for="group in groups" :id="'examples-' + group.id" :key="group.id" class="rcmg-directory-group">
      <h2>{{ group.title }} <small>{{ group.title_en }}</small></h2><p>{{ group.description }}</p>
      <ul><li v-for="entry in group.entries" :key="entry.id" :data-directory-entry="entry.id">
        <a :href="href(entry)">{{ entry.title }}<small>{{ entry.title_en }}</small></a>
        <details v-if="variants(entry).length" :open="Boolean(query)"><summary>{{variants(entry).length}} 个具体输入情形</summary><a v-for="scenario in variants(entry)" :key="scenario.id" :href="withBase(examplePath(entry,scenario))">{{scenario.preset}}</a></details>
      </li></ul>
    </section>
    <p v-if="!groups.length" role="status">没有匹配案例 / No matches</p>
  </div>
</template>
<style scoped>
.directory-controls{display:flex;gap:20px;align-items:end}.directory-controls label{display:grid;gap:8px;font-size:13px}.directory-controls label:first-child{flex:1}.rcmg-directory input,.rcmg-directory select{padding:8px 12px;border:1px solid var(--vp-c-divider);border-radius:5px;min-width:0}
.rcmg-directory-jumps{display:flex;flex-wrap:wrap;gap:8px;margin:20px 0}.rcmg-directory-jumps a{border:1px solid var(--vp-c-divider);border-radius:5px;padding:4px 10px;font-size:12px}
.rcmg-directory-group{scroll-margin-top:80px}.rcmg-directory-group h2 small{display:block;font-size:13px;color:var(--vp-c-text-2);font-weight:400}
.rcmg-directory-group>p{font-size:13px;color:var(--vp-c-text-2)}.rcmg-directory-group ul{padding:0;list-style:none;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:0 20px}
.rcmg-directory-group li{display:block;padding:12px 0;border-bottom:1px solid var(--vp-c-divider);font-size:13px;margin:0}.rcmg-directory-group details{font-size:12px;margin-top:5px}.rcmg-directory-group summary{cursor:pointer;color:var(--vp-c-text-2)}.rcmg-directory-group details>a{display:block;padding:4px 0 4px 12px;font-size:12px}
.rcmg-directory-group li small{display:block;font-size:11px;color:var(--vp-c-text-2)}.rcmg-directory-group li span{font-size:10px;white-space:nowrap;color:var(--vp-c-text-2)}
@media(max-width:600px){.rcmg-directory-group ul{grid-template-columns:minmax(0,1fr)}.directory-controls{display:grid;grid-template-columns:minmax(0,1fr)}}
</style>
