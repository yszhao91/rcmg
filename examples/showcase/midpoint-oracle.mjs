// 不借相对容差把最小正数错误地当作0；只检查闭区间/原端点及已知IEEE位模式。
import assert from 'node:assert/strict';
export function assertMidpoint(output,input){
 const s=output.summary,[lo,hi]=input.bounds;
 assert.equal(s.inside,true);assert.ok(s.midpoint>=lo&&s.midpoint<=hi);
 if(lo===hi)assert.equal(s.midpoint,lo);
 if(lo===Number.MIN_VALUE&&hi===Number.MIN_VALUE)assert.equal(s.midpoint_bits_hex,'0000000000000001');
 if(lo===-hi)assert.equal(s.midpoint,0);
}
