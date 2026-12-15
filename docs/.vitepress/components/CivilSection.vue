<script setup>
import {computed} from 'vue';
import RailwaySections from './RailwaySections.vue';
import {withBase} from 'vitepress';
import PierSections from './PierSections.vue';

// 尺寸线只投影上次求解成功的截面。图上选中尺寸后仍使用同一组参数控件。
const props=defineProps({value:{type:Object,required:true}});
const model=computed(()=>{
 const s=props.value.output.summary,i=props.value.input,arch=s.demo==='civil-portal';
 const half=arch?s.clear_width_m/2:s.column_spacing_m/2,height=arch?s.wall_height_m:s.height_m;
 const extent=arch?s.outer_radius_m:s.cap_width_m/2;
 const high=arch?s.clear_height_m+extent-half:height+i.cap_depth_m;
 const px=Math.min(125/extent,134/high),r=half*px,b=extent*px,h=height*px;
 // 墩柱轮廓来自第一阶段实体的立面边，投影时去掉纵向短边与背面重线。
 const profile=new Set();
 if(!arch)for(const edge of props.value.output.frames[0].scene.lines){
   if(edge.points.some(p=>p[1]<0||p[2]!==edge.points[0][2]))continue;
   const points=edge.points.map(([x,y])=>(x*px).toFixed(3)+' '+(-y*px).toFixed(3));
   if(points[0]>points.at(-1))points.reverse();
   profile.add('M'+points.join('L'));
 }
 const compound=s.compound;
 const contour=outer=>{
  const sign=outer?1:-1,dir=outer?1:0,edge=outer?b:r;
  if(!compound)return `A${edge} ${edge} 0 0 ${dir} ${sign*edge} ${-h}`;
  const t=edge-r,rs=compound.shoulder_radius_m*px+t,rt=compound.crown_radius_m*px+t;
  const x=compound.join_m[0]*px+t/Math.SQRT2,y=compound.join_m[1]*px+t/Math.SQRT2;
  return `A${rs} ${rs} 0 0 ${dir} ${-sign*x} ${-y} A${rt} ${rt} 0 0 ${dir} ${sign*x} ${-y} A${rs} ${rs} 0 0 ${dir} ${sign*edge} ${-h}`;
 };
 const outline=arch?`M${-b} 0V${-h}${contour(true)}V0H${r}V${-h}${contour(false)}V0Z`:'';
 return {outline,compound,profile:[...profile].join(' '),arch,px,r,b,h,high:high*px,half,height,
  width:arch?'clear_width_m':'column_spacing_m',rise:arch?'wall_height_m':'height_m',
  widthLabel:arch?'单孔净宽':'外轴距',riseLabel:arch?'起拱高度':'墩高'};
});
function select(event,key){
 const input=event.currentTarget.closest('[data-lab]').querySelector('[data-parameter="'+key+'"]');
 const group=input.closest('details');
 if(group)group.open=true;
 input.focus();
 input.select();
}
const length=m=>Number(m.toFixed(3))+' m';
</script>
<template>
 <RailwaySections v-if="value.output.summary.demo==='civil-railway'" :summary="value.output.summary"/>
 <template v-else>
 <a v-if="value.output.summary.demo==='civil-pier'" :href="withBase('/examples/showcase-civil-railway/streamlined.html')">查看铁路圆端形实体墩与支承垫石 →</a>
 <PierSections v-if="value.output.summary.shaft" :summary="value.output.summary"/>
 <section class="civil-section">
  <header>求解截面 <span>剩余自由度 {{ value.output.summary.section.remaining_dof }}</span></header>
  <svg viewBox="-210 -162 420 211" role="img" :aria-label="model.arch?'拱墙相切截面':'两支点等高，关于中心轴对称'">
   <g class="lines" fill="none" stroke="currentColor" stroke-width="1.7">
    <g v-if="model.arch">
     <path :d="model.outline" />
     <template v-if="model.compound">
      <circle v-for="sign in [-1,1]" :key="sign" :cx="sign*model.compound.join_m[0]*model.px" :cy="-model.compound.join_m[1]*model.px" r="3" class="dimension" fill="currentColor"/>
     </template>
    </g>
    <g v-else>
     <path :d="model.profile" />
     <path :d="`M${-model.b} ${-model.high}h${2*model.b}V${-model.h-.42*value.input.cap_depth_m*model.px}L${.85*model.b+.15*model.r} ${-model.h}H${-.85*model.b-.15*model.r}L${-model.b} ${-model.h-.42*value.input.cap_depth_m*model.px}Z`" />
     <g v-for="sign in [-1,1]" :key="sign" :transform="`translate(${sign*model.r} 0)`">
      <path stroke-width=".9" class="dimension" :d="`M0 0V${-model.h}`"/>
     </g>
    </g>
    <g class="dimension" stroke-width="1">
     <path :d="`M0 0V${-model.high-6}M-134 0H149 M${-model.r} ${-model.h}H149M144 0V${-model.h}M${-model.r} 20H${model.r}`" />
     <path v-for="sign in [-1,1]" :key="sign" :d="`M${sign*model.r} 0V25m-3 -2l6 -6`" />
     <path v-if="model.arch&&!model.compound" :d="`M0 ${-model.h}l${-.7071*model.r} ${-.7071*model.r}`"/>
    </g>
    <g v-for="sign in [-1,1]" :key="sign" :transform="`translate(${sign*model.r} ${-model.h})`">
     <path v-if="model.arch&&!model.compound" :d="`M0 8h${-sign*8}V0`" stroke-width="1"/>
     <circle r="3.3" fill="currentColor"/>
    </g>
   </g>
   <text y="39">{{ model.widthLabel }} {{length(2*model.half)}}</text>
   <text x="177" :y="-model.h/2+4">{{length(model.height)}}</text>
   <text y="-147">{{model.arch?'净高 '+length(value.output.summary.clear_height_m):'盖梁 '+length(value.output.summary.cap_width_m)}}</text>
  </svg>
  <p>{{model.arch?(model.compound?'蓝点为肩弧与顶弧的相切点，绿点为起拱点。':'两侧圆点为相切点，半径与边墙垂直。'):'两侧圆点为外支座轴线与盖梁底的交点，保持等高、对称。'}}</p>
  <button v-for="[key,title,dim] in [[model.width,model.widthLabel,model.half*2],[model.rise,model.riseLabel,model.height]]"
   :key="key" type="button" :data-dimension="key" @click="select($event,key)">修改{{title}} {{length(dim)}}</button>
 </section>
 </template>
</template>
<style scoped>
.civil-section{margin-top:12px;padding-block:10px;border-block:1px solid var(--vp-c-divider);font-size:13px}
header{display:flex;justify-content:space-between;font-weight:600}header span,.lines{color:#106f68}
.dimension,button{color:var(--vp-c-brand-1);stroke:currentColor}
svg{display:block;max-width:490px;width:100%;margin:0 auto}
text{font:13px var(--vp-font-family-base);text-anchor:middle;fill:var(--vp-c-text-1)}
p{margin:4px 0;color:var(--vp-c-text-2);font-size:13px}
button{margin-right:16px;padding-block:5px;text-decoration:underline;text-underline-offset:4px}
:global(.dark) .lines,:global(.dark) header span{color:#60d6ba}
</style>
