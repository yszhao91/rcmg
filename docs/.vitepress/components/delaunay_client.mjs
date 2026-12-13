// Worker每次替换有独立epoch。取消保留最后接纳作者与操作；重放后才接受下一操作。
export function createDelaunayClient(url){
 let worker,epoch=0,sequence=0,model,presentation,operations=[],pending=new Map(),ready;
 const cancel=()=>{epoch++;worker?.terminate();worker=undefined;ready=undefined;for(const p of pending.values())p.reject(new Error('已停止，保留上次接纳结果 / Cancelled'));pending.clear();};
 function send(kind,data){
  const id=++sequence;return new Promise((resolve,reject)=>{pending.set(id,{resolve,reject});worker.postMessage({id,kind,data});});
 }
 function start(nextModel=model,nextOperations=operations,nextPresentation=presentation){
  cancel();const current=epoch;worker=new Worker(new URL('./delaunay_worker.mjs',import.meta.url),{type:'module'});
  worker.onmessage=({data})=>{if(current!==epoch)return;const p=pending.get(data.id);if(!p)return;pending.delete(data.id);data.ok?p.resolve(data):p.reject(Object.assign(new Error(data.error),data));};
  worker.onerror=event=>{for(const p of pending.values())p.reject(new Error(event.message));pending.clear();};
  ready=send('init',{url,model:nextModel,operations:nextOperations,presentation:nextPresentation});return ready;
 }
 return {
  async build(next,nextPresentation){const mine=epoch+1;try{const reply=await start(next,[],nextPresentation);model=structuredClone(next);presentation=structuredClone(nextPresentation);operations=[];return {...reply,epoch};}catch(error){if(epoch===mine)cancel();throw error;}},
  async edit(operation){if(!worker)await start();else await ready;try{const reply=await send('edit',{operation});operations.push(structuredClone(operation));return {...reply,epoch};}catch(error){if(error.committed)operations.push(structuredClone(operation));throw error;}},
  async nearest(xy){if(!worker)await start();else await ready;return {...await send('nearest',{xy}),epoch};},
  async recover(){return {...await start(),epoch};},
  cancel,dispose:cancel,
  replay(){return {model:structuredClone(model),operations:structuredClone(operations),...(presentation?{presentation:structuredClone(presentation)}:{})};},
 };
}
