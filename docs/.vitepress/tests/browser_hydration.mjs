// 真实网络时序回归：只延后初始页面模块，不替换WASM、计算结果或导航答案。
import assert from 'node:assert/strict';
export async function checkHydrationNavigation({page,url,run,returned}){
 await run('冷启动页面模块未就绪时点击SSR链接仍正常导航',async item=>{
  const pattern=/\/assets\/examples_showcase-polygon-offset\.md\.[^/]+\.lean\.js(?:\?|$)/;
  let documents=0;const navigation=request=>{if(request.isNavigationRequest()&&new URL(request.url()).pathname.endsWith('/examples/showcase-polygon-offset/expand.html'))documents++;};page.on('request',navigation);
  let requested,release,timer;const started=new Promise((r,j)=>{requested=()=>{clearTimeout(timer);r();};timer=setTimeout(()=>j(new Error('Initial module request was not observed')),15000);}),hold=new Promise(r=>release=r);item.delayed_initial_requests=0;
  const delay=async route=>{
   item.delayed_initial_requests++;requested();await hold;
   try{await route.continue();}catch(error){if(route.request().failure()?.errorText!=='net::ERR_ABORTED')throw error;}
  };
  await page.route(pattern,delay);
  try{
   await page.goto(url+'examples/showcase-polygon-offset.html',{waitUntil:'domcontentloaded'});
   await started;
   await page.waitForFunction(()=>globalThis.__VITEPRESS__===true);
   const link=page.locator('.scenario-links a').first();
   // click等待正常文档跳转；初始模块仍被hold，不能等它才允许点击。
   const clicked=link.click();
   await page.waitForURL('**/examples/showcase-polygon-offset/expand.html',{waitUntil:'commit'});release();await clicked;
   const lab=page.locator('[data-lab]');await returned(lab);
   const receipt=JSON.parse(await lab.locator('.rcmg-result').textContent());assert.equal(receipt.input.mode,'offset');
   assert.ok(receipt.output.summary.area_m2>0);item.result=receipt.output.summary;
   assert.ok(item.delayed_initial_requests>0,'必须真正制造初始模块尚未返回的条件');
   assert.ok(documents>0,'初次接管前必须真正使用正常文档导航');item.early_document_requests=documents;
   await page.locator('.example-breadcrumb a').last().click();await page.waitForURL('**/examples/showcase-polygon-offset.html');
   await page.locator('.scenario-links a').first().click();await returned(page.locator('[data-lab]'));
   assert.equal(documents,item.early_document_requests,'接管后恢复原站内导航，不永久强制重载');
  }finally{clearTimeout(timer);release();page.off('request',navigation);await page.unroute(pattern,delay);}
 });
}
