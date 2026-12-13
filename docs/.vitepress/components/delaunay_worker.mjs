// Worker调度与出站结果，不实现算法；图始终为正式WASM DelaunayGraph。
import {buildDelaunay,delaunaySnapshot,applyDelaunayEdit} from './delaunay_demo.mjs';
import {voronoiSnapshot} from './voronoi_demo.mjs';
let graph,api,presentation,queue=Promise.resolve();
const snapshot=()=>presentation?.kind==='voronoi'?voronoiSnapshot(api,graph,presentation):delaunaySnapshot(graph);
async function handle(message){
 const {id,kind,data}=message;
 try{
  if(kind==='init'){
   const loaded=await import(/* @vite-ignore */ data.url);await loaded.default();api=loaded;
   const candidate=buildDelaunay(api,data.model);
   try{for(const operation of data.operations)applyDelaunayEdit(candidate,operation);}catch(error){candidate.free();throw error;}
   // 先构造候选展示；失败保原图/参数，不能让接纳作者和Worker状态分裂。
   let result;try{result=data.presentation?.kind==='voronoi'?voronoiSnapshot(api,candidate,data.presentation):delaunaySnapshot(candidate);}catch(error){candidate.free();throw error;}
   graph?.free();graph=candidate;presentation=data.presentation;
   return {id,ok:true,snapshot:result};
  }
  if(!graph)throw new Error('Worker graph not initialized');
  if(kind==='nearest')return {id,ok:true,ids:[...graph.nearestSources(...data.xy,1024)].map(String),revision:String(graph.revision)};
  if(kind==='edit'){
   const update=applyDelaunayEdit(graph,data.operation);
   try{return {id,ok:true,update,snapshot:snapshot()};}
   catch(error){return {id,ok:false,committed:true,update,error:String(error)};}
  }
  throw new Error('Unknown worker request');
 }catch(error){return {id,ok:false,error:String(error)};}
}
self.onmessage=event=>{queue=queue.then(async()=>self.postMessage(await handle(event.data))).catch(error=>self.postMessage({id:event.data.id,ok:false,error:String(error)}));};
