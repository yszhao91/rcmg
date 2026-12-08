import test from 'node:test';
import assert from 'node:assert/strict';
import {guardHydrationNavigation} from '../hydration_navigation.mjs';
function fixture(previous){
 const router={onBeforeRouteChange:previous},navigated=[];
 const mounted=guardHydrationNavigation(router,{currentHref:()=> 'https://example.test/rcmg/index.html',navigate:href=>navigated.push(href)});
 return {router,navigated,mounted};
}
test('初次规范化加载照常，接管前第二次链接走原生页面，保留参数与片段',async()=>{
 const f=fixture();assert.equal(await f.router.onBeforeRouteChange('/rcmg/'),undefined);
 assert.equal(await f.router.onBeforeRouteChange('/rcmg/examples/case.html?q=1#face'),false);
 assert.deepEqual(f.navigated,['https://example.test/rcmg/examples/case.html?q=1#face']);
});
test('已接管恢复原钩子，正常站内切换不强制重载',async()=>{
 const calls=[];let context;const prior=function(href){context=this;calls.push(href);},f=fixture(prior);await f.router.onBeforeRouteChange('/rcmg/');assert.equal(context,f.router);
 f.mounted();assert.equal(f.router.onBeforeRouteChange,prior);f.router.onBeforeRouteChange('/next');assert.deepEqual(f.navigated,[]);assert.equal(calls.at(-1),'/next');
});
test('接管前尊重原路由拒绝，不吞掉导航异常',async()=>{
 const f=fixture(()=>false);await f.router.onBeforeRouteChange('/rcmg/');assert.equal(await f.router.onBeforeRouteChange('/next'),false);assert.deepEqual(f.navigated,[]);
 const router={};guardHydrationNavigation(router,{currentHref:()=> 'https://example.test/',navigate:()=>{throw new Error('navigation failed');}});
 await router.onBeforeRouteChange('/');await assert.rejects(router.onBeforeRouteChange('/next'),/navigation failed/);
});
test('接管完成不能覆盖其它负责人的后继钩子',()=>{
 const f=fixture(),next=()=>false;f.router.onBeforeRouteChange=next;f.mounted();assert.equal(f.router.onBeforeRouteChange,next);
});
