import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {stat} from 'node:fs/promises';
import {examplePath,scenarios} from '../example_routes.mjs';
export async function checkExampleMenu({page,url,run,returned,output,catalog,directory}){
 await run('文档主页分类侧栏：全部入口/情形、搜索直达、定位、中英文、窄屏和延迟WASM',async item=>{
  const requested=[];const track=r=>{if(r.url().endsWith('.wasm'))requested.push(r.url());};page.on('request',track);
  await page.goto(url);const menu=page.locator('[data-example-sidebar]');
  await menu.getByRole('searchbox').waitFor();await page.waitForFunction(()=>!document.querySelector('[data-example-sidebar] input').disabled);
  const initialEntries=await menu.locator('[data-example-menu-entry]').count();
  assert.equal(initialEntries,0,'折叠分类不应预先生成全部入口DOM');
  assert.equal(await menu.locator('.example-menu-variant').count(),0);
  await page.waitForTimeout(150);assert.equal(requested.length,0,'主页分类菜单不得加载示例WASM');
  // 按真实键盘展开分类和条目后核验全覆盖；不能以删掉目录或链接节省体积。
  const groups=menu.locator('details.example-menu-group');
  for(let i=0;i<await groups.count();i++){
   const group=groups.nth(i);await group.locator(':scope > summary').press('Space');
   await group.locator('[data-example-menu-entry]').first().waitFor({state:'attached'});
  }
  assert.equal(await menu.locator('[data-example-menu-entry]').count(),catalog.examples.length);
  const entries=menu.locator('details.example-menu-entry');
  for(let i=0;i<await entries.count();i++){
   const entry=entries.nth(i);await entry.locator(':scope > summary').press('Space');
   await entry.locator('.example-menu-variant').first().waitFor({state:'attached'});
  }
  const paths=catalog.examples.flatMap(e=>[examplePath(e),...scenarios(e).map(s=>examplePath(e,s))]);
  const actual=await menu.locator('a[href]').evaluateAll(links=>links.map(a=>new URL(a.href).pathname));
  for(const path of paths){assert.ok(actual.includes('/rcmg'+path),path);assert.ok((await stat(resolve(directory,path.slice(1)))).isFile(),path);}
  assert.equal(requested.length,0,'展开目录也不得运行示例WASM');
  for(let i=0;i<await entries.count();i++)await entries.nth(i).locator(':scope > summary').press('Space');
  await page.waitForFunction(()=>document.querySelectorAll('[data-example-sidebar] .example-menu-variant').length===0);
  for(let i=0;i<await groups.count();i++)await groups.nth(i).locator(':scope > summary').press('Space');
  await page.waitForFunction(()=>document.querySelectorAll('[data-example-menu-entry]').length===0);
  await menu.getByRole('searchbox').focus();
  item.entries=catalog.examples.length;item.routes=paths.length;item.homepage_wasm_requests=0;item.initial_entries=initialEntries;item.keyboard_expand_collapse_preserves_all_links=true;
  await page.screenshot({path:resolve(output,'homepage-categories.png'),fullPage:true});
  await menu.getByRole('searchbox').fill('圆柱');
  const entry=catalog.examples.find(e=>e.runtime?.case_id==='boolean-exact-cylinder'),variant=scenarios(entry)[0];
  const target=menu.locator(`[data-example-menu-entry="${entry.id}"]`);
  await target.getByRole('link',{name:variant.preset,exact:true}).click();
  await returned(page.locator('[data-lab]'));
  assert.equal(new URL(page.url()).pathname,'/rcmg'+examplePath(entry,variant));
  await page.locator('[data-example-sidebar] a[aria-current=page]').waitFor();
  const search=await menu.getByRole('searchbox').boundingBox();
  const selected=await menu.locator('a[aria-current=page]').boundingBox();
  assert.ok(search.y>=64&&search.y+search.height<300,'深层示例的搜索框应留在侧栏顶部');
  assert.ok(selected.y>=search.y+search.height,'定位项不能被固定搜索区遮挡');
  const sidebar=await menu.boundingBox(),article=await page.locator('[data-example-page]').boundingBox();
  assert.ok(article.x>=sidebar.x+sidebar.width,'侧栏不能覆盖案例内容');
  assert.equal(await page.locator('canvas').count(),1);
  await page.screenshot({path:resolve(output,'example-menu-current.png'),fullPage:true});
  await menu.getByRole('searchbox').fill('no-such-example-91837');
  await menu.getByText('没有匹配示例，请更换关键词。',{exact:true}).waitFor();
  await menu.getByRole('searchbox').fill('');
  await page.goto(url+'en/');await menu.getByRole('searchbox').waitFor();
  await menu.getByText(catalog.navigation_groups[0].title_en,{exact:false}).first().waitFor();
  await page.screenshot({path:resolve(output,'homepage-english-menu.png'),fullPage:true});
  await page.setViewportSize({width:390,height:844});await page.goto(url);
  await page.getByRole('button',{name:/^(示例与文档 \/ Menu|Menu|Examples and docs)$/}).click();
  await page.locator('.VPSidebar.open [data-example-sidebar]').waitFor();
  await menu.getByRole('searchbox').fill('约束');
  assert.ok(await menu.locator('[data-example-menu-entry]').count()>0);
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
  await page.screenshot({path:resolve(output,'mobile-example-menu.png'),fullPage:true});
  await page.setViewportSize({width:1400,height:1000});await page.emulateMedia({colorScheme:'dark'});await page.goto(url);
  await menu.getByRole('searchbox').waitFor();await page.screenshot({path:resolve(output,'dark-example-menu.png'),fullPage:true});
  page.off('request',track);
 });
}
