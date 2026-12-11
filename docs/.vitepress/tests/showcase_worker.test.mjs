import assert from 'node:assert/strict';
import test from 'node:test';
import {createShowcaseWorkerClient} from '../components/showcase_worker_client.mjs';
function setup(){
 const instances=[];
 const api=createShowcaseWorkerClient(()=>{const w={terminated:false,terminate(){this.terminated=true;},postMessage(value){this.sent=value;}};instances.push(w);return w;},'https://example.test/real.js');
 return {api,instances,reply:(w,result)=>w.onmessage({data:{request:w.sent.request,result}})};
}
test('取消旧输入后迟到回执不能覆盖新调用，旧页面不能终止新页面的线程',async()=>{
 const {api,instances,reply}=setup();const old=api.runExample('array','old');
 const rejected=assert.rejects(old,{name:'AbortError'});api.cancel('array');await rejected;assert.ok(instances[0].terminated);
 const next=api.runExample('precision','new');api.cancel('array');assert.equal(instances[1].terminated,false);
 reply(instances[0],'stale');reply(instances[1],'new');assert.equal(await next,'new');
 api.cancel('precision');assert.ok(instances[1].terminated);
});
test('原Rust错误保留且可重试；解码/线程错误必须拒绝在途调用',async()=>{
 const {api,instances,reply}=setup();let pending=api.runExample('array','bad');
 instances[0].onmessage({data:{request:instances[0].sent.request,error:'Original Owner error'}});
 await assert.rejects(pending,/Original Owner error/);
 pending=api.runExample('array','valid');reply(instances[0],'valid');assert.equal(await pending,'valid');
 pending=api.runExample('array','decode');instances[0].onmessageerror();await assert.rejects(pending,/decoded/);assert.ok(instances[0].terminated);
 pending=api.runExample('array','runtime');instances[1].onerror({message:'load failed'});await assert.rejects(pending,/load failed/);
});
test('单在途预算不丢弃原调用；非法回执不能被包装成成功',async()=>{
 const {api,instances}=setup();const pending=api.runExample('array','original');
 await assert.rejects(api.runExample('other','extra'),/already running/);
 instances[0].onmessage({data:{request:instances[0].sent.request,result:42}});
 await assert.rejects(pending,/invalid Rust receipt/);
});
