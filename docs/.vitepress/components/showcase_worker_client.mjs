// 只允许一个在途调用；取消用终止线程中止同步WASM，旧线程回执不得覆盖新输入。
export function createShowcaseWorkerClient(createWorker,moduleUrl){
 let worker,current,lastOwner,serial=0;
 function discard(error){
  const pending=current;current=undefined;
  worker?.terminate();worker=undefined;
  pending?.reject(error);
 }
 function prepare(){
  if(worker)return;
  const instance=createWorker();worker=instance;
  instance.onmessage=({data})=>{
   if(worker!==instance||!current)return;
   if(!data||typeof data!=='object'){discard(new Error('Worker returned an invalid Rust receipt'));return;}
   if(!Number.isSafeInteger(data.request)){discard(new Error('Worker returned an invalid receipt ID'));return;}
   if(data.request!==current.request)return;
   const pending=current;current=undefined;
   if(typeof data.error==='string'){pending.reject(new Error(data.error));if(data.fatal)discard(new Error(data.error));}
   else if(typeof data.result==='string')pending.resolve(data.result);
   else {const error=new Error('Worker returned an invalid Rust receipt');pending.reject(error);discard(error);}
  };
  instance.onerror=event=>{if(worker===instance)discard(new Error(event.message||'WASM worker failed'));};
  instance.onmessageerror=()=>{if(worker===instance)discard(new Error('WASM worker message could not be decoded'));};
 }
 return {
  runExample(owner,input){
   if(current)return Promise.reject(new Error('One WASM call is already running'));
   return new Promise((resolve,reject)=>{
    try{
     prepare();lastOwner=owner;
     current={request:++serial,resolve,reject};
     worker.postMessage({request:serial,owner,input,moduleUrl});
    }catch(error){if(current)discard(error);else reject(error);}
   });
  },
  cancel(owner){
   if(owner!==lastOwner)return;
   discard(new DOMException('计算已停止 / Computation stopped','AbortError'));
  },
 };
}
