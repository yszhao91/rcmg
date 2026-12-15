<script setup>
import {computed,onBeforeUnmount,onMounted,ref,shallowRef,watch} from 'vue';
import {loadShowcase} from './showcase.mjs';

const props=defineProps({input:Object,disabled:Boolean,incomplete:Boolean,automatic:Boolean,canUndo:Boolean,canRedo:Boolean,dirty:Boolean});
const emit=defineEmits(['begin','edit','finish','history','restore']);
const svg=ref(null),solution=shallowRef(null),error=ref(''),active=ref('');
let sketch,alive=true,drag;
const scale=335; // 图纸比例，SVG 用户坐标单位 / m。长度和弧半径来自原生求解结果。
const a=computed(()=>solution.value?.pitch_m*scale/2);
const r=computed(()=>solution.value?.width_m*scale/2);
const dims=[
 {key:'slot_pitch_m',name:'圆心距',min:.24,max:.64,axis:'x'},
 {key:'slot_width_m',name:'槽宽',min:.12,max:.38,axis:'y'},
];
function update(){
  if(!sketch)return;
  try {
    solution.value=JSON.parse(sketch.preview(props.input.slot_width_m,props.input.slot_pitch_m));
    error.value='';
  }catch(e){error.value=String(e);}
}
watch(()=>[props.input.slot_width_m,props.input.slot_pitch_m],update);
onMounted(async()=>{
  try{
    const api=await loadShowcase();
    if(alive){sketch=new api.SlotSketch();update();}
  }catch(e){error.value=String(e);}
});
onBeforeUnmount(()=>{alive=false;sketch?.free();});
function position(event){
  return new DOMPoint(event.clientX,event.clientY).matrixTransform(svg.value.getScreenCTM().inverse());
}
function begin(event,dim){
  if(drag||props.disabled||props.incomplete||event.button!==0||error.value)return;
  event.preventDefault();
  event.currentTarget.focus();
  event.currentTarget.setPointerCapture(event.pointerId);
  drag={id:event.pointerId,dim,origin:position(event),value:props.input[dim.key]};
  active.value=dim.key;
  emit('begin');
}
function change(dim,value){
  const next=Math.min(dim.max,Math.max(dim.min,Math.round(value*1000)/1000));
  if(next!==props.input[dim.key])emit('edit',[dim.key],next);
}
function move(event){
  if(drag?.id!==event.pointerId)return;
  const {dim,origin,value}=drag, p=position(event);
  change(dim,value+2*(dim.axis==='x'?p.x-origin.x:origin.y-p.y)/scale);
}
function end(event,commit){
  if(!drag||event.pointerId!==undefined&&drag.id!==event.pointerId)return;
  if(commit)move(event);
  drag=undefined;active.value='';
  emit('finish',commit);
}
function key(event,dim){
  if(event.key==='Escape'){end(event,false);return;}
  if(props.disabled||props.incomplete||drag)return;
  const sign={ArrowLeft:-1,ArrowDown:-1,ArrowRight:1,ArrowUp:1}[event.key];
  if(!sign)return;
  event.preventDefault();
  change(dim,props.input[dim.key]+sign*(event.shiftKey ? .01 : .001));
}
</script>
<template>
 <section class="slot-drawing" :data-dragging="active" :data-solved-width="solution?.width_m"
    :data-solved-pitch="solution?.pitch_m" aria-label="长圆槽尺寸草图">
  <header><strong>长圆槽草图</strong>
   <span v-if="solution&&!error" class="dof">自由度 {{solution.remaining_dof}}</span>
   <div class="actions">
    <button type="button" :disabled="!canUndo||disabled||!!active" @click="emit('history',-1)">撤销</button>
    <button type="button" :disabled="!canRedo||disabled||!!active" @click="emit('history',1)">重做</button>
    <button v-if="dirty||error" type="button" :disabled="disabled||!!active" @click="emit('restore')">还原</button>
   </div>
  </header>
  <svg v-if="solution" ref="svg" viewBox="-222 -98 497 192" aria-label="长圆槽俯视图，拖动两个尺寸控制点">
   <g class="guide">
    <path d="M-201 0H197 M0 -75V75"/>
    <path :d="'M'+(-a)+' 9V-79 M'+a+' 9V-79 M'+(-a)+' -74H'+a"/>
    <path :d="'M'+(a+6)+' '+(-r)+'H211 M'+(a+6)+' '+r+'H211 M205 '+(-r)+'V'+r"/>
    <path :d="'M'+(-a-4)+' -70l8 -8 M'+(a-4)+' -70l8 -8 M201 '+(-r+4)+'l8 -8 M201 '+(r+4)+'l8 -8'"/>
   </g>
   <rect :x="-a-r" :y="-r" :width="2*(a+r)" :height="2*r" :rx="r" class="rim"/>
   <path class="axis" :d="'M'+(-a-6)+' 0h12 M'+(-a)+' -6v12'"/>
   <text x="0" y="-81" text-anchor="middle">圆心距 {{solution.pitch_m.toFixed(3)}} m</text>
   <text x="240" y="-4" text-anchor="middle">槽宽</text>
   <text x="240" y="13" text-anchor="middle">{{solution.width_m.toFixed(3)}} m</text>
   <text x="0" y="84" text-anchor="middle">全长 {{solution.length_m.toFixed(3)}} m</text>
   <g v-for="dim in dims" :key="dim.key" :data-handle="dim.key" class="grip" role="slider"
      :aria-valuenow="input[dim.key]" :aria-valuemin="dim.min" :aria-valuemax="dim.max" :aria-disabled="disabled||incomplete"
      :aria-label="dim.name+'（m）'" :aria-orientation="dim.axis==='x'?'horizontal':'vertical'" tabindex="0"
      :transform="dim.axis==='x'?'translate('+a+',0)':'translate(0,'+(-r)+')'"
      @pointerdown="begin($event,dim)" @pointermove="move" @pointerup="end($event,true)"
      @lostpointercapture="end($event,false)" @pointercancel="end($event,false)" @keydown="key($event,dim)">
     <circle r="18" fill="transparent"/><circle class="knob" r="10"/>
     <path d="M-2 -3l-3 3 3 3 M2 -3l3 3 -3 3" :transform="dim.axis==='x'?'':'rotate(90)'" stroke="white" fill="none" stroke-width="1.6"/>
   </g>
  </svg>
  <p v-if="error" role="alert">{{error}}。请修正尺寸或还原。</p>
  <p v-else-if="!solution">正在加载二维草图…</p>
  <p v-else>拖动蓝点调整尺寸，Esc 取消。{{automatic?'松开后重建三维实体。':'点击“更新结果”重建实体。'}}</p>
 </section>
