// 同一Rust/WASM消费者在独立线程执行；不复制几何算法或改写失败结果。
let api;
self.onmessage=async ({data})=>{
 try{
  if(!api){const loaded=await import(/* @vite-ignore */data.moduleUrl);await loaded.default();api=loaded;}
  const result=api.runExample(data.owner,data.input);
  self.postMessage({request:data.request,result});
 }catch(error){self.postMessage({request:data.request,error:String(error),fatal:error instanceof WebAssembly.RuntimeError});}
};
