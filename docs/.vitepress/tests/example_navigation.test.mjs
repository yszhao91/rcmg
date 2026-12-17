import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {exampleNavigation,localExamplePath} from '../components/example_navigation.mjs';
import {examplePath,scenarios} from '../example_routes.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('首页侧栏按唯一catalog分类覆盖全部原生/Web入口及其输入情形，无平行清单',()=>{
 const nav=exampleNavigation(catalog),rows=nav.groups.flatMap(g=>g.entries);
 assert.equal(nav.total,catalog.examples.length);assert.equal(rows.length,catalog.examples.length);
 assert.equal(new Set(rows.map(e=>e.id)).size,rows.length);
 assert.deepEqual(rows.map(e=>e.id).sort(),catalog.examples.map(e=>e.id).sort());
 for(const row of rows)assert.deepEqual(row.variants,scenarios(catalog.examples.find(e=>e.id===row.id)));
 assert.deepEqual(nav.groups.map(g=>g.id),catalog.navigation_groups.filter(g=>rows.some(e=>e.navigation_group===g.id)).map(g=>g.id));
});
test('主页/模块/案例共用菜单；精确识别base、案例和输入情形而不误认邻近地址',()=>{
 assert.equal(exampleNavigation(catalog,{path:'/rcmg/',base:'/rcmg/'}).activeEntry,undefined);
 const entry=catalog.examples.find(e=>e.input_scenarios?.length),variant=scenarios(entry)[0];
 const nav=exampleNavigation(catalog,{path:'/rcmg'+examplePath(entry,variant)+'?debug=1',base:'/rcmg/'});
 assert.equal(nav.activeEntry,entry.id);assert.equal(nav.activeScenario,variant.id);assert.equal(nav.activeGroup,entry.navigation_group);
 assert.equal(localExamplePath('/rcmgish/examples/a.html','/rcmg/'),'/rcmgish/examples/a.html');
});
test('搜索支持中文、英文、模块和单独情形，无结果不抛错、不改变原目录',()=>{
 const snapshot=JSON.stringify(catalog);
 for(const query of ['圆柱','boolean','rcmg-constraints'])assert.ok(exampleNavigation(catalog,{query}).matched>0,query);
 const none=exampleNavigation(catalog,{query:'no-such-example-91837'});assert.equal(none.matched,0);assert.equal(none.groups.length,0);
 assert.equal(JSON.stringify(catalog),snapshot);
});

test('管廊对照属于建模示例，四视图共用空间扫掠的入口与六个独立情形',()=>{
 const path='/examples/showcase-cad-space-sweep.html';
 for(const query of ['双孔管廊转角对照','空间折线精确扫掠','四视图','Round Join','Fillet Sweep','Twin duct']){
  const nav=exampleNavigation(catalog,{path,query});
  assert.equal(nav.activeGroup,'modeling');
  const entry=nav.groups.find(g=>g.id==='modeling')?.entries.find(e=>examplePath(e)===path);
  assert.equal(entry?.runtime.case_id,'cad-space-sweep',query);
  assert.deepEqual(entry.variants.map(s=>s.id),['round','fillet','mixed','square','bevel','miter']);
 }
});
