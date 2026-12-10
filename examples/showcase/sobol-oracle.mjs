// 独立数字网分桶检查，仅验Rust输出，不在JS生成Sobol点或补算渲染答案。
import assert from 'node:assert/strict';
export function assertSobol(output,input){
 const points=output.summary.points;assert.equal(points.length,input.count);
 assert.equal(output.scene.lines.length,input.count+1);
 points.forEach(p=>{assert.equal(p.length,3);assert.equal(p[2],0);assert.ok(p.slice(0,2).every(v=>v>=0&&v<1));});
 const counts=Array(16).fill(0);for(const p of points)counts[Math.floor(p[0]*4)*4+Math.floor(p[1]*4)]++;
 assert.deepEqual(counts,output.summary.cells_4x4);
 const balanced=input.count>=16&&(input.count&(input.count-1))===0;
 if(balanced)assert.ok(counts.every(v=>v===input.count/16));
 assert.deepEqual(points[0],[input.shift_x/4294967296,input.shift_y/4294967296,0]);
 assert.equal(output.summary.prefix_is_power_of_two,(input.count&(input.count-1))===0);
}
