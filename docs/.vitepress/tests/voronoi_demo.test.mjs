// 可复制模块必须独立可解析；参数真实改作者输入与显示域，而非固定动画。
import test from 'node:test';
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {voronoiCode,voronoiModel,voronoiPresentation,voronoiPresets} from '../components/voronoi_demo.mjs';
test('原作者重放与Voronoi裁剪代码合成后不产生同名const',async()=>{
 for(const params of Object.values(voronoiPresets())){
  const code=voronoiCode(await voronoiModel(params),[],voronoiPresentation(params));
  const result=spawnSync(process.execPath,['--check','--input-type=module'],{input:code,encoding:'utf8'});
  assert.equal(result.status,0,result.stderr);
 }
});
test('域半宽为m，不再错误乘模板单位；特殊作者也保原点和单位',async()=>{
 const params={...voronoiPresets().disconnected,size_m:2,origin_m:100};
 const model=await voronoiModel(params),domain=voronoiPresentation(params).domain;
 assert.deepEqual(model.coordinates,[100,108,100,96]);
 assert.equal(Math.min(...domain.coordinates),96);assert.equal(Math.max(...domain.coordinates),104);
});
test('点数和种子改变真实输入，同一种子可精确重放',async()=>{
 const p=voronoiPresets().box,a=await voronoiModel(p),b=await voronoiModel({...p,seed:p.seed+1});
 assert.notDeepEqual(a,b);assert.deepEqual(a,await voronoiModel(p));
 assert.equal((await voronoiModel({...p,count:31})).source_ids.length,31);
});
