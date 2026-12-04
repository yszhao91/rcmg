import test from 'node:test';
import assert from 'node:assert/strict';
import {r8Receipt,writeR8} from '../components/raster_receipt.mjs';

test('R8显示保持原生无符号字节、行优先布局和原回执，不补算噪声',()=>{
  const summary={width:3,height:2,r8_row_major:[0,127,255,128,1,254]};
  const original=structuredClone(summary), raster=r8Receipt(summary), rgba=new Uint8ClampedArray(24);
  assert.equal(raster.pixels,summary.r8_row_major);
  writeR8(raster,rgba);
  assert.deepEqual([...rgba],[0,0,0,255,127,127,127,255,255,255,255,255,128,128,128,255,1,1,1,255,254,254,254,255]);
  assert.deepEqual(summary,original);
  assert.equal(r8Receipt({hits:[]}),null);
});

test('损坏的回执显式拒绝，不能截断、钳位或伪造图像',()=>{
  for(const summary of [{width:2,height:2,r8_row_major:[0]},
    {width:1,height:1,r8_row_major:[256]},{width:1,height:1,r8_row_major:[-1]},
    {width:1,height:1,r8_row_major:[1.5]},{width:0,height:1,r8_row_major:[]}]) {
    assert.throws(()=>r8Receipt(summary));
  }
  assert.throws(()=>writeR8({pixels:[0]},new Uint8Array(3)));
});
