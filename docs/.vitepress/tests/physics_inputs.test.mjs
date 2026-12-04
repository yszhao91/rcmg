// 场景采样预审：有限米制输入、签名样本、种子重放；结果仍由Rust Owner计算。
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {randomInput} from '../components/random_inputs.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
const presets=catalog.examples.find(e=>e.id==='showcase-physics-body-data').runtime.presets;
test('物理输入使用有限米制尺度、合法单位旋转，且不修改作者预设',async()=>{
  for(const input of Object.values(presets)) {
    const original=structuredClone(input), a=await randomInput('physics-body-data',42,input);
    assert.deepEqual(a,await randomInput('physics-body-data',42,input));
    assert.notDeepEqual(a,await randomInput('physics-body-data',43,input));
    assert.deepEqual(input,original);
    assert.ok(a.position_m.every(x=>x>=-5&&x<=5));
    assert.ok([[0,0,0,1],[0,0,1,0],[0,1,0,0]].some(q=>JSON.stringify(q)===JSON.stringify(a.rotation_xyzw)));
    if(a.kind==='box')assert.ok(a.half_extents_m.every(x=>x>=.1&&x<=2));
    else {
      assert.equal(a.heights.length,a.samples_x*a.samples_z);
      assert.ok(a.heights.every(x=>x>=-2&&x<=2));
      assert.ok(a.scale_m.every(x=>x>0));
    }
  }
});
