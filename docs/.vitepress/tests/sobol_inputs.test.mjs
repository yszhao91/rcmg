import test from 'node:test';
import assert from 'node:assert/strict';
import {randomInput} from '../components/random_inputs.mjs';
test('Sobol调试输入保留二维数字网合同且按种子复现',async()=>{
 const base={count:64,shift_x:0,shift_y:0};
 const a=await randomInput('sobol-2d',42,base),b=await randomInput('sobol-2d',42,base),c=await randomInput('sobol-2d',7,base);
 assert.deepEqual(a,b);assert.notDeepEqual(a,c);assert.deepEqual(base,{count:64,shift_x:0,shift_y:0});
 assert.equal(a.count&(a.count-1),0);assert.ok(a.count>=8&&a.count<=1024);
 for(const key of ['shift_x','shift_y'])assert.ok(Number.isInteger(a[key])&&a[key]>=0&&a[key]<=0xffffffff);
});
