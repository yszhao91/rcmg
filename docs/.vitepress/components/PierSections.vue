<script setup>
import {computed,ref} from 'vue';
const props=defineProps({summary:{type:Object,required:true}});
// 同比例显示单根柱的两张立面，直接消费内核解算的半径、颈部标高及端点。
const cut=ref('lower');
const length=m=>Number(m.toFixed(3))+' m';
const s=computed(()=>props.summary.shaft);
const scale=computed(()=>Math.min(117/props.summary.height_m,116/s.value.top_width_m));
function side(front){
 const m=s.value,p=scale.value,h=props.summary.height_m*p;
 const r=m.concave_radius_m*p,b=(front?m.width_m:m.depth_m)*p/2;
 const top=b+m.flare_m*p;
 return `M${-b} 0 H${b} V${-m.neck_m*p} A${r} ${r} 0 0 1 ${top} ${-h} H${-top} A${r} ${r} 0 0 1 ${-b} ${-m.neck_m*p} Z`;
}
const plan=computed(()=>{
 const m=s.value;
 const r=m.radius_m+(cut.value==='upper'?m.flare_m:0);
 const size=m.flat_m+2*r,k=118/size;
 return {r:r*k,width:size,diameter:2*r,flat:m.flat_m*k};
});
</script>
<template>
 <section class="shaft-section">
  <header>单柱正交视图 <span>内凹圆弧 R {{length(s.concave_radius_m)}}</span></header>
  <svg viewBox="0 0 450 172" role="img" aria-label="圆端柱正面与侧面内凹，水平截面两端为半圆">
   <g v-for="(front,j) in [true,false]" :key="j" :transform="`translate(${74+144*j} 128)`">
    <path :d="side(front)" />
    <line class="dim" x1="-60" x2="60" :y1="-s.neck_m*scale" :y2="-s.neck_m*scale"/>
    <text y="18">{{front?'正面':'侧面'}}</text>
    <text y="35">{{length(front?s.width_m:s.depth_m)}} → {{length(front?s.top_width_m:s.top_depth_m)}}</text>
   </g>
   <g transform="translate(373 71)">
    <rect x="-59" :y="-plan.r" :width="118" :height="plan.r*2" :rx="plan.r"/>
    <line v-for="i in [-1,1]" :key="i" class="dim" :x1="i*plan.flat/2" :x2="i*plan.flat/2" :y1="-plan.r" :y2="plan.r"/>
    <text y="75">{{cut==='lower'?'柱身横截面':'墩顶横截面'}}</text>
    <text y="92">{{length(plan.width)}} × {{length(plan.diameter)}}</text>
   </g>
  </svg>
  <div>水平剖切
    <button v-for="[key,label] in [['lower','直柱段'],['upper','墩顶']]" :key="key" :data-cut="key"
      :aria-pressed="cut===key" type="button" @click="cut=key">{{label}}</button>
    <span>中间直段 {{length(s.flat_m)}} · 两端半圆</span>
  </div>
 </section>
</template>
<style scoped>
.shaft-section{border-block-end:1px solid var(--vp-c-divider);font-size:13px;padding-block:10px}
header{display:flex;justify-content:space-between;font-weight:600;flex-wrap:wrap}
svg{display:block;max-width:620px;width:100%;margin:6px auto}
path,rect{stroke:#117b71;stroke-width:1.5;fill:#14857412}
.dim{stroke:var(--vp-c-brand-1);stroke-width:.8}
text{text-anchor:middle;font:11px var(--vp-font-family-base);fill:var(--vp-c-text-1)}
button{margin:4px 0 4px 8px;padding:1px 8px;border:1px solid var(--vp-c-divider);border-radius:4px;cursor:pointer}
button[aria-pressed=true]{color:var(--vp-c-bg);background:var(--vp-c-brand-1)}
div span{margin-left:8px;color:var(--vp-c-text-2)}
:global(.dark) path,:global(.dark) rect{stroke:#60d6ba}
</style>
