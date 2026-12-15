<script setup>
import {computed,ref} from 'vue';
// 剖面只投影最近一次成功的解。正侧立面同尺，右侧水平剖面放大显示垫石外角。
const props=defineProps({summary:{type:Object,required:true}});
const s=computed(()=>props.summary);
const cap=ref(true);
const fmt=v=>Number(v.toFixed(3));
const scale=computed(()=>Math.min(20,169/(s.value.height_m+s.value.pad_height_m)));
const plan=computed(()=>{
 const m=s.value;
 const [w,d]=cap.value?[m.cap_width_m,m.cap_z_m]:[m.body_width_m,m.body_depth_m];
 return {w,d,p:190/m.cap_width_m};
});
function body(front){
 const m=s.value;
 const b=(front?m.body_width_m:m.body_depth_m)/2;
 const c=(front?m.cap_width_m:m.cap_z_m)/2;
 const r=front?m.front_radius_m:m.side_radius_m;
 const high=m.height_m-m.cap_depth_m;
 return `M${-b} 0 H${b} V${-m.neck_m} A${r} ${r} 0 0 1 ${c} ${-high} H${-c} A${r} ${r} 0 0 1 ${-b} ${-m.neck_m} Z`;
}
function crown(){
 const m=s.value,x=m.recess_m/2,d=m.cap_depth_m;
 return `M${x} 0 H${m.cap_width_m/2} V${d} H${x-m.bevel_m} L${x} ${d-m.bevel_m} Z`;
}
</script>
<template>
 <section class="railway-section">
  <header>铁路圆端形实体墩 <span>单位 m · 剩余自由度 {{s.section.remaining_dof}}</span></header>
  <svg viewBox="0 0 556 247" role="img" aria-label="铁路圆端形实体墩正面、侧面及可切换的水平剖面">
   <g v-for="(front,j) in [true,false]" :key="j" :transform="`translate(${102+155*j} 180)`">
    <g :transform="`scale(${scale})`">
     <path :d="body(front)" />
     <g :transform="`translate(0 ${-s.height_m})`">
      <template v-if="front">
       <path v-for="i in [1,-1]" :key="i" :transform="`scale(${i} 1)`" :d="crown()"/>
       <rect class="pad" v-for="x in s.pad_centers_x_m" :key="x" :x="x-s.pad_width_m/2" :y="-s.pad_height_m" :width="s.pad_width_m" :height="s.pad_height_m"/>
      </template>
      <template v-else>
       <rect :x="-s.cap_z_m/2" y="0" :width="s.cap_z_m" :height="s.cap_depth_m"/>
       <rect class="pad" :x="-s.pad_length_m/2" :y="-s.pad_height_m" :width="s.pad_length_m" :height="s.pad_height_m"/>
      </template>
     </g>
     <rect :x="-s.footing_xyz_m[front?0:2]/2" y="0" :width="s.footing_xyz_m[front?0:2]" :height="s.footing_xyz_m[1]"/>
    </g>
    <text y="46">{{front?'正面 · 横桥向':'侧面 · 顺桥向'}}</text>
    <text y="62">{{fmt(front?s.body_width_m:s.body_depth_m)}} → {{fmt(front?s.cap_width_m:s.cap_z_m)}}　R {{fmt(front?s.front_radius_m:s.side_radius_m)}}</text>
   </g>
   <g transform="translate(449 101)">
    <text y="-62">{{cap?'顶帽平面':'墩身横截面'}}</text>
    <g :transform="`scale(${plan.p})`">
     <rect :x="-plan.w/2" :y="-plan.d/2" :width="plan.w" :height="plan.d" :rx="plan.d/2"/>
     <template v-if="cap">
      <rect class="slot" :x="-s.recess_m/2" :y="-plan.d/2" :width="s.recess_m" :height="plan.d"/>
      <rect class="pad" v-for="x in s.pad_centers_x_m" :key="x" :x="x-s.pad_width_m/2" :y="-s.pad_length_m/2" :width="s.pad_width_m" :height="s.pad_length_m"/>
     </template>
     <template v-else>
      <line v-for="i in [1,-1]" :key="i" :x1="i*s.body_flat_m/2" :x2="i*s.body_flat_m/2" :y1="-plan.d/2" :y2="plan.d/2"/>
     </template>
    </g>
    <text y="62">{{fmt(plan.w)}} × {{fmt(plan.d)}}</text>
    <text y="82" v-if="cap">垫石轴距 {{fmt(s.pad_spacing_m)}} · 槽宽 {{fmt(s.recess_m)}}</text>
    <text y="82" v-else>中间直段 {{fmt(s.body_flat_m)}} · 端部 R {{fmt(plan.d/2)}}</text>
   </g>
  </svg>
  <footer>
    <button v-for="[key,label] in [['lower','墩身'],['upper','顶帽']]" :key="key" :data-cut="key"
      :aria-pressed="cap===(key==='upper')" type="button" @click="cap=key==='upper'">{{label}}</button>
    <span>墩高 {{fmt(s.height_m)}} m · 垫石外角至帽缘 {{fmt(s.pad_edge_clearance_m)}} m</span>
  </footer>
  <small>外形参照<a href="https://sthjt.hubei.gov.cn/fbjd/xxgkml/xkfw/xzxkjg/201909/P020190902618412013292.pdf#page=193" target="_blank" rel="noopener">黄冈至黄梅铁路图 4.3-6</a>。未标注尺寸为示例值，仅供几何建模。</small>
 </section>
</template>
<style scoped>
.railway-section{border-block:1px solid var(--vp-c-divider);font-size:13px;padding:12px 0;margin-top:12px}
header,footer{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
header{font-weight:600;justify-content:space-between}
span,small{color:var(--vp-c-text-2)}
small{display:block;margin-top:7px;line-height:1.5}
svg{display:block;width:100%;max-width:680px;margin:8px auto 14px}
path,rect,line{stroke:var(--vp-c-brand-1);stroke-width:1.25;fill:#14857416;vector-effect:non-scaling-stroke}
.pad{stroke:#b36a11;fill:#efad4566}
.slot{fill:var(--vp-c-bg-soft)}
text{font:12px var(--vp-font-family-base);text-anchor:middle;fill:var(--vp-c-text-1)}
button{padding:2px 12px;border:1px solid var(--vp-c-divider);border-radius:5px;cursor:pointer}
button[aria-pressed=true]{color:var(--vp-c-bg);background:var(--vp-c-brand-1)}
</style>
