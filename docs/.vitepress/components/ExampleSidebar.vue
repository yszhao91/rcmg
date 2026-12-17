<script setup>
import {computed,ref,watch,nextTick,onMounted} from 'vue';
import {useRoute,useData,withBase} from 'vitepress';
import catalog from '../../examples/catalog.json';
import {exampleNavigation} from './example_navigation.mjs';
import {examplePath} from '../example_routes.mjs';
const route=useRoute(),query=ref(''),ready=ref(false),host=ref(null);
const {lang}=useData();
const english=computed(()=>lang.value.startsWith('en'));
const label=(item)=>english.value?(item.title_en||item.title):item.title;
const openGroups=ref(new Set()),openEntries=ref(new Set());
const navigation=computed(()=>exampleNavigation(catalog,{query:query.value,path:route.path,base:withBase('/')}));
watch(()=>navigation.value.activeEntry,()=>{
 const n=navigation.value;
 if(n.activeGroup)openGroups.value=new Set([...openGroups.value,n.activeGroup]);
 if(n.activeEntry)openEntries.value=new Set([...openEntries.value,n.activeEntry]);
},{immediate:true});
const setOpen=(state,id,open)=>{
 if(state.value.has(id)===open)return;
 const next=new Set(state.value);if(open)next.add(id);else next.delete(id);state.value=next;
};
function toggleGroup(id,event){if(!query.value)setOpen(openGroups,id,event.target.open);}
function toggleEntry(id,event){if(!query.value)setOpen(openEntries,id,event.target.open);}
const href=(entry,variant)=>withBase(examplePath(entry,variant));
const active=(entry,variant)=>navigation.value.current===examplePath(entry,variant);
async function locate(){await nextTick();host.value?.querySelector('[aria-current="page"]')?.scrollIntoView({block:'nearest'});}
onMounted(()=>{ready.value=true;locate();});
watch(()=>route.path,()=>{query.value='';if(ready.value)locate();});
</script>
<template>
 <nav ref="host" class="rcmg-global-examples" aria-label="全部示例 / All examples" data-example-sidebar>
  <div class="example-menu-top">
  <div class="example-menu-heading"><strong>示例 / Examples</strong><small>{{navigation.total}}</small></div>
  <label class="example-menu-search"><span class="visually-hidden">查找示例 / Find example</span><input v-model="query" :disabled="!ready" type="search" placeholder="搜索 / Search…" aria-label="查找示例 / Find example" /></label>
  <div class="example-menu-links"><a :href="withBase('/examples.html')">{{english?'Directory':'全部目录'}}</a><a :href="withBase('/workflows.html')">{{english?'Workflows':'综合流程'}}</a></div>
  <a v-if="!query||/扫掠|管廊|转角|sweep|fillet|round/i.test(query)" class="sweep-compare"
     :href="withBase('/demos/sweep-comparison/')" target="_blank" rel="noopener">{{english?'Sweep comparison ↗':'扫掠转角 · 四视图对照 ↗'}}</a>
  <p v-if="query" class="example-menu-count" role="status">找到 {{navigation.matched}} / {{navigation.total}} 个入口</p>
  </div>
  <details v-for="group in navigation.groups" :key="group.id" :open="!!query||openGroups.has(group.id)" class="example-menu-group" @toggle="toggleGroup(group.id,$event)">
   <summary :title="group.title_en">{{label(group)}}<small>{{group.entries.length}}</small></summary>
   <template v-if="!!query||openGroups.has(group.id)">
   <div v-for="entry in group.entries" :key="entry.id" :data-example-menu-entry="entry.id">
    <details v-if="entry.variants.length" :open="!!query||openEntries.has(entry.id)" class="example-menu-entry" @toggle="toggleEntry(entry.id,$event)">
     <summary><a :href="href(entry)" :title="entry.title+' / '+entry.title_en" :aria-current="active(entry)?'page':undefined">{{label(entry)}}</a><small>{{entry.variants.length}}</small></summary>
     <template v-if="!!query||openEntries.has(entry.id)">
      <a v-for="variant in entry.variants" :key="variant.id" class="example-menu-variant" :href="href(entry,variant)" :aria-current="active(entry,variant)?'page':undefined">{{variant.preset}}</a>
     </template>
    </details>
    <a v-else class="example-menu-leaf" :href="href(entry)" :title="entry.title_en" :aria-current="active(entry)?'page':undefined">{{label(entry)}}</a>
   </div>
   </template>
  </details>
  <p v-if="!navigation.matched" class="example-menu-empty" role="status">没有匹配示例，请更换关键词。</p>
 </nav>
</template>
<style scoped>
.sweep-compare{display:block;font-size:13px;font-weight:600;color:var(--vp-c-brand-1);line-height:28px}
.sweep-compare:hover{text-decoration:underline}
.rcmg-global-examples{font-size:13px;line-height:1.5;padding:4px 0 20px;border-bottom:1px solid var(--vp-c-divider);margin-bottom:16px}
.example-menu-top{position:sticky;top:0;z-index:2;background:var(--vp-sidebar-bg-color);padding:4px 0 1px}
@media(min-width:960px){.example-menu-top{top:var(--vp-nav-height)}}
.rcmg-global-examples a[aria-current=page]{scroll-margin-top:180px}
.example-menu-heading{display:flex;justify-content:space-between;align-items:center;margin-bottom:10px}.example-menu-heading strong{font-size:14px}.rcmg-global-examples small{font-size:11px;color:var(--vp-c-text-2);margin-left:6px;font-weight:400}
.example-menu-search{display:block}.example-menu-search input{box-sizing:border-box;width:100%;border:1px solid var(--vp-c-divider);border-radius:4px;background:var(--vp-c-bg);padding:7px 9px;font:inherit}.example-menu-search input:focus-visible{outline:2px solid var(--vp-c-brand-1);outline-offset:1px}
.example-menu-links{display:flex;gap:16px;font-size:12px;margin:8px 0 12px}.example-menu-links a{color:var(--vp-c-brand-1)}.example-menu-count,.example-menu-empty{font-size:12px;color:var(--vp-c-text-2);margin:8px 0}
summary{cursor:pointer;border-radius:3px}.example-menu-group>summary{display:list-item;font-weight:600;padding:7px 4px;list-style-position:inside}.example-menu-group>summary:hover,.example-menu-entry>summary:hover{background:var(--vp-c-default-soft)}
.example-menu-entry{margin-left:8px}.example-menu-entry>summary{list-style-position:inside;padding:5px 4px;line-height:1.5}.example-menu-entry>summary>a{font-size:12px}.example-menu-variant,.example-menu-leaf{display:block;font-size:12px;padding:5px 7px 5px 22px;border-radius:3px;line-height:1.5;overflow-wrap:anywhere}.example-menu-leaf{margin-left:8px;padding-left:16px}
a:hover{color:var(--vp-c-brand-1);background:var(--vp-c-default-soft)}a[aria-current=page]{color:var(--vp-c-brand-1);font-weight:600;background:var(--vp-c-brand-soft)}a:focus-visible,summary:focus-visible{outline:2px solid var(--vp-c-brand-1);outline-offset:1px}
.visually-hidden{position:absolute;width:1px;height:1px;padding:0;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
</style>
