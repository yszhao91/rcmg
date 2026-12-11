// 测试专用解析线性span，不进入网页求值内核。
import assert from'node:assert/strict';
export function assertNativeDomain(output,input){
 const s=output.summary;assert.equal(s.demo,'native-domain-mapping');assert.equal(s.precision,input.precision);assert.equal(s.source_unchanged,true);
 const convert=input.precision==='f32'?Math.fround:x=>x;const eps=input.precision==='f32'?2**-23:Number.EPSILON;
 const t=convert(input.native_parameter),last=convert(input.last_x_m),start=convert(-(10**input.start_exponent));
 assert.equal(s.actual_native_parameter,t);assert.equal(s.last_x_m,last);assert.deepEqual(s.source_domain,[start,5]);
 const expected=t===5&&input.closed?0:3+(last-3)*t/5;
 assert.ok(Math.abs(s.point_x_m-expected)<=32*eps*Math.max(1,Math.abs(expected)),`native=${t}, expected${expected}, actual${s.point_x_m}`);
 if(t<5||!input.closed)assert.ok(Math.abs(s.derivative_x_m_per_native-(last-3)/5)<=32*eps*Math.max(1,Math.abs(last)));
 assert.ok(s.window_bounds_m);const lo=s.window_bounds_m.minimum,hi=s.window_bounds_m.maximum;
 assert.ok(lo[0]<=Math.min(input.closed?0:3,last)&&hi[0]>=Math.max(3,last));assert.ok(lo[1]<=0&&hi[1]>=0&&lo[2]<=0&&hi[2]>=0);
 assert.deepEqual(s.plot_window_native,[0,5]);assert.ok(output.scene.lines[1].points.every(p=>p[0]<5));
 assert.equal(output.scene.lines[2].points[0][0],t);assert.equal(output.scene.lines[2].points[0][1],s.point_x_m);
}
