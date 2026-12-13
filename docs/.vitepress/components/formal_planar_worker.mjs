// 正式FFI的单次同步计算放Worker；取消用原通用客户端终止线程。
import {runPlanarOffset} from './planar_offset_runtime.mjs';
let api;
self.onmessage=async({data})=>{
 try{
  if(!api){const loaded=await import(/* @vite-ignore */data.moduleUrl);await loaded.default();api=loaded;}
  if(!['planar-offset-api','planar-stroke-api'].includes(data.owner))throw new Error('Unknown formal planar request');
  const result=runPlanarOffset(api,JSON.parse(data.input),data.owner==='planar-stroke-api');
  self.postMessage({request:data.request,result:JSON.stringify(result)});
 }catch(error){self.postMessage({request:data.request,error:String(error),fatal:error instanceof WebAssembly.RuntimeError});}
};
