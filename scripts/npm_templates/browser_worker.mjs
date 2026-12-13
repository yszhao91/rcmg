// Worker也只能解析离线安装的正式包；与主线程消费同一JS合同和WASM。
import init, * as api from '@PACKAGE@';
import { verifyRelease2 } from './release2_checks.mjs';
self.onmessage=async()=>{
  try {
    await init();
    const values=api.samplePolynomial(new Float64Array([1,2]),new Float64Array([3]),32);
    const release2=typeof api.DelaunayGraph==='function'?verifyRelease2(api):null;
    self.postMessage({status:'passed',value:values[0],release2});
  }catch(error){self.postMessage({status:'failed',error:String(error)});}
};
