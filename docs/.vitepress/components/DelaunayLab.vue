<script setup>
import {ref,shallowRef,computed,onMounted,onActivated,onDeactivated,onBeforeUnmount,nextTick} from 'vue';
import {withBase} from 'vitepress';
import SourceCode from './SourceCode.vue';
import {createDelaunayClient} from './delaunay_client.mjs';
import {delaunayModel,delaunayScene,delaunayCode} from './delaunay_demo.mjs';
import {voronoiModel,voronoiPresentation,voronoiScene,voronoiCode} from './voronoi_demo.mjs';
const props=defineProps({experiment:Object,standalone:Boolean});
const isVoronoi=props.experiment.editorKind==='voronoi',showPrimal=ref(false);
const preset=ref(Object.keys(props.experiment.presets)[0]);
const params=ref(structuredClone(props.experiment.presets[preset.value]));
const host=ref(),snapshot=shallowRef(),selected=ref(),hovered=ref(),busy=ref(false),status=ref(''),state=ref('loading'),view=ref('preview');
const receipt=shallowRef(),replay=shallowRef(),update=shallowRef();
let active=false,client,renderer,canvas,flight=0,frame=0,hoverTicket=0,gesture;
const code=computed(()=>replay.value?(isVoronoi?voronoiCode(replay.value.model,replay.value.operations,replay.value.presentation):delaunayCode(replay.value.model,replay.value.operations)):'// 正在准备WASM / Loading');
const raw=computed(()=>JSON.stringify({snapshot:snapshot.value,update:update.value,worker:receipt.value},null,2));
function draw(){
 if(!renderer||!snapshot.value)return;
 renderer.update(props.experiment.id,{}, {scene:isVoronoi?voronoiScene(snapshot.value,selected.value,hovered.value,showPrimal.value):delaunayScene(snapshot.value,selected.value,hovered.value)},frame);
 canvas.dataset.revision=snapshot.value.revision;canvas.dataset.siteCount=String(snapshot.value.coordinates.length/2);
 canvas.dataset.hitSource=hovered.value??'';canvas.dataset.selectedSource=selected.value??'';
}
async function transact(action,reset=false){
 if(busy.value||!active)return;const ticket=++flight;busy.value=true;state.value='running';status.value='Worker中的原WASM计算…';
 const start=performance.now();
 try{
  const reply=await action();if(ticket!==flight||!active)return;
  snapshot.value=reply.snapshot;update.value=reply.update;replay.value=client.replay();
  receipt.value={epoch:reply.epoch,elapsed_ms:performance.now()-start,scope:'包含Worker消息/调度；单次调用，不是性能认证'};
  if(reset){frame++;selected.value=undefined;hovered.value=undefined;}
  await nextTick();draw();state.value='returned';status.value='';return reply;
 }catch(error){if(ticket!==flight||!active)return;state.value='error';status.value=String(error)+(error.committed?'（原操作已提交，显示导出失败；不能冒充操作回滚）':'');}
 finally{if(ticket===flight)busy.value=false;}
}
function generate(){return transact(async()=>isVoronoi?client.build(await voronoiModel(params.value),voronoiPresentation(params.value)):client.build(await delaunayModel(params.value)),true);}
function choose(){params.value=structuredClone(props.experiment.presets[preset.value]);generate();}
function stop(){flight++;hoverTicket++;gesture=undefined;client?.cancel();busy.value=false;state.value=snapshot.value?'returned':'empty';status.value='已停止；保留最后接纳结果，下次操作按原输入与已接纳操作重放。';}
function edit(operation){return transact(()=>client.edit(operation));}
function remove(){if(selected.value!==undefined){const id=selected.value;edit({kind:'remove',id}).then(reply=>{if(reply){selected.value=undefined;if(hovered.value===id)hovered.value=undefined;draw();}});}}
function sourcePoint(id){
 const index=snapshot.value.sourceIds.indexOf(id);if(index<0)return;
 const site=snapshot.value.sourceEnds.findIndex(end=>end>index);return [snapshot.value.coordinates[2*site],snapshot.value.coordinates[2*site+1],0];
}
async function hit(x,y){
 const before=snapshot.value,reply=await client.nearest(renderer.planePoint(x,y));
 if(snapshot.value!==before||reply.revision!==before.revision)return;
 const id=reply.ids[0],point=id===undefined?undefined:sourcePoint(id);if(!point)return;
 const p=renderer.projectPoint(point);return Math.hypot(x-p[0],y-p[1])<=10?id:undefined;
}
async function hover(event){
 if(busy.value||gesture||!snapshot.value)return;const ticket=++hoverTicket;
 try{const id=await hit(event.clientX,event.clientY);if(ticket!==hoverTicket||!active||gesture)return;
  if(hovered.value!==id){hovered.value=id;draw();}canvas.style.cursor=id===undefined?'crosshair':'grab';
 }catch(error){if(active&&!/Cancelled|已停止/.test(String(error))){state.value='error';status.value=String(error);}}
}
async function finish(g){
 if(g!==gesture||!g.up||g.pending)return;gesture=undefined;
 if(g.hit!==undefined){selected.value=g.hit;
  if(Math.hypot(g.up[0]-g.start[0],g.up[1]-g.start[1])>3)await edit({kind:'move',id:g.hit,xy:renderer.planePoint(...g.up)});
 }else{
  const ids=snapshot.value.sourceIds.map(BigInt);let id=0n;for(const n of ids)if(n>=id)id=n+1n;
  if(id>18446744073709551615n){state.value='error';status.value='原身份已耗尽';return;}
  const reply=await edit({kind:'insert',id:String(id),xy:renderer.planePoint(...g.up)});if(reply)selected.value=String(id);
 }
 draw();
}
async function down(event){
 if(event.button!==0||busy.value||!snapshot.value)return;event.stopImmediatePropagation();event.preventDefault();hoverTicket++;
 canvas.focus();canvas.setPointerCapture(event.pointerId);
 const g={start:[event.clientX,event.clientY],pending:true};gesture=g;
 try{g.hit=await hit(...g.start);g.pending=false;await finish(g);}
 catch(error){if(active){gesture=undefined;state.value='error';status.value=String(error);}}
}
function up(event){if(gesture){gesture.up=[event.clientX,event.clientY];finish(gesture);}}
function key(event){if(['Delete','Backspace'].includes(event.key)){event.preventDefault();remove();}if(event.key==='Escape'){gesture=undefined;selected.value=undefined;hovered.value=undefined;draw();}}
async function activate(){
 if(active)return;active=true;const ticket=flight;
 try{
  const backend=await import('./three_view.mjs');if(!active||ticket!==flight)return;
  canvas=document.createElement('canvas');canvas.tabIndex=0;canvas.setAttribute('aria-label','Delaunay点集编辑画布');host.value.append(canvas);
  renderer=backend.createThreeView(canvas,host.value,'z');
  canvas.addEventListener('pointerdown',down,true);canvas.addEventListener('pointerup',up);canvas.addEventListener('pointermove',hover);canvas.addEventListener('pointercancel',()=>{gesture=undefined;});canvas.addEventListener('keydown',key);
  client=createDelaunayClient(withBase('/demos/pkg/rcmg_ffi.js'));
  // KeepAlive恢复显式重建为新Worker会话；重放既有作者和操作，不拿旧关系索引编辑。
  if(replay.value){const saved=structuredClone(replay.value);await transact(async()=>{let r=await client.build(saved.model,saved.presentation);for(const operation of saved.operations)r=await client.edit(operation);return r;});}
  else await generate();
 }catch(error){if(active){state.value='error';status.value=String(error);}}
}
function dispose(){active=false;flight++;hoverTicket++;gesture=undefined;client?.dispose();renderer?.dispose();renderer=undefined;canvas?.remove();canvas=undefined;}
onMounted(activate);onActivated(activate);onDeactivated(dispose);onBeforeUnmount(dispose);
</script>
<template>
 <section class="rcmg-delaunay rcmg-lab" :data-lab="experiment.id" :data-state="state" :aria-busy="busy">
  <p v-if="isVoronoi">绿线是有限对偶，橙线显示无界方向；裁剪页用彩色材料区分单元，孔保持空白。单击加点、拖点移动、Delete删除；灰框为显示域，域外站点仍影响结果。</p>
  <p v-else>蓝线是同一WASM的Delaunay三角网，绿色是凸包。橙色悬停，红色选中；单击空白加点、拖点移动、Delete删除。右键平移，滚轮缩放。</p>
  <div class="dt-toolbar">
   <label>情形 <select v-model="preset" :disabled="busy" @change="choose"><option v-for="(_,name) in experiment.presets" :key="name">{{name}}</option></select></label>
   <label>点数 <input v-model.number="params.count" aria-label="点数" type="number" min="0" max="512" :disabled="busy" /></label>
   <label>种子 <input v-model.number="params.seed" aria-label="随机种子" type="number" min="0" max="4294967295" :disabled="busy" /></label>
   <button :disabled="busy" @click="generate">按参数生成 / Generate</button>
   <button :disabled="busy||selected===undefined" @click="remove">删除选中 / Delete</button>
   <button :disabled="!busy" @click="stop">停止 / Stop</button>
   <button :disabled="!snapshot" @click="renderer?.reset()">适配视角</button>
   <label v-if="isVoronoi"><input v-model="showPrimal" type="checkbox" @change="draw" />叠加原DT</label>
  </div>
  <details class="dt-options"><summary>尺寸、精度与更新策略</summary>
   <label>模板单位 m <input v-model.number="params.size_m" aria-label="尺寸倍率" type="number" min="0.000001" max="10000" step="0.1" /></label>
   <label>XY原点 m <input v-model.number="params.origin_m" aria-label="坐标原点" type="number" step="0.25" /></label>
   <label>构建 <select v-model.number="params.strategy" aria-label="构建策略"><option :value="0">Hierarchy增量</option><option :value="1">沿轴排序插入</option><option :value="2">批构建</option></select></label>
   <label>局部删除度上限 <input v-model.number="params.star_limit" aria-label="局部删除度上限" type="number" min="0" max="4096" /></label>
   <template v-if="isVoronoi">
    <label>域半宽 m <input v-model.number="params.domain_size_m" aria-label="域半宽" type="number" min="0.000001" step="1" /></label>
    <label>材料容差 m <input v-model.number="params.tolerance_m" aria-label="材料容差" type="number" min="0" step="0.000001" /></label>
   </template>
   <p>修改参数后点击生成；会明确重新构建。现有点拖动使用原Owner增删，不以重建冒充局部；回执mode=3才是高星形重建。几何判号不靠jitter，构造精度仍受f64及后端范围限制。</p>
  </details>
  <div class="dt-summary" v-if="snapshot">位置 {{snapshot.coordinates.length/2}} · 来源 {{snapshot.sourceIds.length}} · 三角 {{snapshot.triangles.length/3}} · 维数 {{['空','点','线','面'][snapshot.dimension]}} · 修订 {{snapshot.revision}}<span v-if="update"> · 更新 {{['无变化','只改来源','局部','完整重建'][update.mode]}}</span></div>
  <p v-if="isVoronoi&&snapshot?.voronoi" class="dt-summary">对偶边 {{snapshot.voronoi.edgeKinds.length}}，共圆零长 {{snapshot.voronoi.zeroLengths.filter(Boolean).length}}<span v-if="snapshot.clipTotals">；裁剪材料面积 {{snapshot.clipTotals.area_m2.toPrecision(8)}} m²，{{snapshot.cells.reduce((n,c)=>n+c.regionEnds.length,0)}} 片。构造包围最大 {{Math.max(0,...snapshot.cells.map(c=>c.error_m)).toExponential(2)}} m</span></p>
  <div class="dt-tabs" role="tablist"><button v-for="(title,id) in {preview:'预览 / Preview',code:'代码 / Code',result:'结果 / Result'}" :key="id" role="tab" :aria-selected="view===id" @click="view=id">{{title}}</button></div>
  <div v-show="view==='preview'" ref="host" class="dt-canvas" />
  <div v-if="view==='code'"><SourceCode :code="code" language="ts" label="完整调用 / Complete example" /><p>复制代码重放已接纳操作；使用本次生成的WASM包，0.1.0不含该API。</p></div>
  <pre v-if="view==='result'" class="rcmg-result" tabindex="0">{{raw}}</pre>
  <p v-if="status" :role="state==='error'?'alert':'status'">{{status}}</p>
 </section>
