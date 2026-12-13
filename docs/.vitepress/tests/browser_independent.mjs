// 真实独立页面、唯一算法实例、输入情形与旧链接迁移；没有注入几何答案。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {readFile,writeFile,mkdir,copyFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {examplePath,scenarios} from '../example_routes.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertMidpoint} from '../../../examples/showcase/midpoint-oracle.mjs';
export async function checkIndependent({page,url,catalog,run,returned,pixels,output,directory,delivery=false}){
 const route=path=>url+path.replace(/^\//,'');
 const web=catalog.examples.filter(e=>e.kind==='web_lab');
 await run('目录分开单项、综合和源码，未选例子不加载WASM',async item=>{
  const wasm=[];const observe=request=>{if(request.url().includes('.wasm'))wasm.push(request.url());};page.on('request',observe);
  await page.goto(url+'examples.html');await page.getByLabel('示例类型',{exact:true}).waitFor();
  await page.waitForFunction(()=>!document.querySelector('.directory-controls select')?.disabled);
  assert.equal(await page.getByLabel('示例类型',{exact:true}).inputValue(),'atomic');
  assert.equal(await page.locator('[data-directory-entry]').count(),web.filter(e=>e.presentation_tier!=='workflow').length);
  assert.equal(await page.locator('[data-lab]').count(),0);assert.equal(wasm.length,0);page.off('request',observe);
  // 目录沿唯一catalog增长；仍逐项核对身份，不能靠固定数量漏掉新增源码示例。
  for(const [kind,expected] of [['workflow',web.filter(e=>e.presentation_tier==='workflow')],['source',catalog.examples.filter(e=>e.kind!=='web_lab')]]) {
   await page.getByLabel('示例类型',{exact:true}).selectOption(kind);
   assert.deepEqual((await page.locator('[data-directory-entry]').evaluateAll(rows=>rows.map(r=>r.dataset.directoryEntry))).sort(),expected.map(e=>e.id).sort());
  }
  await page.getByLabel('示例类型',{exact:true}).selectOption('all');assert.equal(await page.locator('[data-directory-entry]').count(),catalog.examples.length);
  await page.locator('.rcmg-directory input').fill('窄颈');await page.locator('.rcmg-directory details[open] a').first().waitFor();assert.ok(await page.locator('.rcmg-directory details[open] a').count()>0);
  await page.screenshot({path:resolve(output,'independent-directory.png'),fullPage:true});item.entry_count=catalog.examples.length;
 });
 await run('所有独立入口与情形页面均有自身SSR身份，页面数量不算算法数量',async item=>{
  item.routes=[];item.artifacts=[];
  const targets=catalog.examples.flatMap(entry=>[undefined,...scenarios(entry)].map(scenario=>({entry,scenario})));
  async function check({entry,scenario}){
   const path=examplePath(entry,scenario),response=await page.request.get(route(path),{timeout:120000});assert.equal(response.status(),200,path);
   const html=await response.text();assert.ok(html.includes(`data-example-page="${entry.id}"`),path);
   assert.ok(scenario?html.includes(`data-input-scenario="${scenario.id}"`):/\sdata-input-scenario(?:=""|(?=\s|>))/.test(html),path);item.routes.push(path);
   const expected=await readFile(resolve(directory,path.slice(1)));const sha=b=>createHash('sha256').update(b).digest('hex');
   assert.equal(sha(await response.body()),sha(expected),path+' must match this site build');item.artifacts.push({path,bytes:expected.length,sha256:sha(expected)});
  }
  // 独立HTTP/文件核对共用同一快照，有限并发避免把网络等待串成几分钟。
  for(let i=0;i<targets.length;i+=8)await Promise.all(targets.slice(i,i+8).map(check));
  assert.equal(new Set(item.routes).size,item.routes.length);
 });
 await run('每个交互入口或情形独立运行，只有本例参数和一个画布',async item=>{
  item.pages=[];const copied=[];
  // 使用读者实际点击的目录链接；保留同一文档会话，不为每一例强制冷启动整份WASM。
  async function open(entry,scenario){
   await page.getByRole('link',{name:'单项算法',exact:true}).first().click();await page.waitForURL('**/examples.html');
   await page.getByLabel('示例类型',{exact:true}).selectOption('all');await page.locator('.rcmg-directory input').fill('');
   await page.locator(`[data-directory-entry="${entry.id}"]>a`).click();await page.waitForURL('**'+examplePath(entry));
   if(scenario){await page.locator(`.scenario-links a[href$="${examplePath(entry,scenario)}"]`).click();await page.waitForURL('**'+examplePath(entry,scenario));}
   await page.locator(`[data-example-page="${entry.id}"][data-input-scenario="${scenario?.id||''}"]`).waitFor();
  }
  const chosen=delivery?web.filter(e=>['showcase-interval-midpoint','showcase-boolean-exact-cylinder','showcase-polygon-offset','showcase-constraint-system-rectangle','web_segment_pair'].includes(e.id)):web;
  item.scope=delivery?'线上重点交互；全部独立页面另逐字节核对。本地完整交互不重复算作线上覆盖。':'全部独立交互页面';
  for(const entry of chosen){
   const choices=scenarios(entry),targets=choices.length?choices:[undefined];
   for(const scenario of targets){
    const path=examplePath(entry,scenario);await open(entry,scenario);
    const lab=page.locator('[data-lab]');await returned(lab);assert.equal(await lab.count(),1);
    assert.equal(await page.locator('.rcmg-example-sidebar').count(),0);
    const data=JSON.parse(await lab.locator('.rcmg-result').textContent());
    if(scenario){assert.deepEqual(data.input,entry.runtime.presets[scenario.preset]);assert.equal(await lab.getByLabel('示例预设 / Preset',{exact:true}).count(),0);}
    if(entry.runtime?.case_id==='interval-midpoint')assertMidpoint(data.output,data.input);
    const {js,actual}=await executeCopiedJS(page,lab);assert.deepEqual(actual,data.output,path);
    if(entry.runtime?.case_id==='interval-midpoint')assertMidpoint(actual,data.input);
    await lab.locator('.rcmg-code-language select').selectOption('ts');
    await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    const ts=await page.evaluate(()=>navigator.clipboard.readText());copied.push({path,entry:entry.id,input:data.input,js,ts,result:actual});
    item.pages.push({path,entry:entry.id,scenario:scenario?.id,input:data.input,summary:data.output.summary});
    await writeFile(resolve(output,'independent-progress.json'),JSON.stringify({visited:item.pages.length,last:path})+'\n','utf8');
   }
  }
  const folder=resolve(output,'copied-typescript');await mkdir(folder,{recursive:true});
  for(const [sub,name] of [['pkg','rcmg_ffi'],['showcase','rcmg_showcase']]){
   await mkdir(resolve(folder,sub),{recursive:true});
   await copyFile(resolve(directory,'demos',sub,name+'.d.ts'),resolve(folder,sub,name+'.d.ts'));
  }
  for(const [index,sample] of copied.entries())await writeFile(resolve(folder,`sample-${index}.ts`),sample.ts,'utf8');
  await writeFile(resolve(output,'copied-code-results.json'),JSON.stringify(copied,null,2)+'\n','utf8');
  item.actual_copied_js_executions=copied.length;item.copied_typescript_files=copied.length;
 });
 await run('偏移独立页面保留本情形、实时变化、复制代码与返回后的输入',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='polygon-offset'),scenario=scenarios(entry)[0];
  await page.goto(route(examplePath(entry,scenario)));let lab=page.locator('[data-lab]');await returned(lab);
  const before=await pixels(lab);await lab.locator('[data-parameter=distance_m]').fill('2');
  await page.waitForFunction(()=>{const e=document.querySelector('[data-lab]');return e?.dataset.state==='returned'&&JSON.parse(e.querySelector('.rcmg-result').textContent).input.distance_m===2;});
  assert.notEqual(await pixels(lab),before);assert.equal(JSON.parse(await lab.locator('.rcmg-result').textContent()).output.summary.area_m2,140);
  const copy=await executeCopiedJS(page,lab);assert.deepEqual(copy.actual,JSON.parse(await lab.locator('.rcmg-result').textContent()).output);
  await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();await page.screenshot({path:resolve(output,'independent-offset.png'),fullPage:true});
  await page.locator('.example-breadcrumb a').last().click();await page.waitForURL('**/examples/showcase-polygon-offset.html');assert.equal(await page.locator('[data-lab]').count(),0);
  await page.goBack();lab=page.locator('[data-lab]');await returned(lab);assert.equal(await lab.locator('[data-parameter=distance_m]').inputValue(),'2');
  await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);item.generated=JSON.parse(await lab.locator('.rcmg-result').textContent()).input;
  assert.equal(item.generated.mode,'offset');assert.ok(item.generated.distance_m>0);assert.equal(item.generated.paths_m.length,1);
 });
 await run('数值修复独立演示保留最小正数，旧链接直接迁移，窄屏可用',async item=>{
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='interval-midpoint'),scenario=scenarios(entry)[0];
  await page.goto(route(examplePath(entry,scenario)));const lab=page.locator('[data-lab]');await returned(lab);
  const data=JSON.parse(await lab.locator('.rcmg-result').textContent());assertMidpoint(data.output,data.input);assert.equal(data.output.summary.midpoint_bits_hex,'0000000000000001');
  const copied=await executeCopiedJS(page,lab);assertMidpoint(copied.actual,data.input);await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
  await page.screenshot({path:resolve(output,'independent-midpoint.png'),fullPage:true});item.midpoint=data;
  await page.goto(url+'labs.html#showcase-polygon-offset');await page.waitForURL('**/examples/showcase-polygon-offset.html');
  assert.equal(await page.locator('.scenario-links a').count(),scenarios(catalog.examples.find(e=>e.runtime?.case_id==='polygon-offset')).length);assert.equal(await page.locator('[data-lab]').count(),0);
  await page.locator('.scenario-links a').first().click();await returned(page.locator('[data-lab]'));
  await page.setViewportSize({width:390,height:844});assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
  await page.screenshot({path:resolve(output,'independent-mobile.png'),fullPage:true});await page.setViewportSize({width:1400,height:1000});
 });
}