</template>
<style scoped>
.slot-drawing{--ink:#12544e;--blue:#195fca;--guide:#758b9c;margin:0 0 12px;padding:10px 14px 8px;border-block:1px solid var(--vp-c-divider);color:var(--vp-c-text-1)}
:global(.dark) .slot-drawing{--ink:#79d7cd;--blue:#236fd4;--guide:#91a9bd}
header,.actions{display:flex;align-items:center;gap:9px;flex-wrap:wrap}
strong{font-size:14px}.dof{font-size:12px;color:var(--ink)}.actions{margin-inline-start:auto}
button{color:var(--vp-c-brand-1);font:inherit;font-size:13px;padding:2px 4px}
button:disabled{opacity:.44;cursor:default}
svg{display:block;width:100%;max-height:215px;margin:3px auto;font:13px var(--vp-font-family-base);font-variant-numeric:tabular-nums}
text{fill:currentColor}.guide,.axis{stroke:var(--guide);fill:none}.rim{stroke:var(--ink);stroke-width:2;fill:var(--ink);fill-opacity:.07}
.grip{touch-action:none;cursor:ew-resize;outline:none}.grip[data-handle=slot_width_m]{cursor:ns-resize}
.knob{fill:var(--blue);stroke:var(--vp-c-bg);stroke-width:1.5}
.grip:focus-visible .knob,.grip:hover .knob{stroke:var(--ink);stroke-width:2.4}
.grip[aria-disabled=true]{cursor:wait;opacity:.55}
button:focus-visible{outline:2px solid var(--vp-c-brand-1)}
.slot-drawing p{font-size:12px;line-height:1.6;margin:0;color:var(--vp-c-text-2)}
.slot-drawing p[role=alert]{color:var(--vp-c-danger-1)}
@media(max-width:560px){.slot-drawing{padding-inline:0}.actions{gap:3px}svg{font-size:16px}.dof{font-size:11px}}
</style>