</template>
<style scoped>
.rcmg-delaunay>p{font-size:13px;line-height:1.7}.dt-toolbar{display:flex;flex-wrap:wrap;align-items:end;gap:8px}.dt-toolbar label,.dt-options label{display:inline-flex;flex-direction:column;font-size:12px;gap:4px}.dt-toolbar input{width:105px}.dt-toolbar input,.dt-toolbar select,.dt-options input,.dt-options select{border:1px solid var(--vp-c-divider);border-radius:4px;padding:5px 8px}.dt-toolbar button,.dt-tabs button{padding:6px 10px;border:1px solid var(--vp-c-divider);border-radius:4px;font-size:12px}.dt-toolbar button:disabled{opacity:.45}.dt-options{margin:12px 0;font-size:12px}.dt-options label{margin:8px}.dt-options p{margin:4px 0}.dt-summary{font-size:12px;font-variant-numeric:tabular-nums;padding:10px 0}.dt-tabs{display:flex;gap:6px;margin-bottom:8px}.dt-tabs [aria-selected=true]{color:var(--vp-c-brand-1);border-color:var(--vp-c-brand-1)}.dt-canvas{height:440px;position:relative;overflow:hidden;border:1px solid var(--vp-c-divider);border-radius:6px}.dt-canvas:deep(canvas){display:block;touch-action:none;width:100%;height:100%}.dt-canvas:deep(.rcmg-point-labels){position:absolute;inset:0;pointer-events:none}.rcmg-result{max-height:440px;overflow:auto;font-size:11px}@media(max-width:640px){.dt-canvas{height:360px}.dt-toolbar{gap:6px}}
</style>
