// 仅测试：以原f32整数格点作BigInt集合oracle；网页计算仍只调用WASM。
import assert from 'node:assert/strict';
const inside=(domain,n,d)=>{if(d<0n){n=-n;d=-d;}return domain==='infinite'||n>=0n&&(domain==='ray'||n<=d);};
const grid=value=>{const data=new DataView(new ArrayBuffer(4));data.setFloat32(0,value);const bits=data.getUint32(0),e=(bits>>>23)&255,f=BigInt(bits&0x7fffff);assert.notEqual(e,255);const n=e?(f+0x800000n)<<BigInt(e-1):f;return bits>>>31?-n:n;};
const sub=(a,b)=>a.map((x,i)=>x-b[i]);const cross=(a,b)=>a[0]*b[1]-a[1]*b[0];
function classify(s){
 const [a,b]=s.sources_m[0].map(p=>p.slice(0,2).map(grid)),[c,d]=s.sources_m[1].map(p=>p.slice(0,2).map(grid));
 const u=sub(b,a),v=sub(d,c),w=sub(c,a),den=cross(u,v);
 if(den!==0n)return inside(s.domains[0],cross(w,v),den)&&inside(s.domains[1],cross(w,u),den)?'point':'disjoint';
 if(cross(w,u)!==0n)return'disjoint';
 // 演示第一来源固定为水平两点，边界仍全部来自原f32作者，不以容差焊接。
 assert.equal(u[1],0n);const values=[a[0],b[0],c[0],d[0]];
 const bounds=(x,y,domain)=>domain==='infinite'?[null,null]:domain==='ray'?(x<y?[x,null]:[null,x]):[x<y?x:y,x<y?y:x];
 const [p,q]=bounds(values[0],values[1],s.domains[0]),[r,t]=bounds(values[2],values[3],s.domains[1]);
 const lo=p===null?r:r===null?p:p>r?p:r,hi=q===null?t:t===null?q:q<t?q:t;
 return lo!==null&&hi!==null?(lo>hi?'disjoint':lo===hi?'point':'overlap'):'overlap';
}
export function assertLinearQuery(output,input){
 const s=output.summary;assert.equal(s.source_unchanged,true);assert.ok(s.display_scale_m>0&&s.tolerance_m>0);
 assert.ok(output.scene.lines.every(l=>l.points.every(p=>p.every(Number.isFinite))));
 if(s.demo==='linear-domains'){
  assert.equal(s.complete_relation,true);assert.equal(s.relation,classify(s));
  if(s.relation==='disjoint')assert.equal(s.intersections.length,0);
  if(s.relation==='point'&&!s.storage_unresolved)assert.equal(s.intersections.length,1);
  for(const hit of s.intersections){
   for(const [i,t]of[hit.t1,hit.t2].entries()){
    assert.ok(s.domains[i]==='infinite'||t>=0&&(s.domains[i]==='ray'||t<=1));
    const [a,b]=s.sources_m[i];const error=Math.hypot(...a.slice(0,2).map((v,k)=>(v*(1-t)+b[k]*t-hit.point_m[k])/s.display_scale_m));
    assert.ok(error<=s.tolerance_m/s.display_scale_m+1e-12);
   }
  }
  if(s.relation==='overlap')assert.equal(s.boundaries_first_parameter.length,2);
 }else{
  assert.equal(s.demo,'curve-linear-query');assert.equal(s.complete_within_tolerance,false);
  assert.ok(s.unresolved.length>0&&s.unresolved.every(r=>r.ranges.length===1));
  const scale=s.display_scale_m,h=Math.fround(input.line_height_ratio*scale)/scale;
  for(const hit of s.intersections){
   const [x,y]=hit.point_m.map(v=>v/scale);const t=hit.t1;
   assert.ok(Math.abs(y-h)<=s.tolerance_m/scale+1e-12);
   if(input.family==='bezier')assert.ok(Math.hypot(x-(-1+2*t),y-(1-6*t+6*t*t))<4e-5);
   else assert.ok(Math.abs(Math.hypot(x,y)-1)<4e-5);
   assert.ok(input.domain==='infinite'||hit.t2>=0&&(input.domain==='ray'||hit.t2<=1));
  }
  // 非重根已知多项式横交，按实际f32高度的解析根；未知覆盖不豁免丢已知候选。
  if(input.family==='bezier'&&h>-.49&&h<.9&&s.tolerance_m/scale>=9e-6){
   const delta=12+24*h,roots=[(6-Math.sqrt(delta))/12,(6+Math.sqrt(delta))/12];
   const origin=s.line_points_m[0][0]/scale,step=(s.line_points_m[1][0]-s.line_points_m[0][0])/scale;
   const expected=roots.filter(t=>t>=0&&t<=1).filter(t=>{const p=(-1+2*t-origin)/step;return input.domain==='infinite'||p>=0&&(input.domain==='ray'||p<=1);});
   assert.equal(s.intersections.length,expected.length);for(let i=0;i<expected.length;i++)assert.ok(Math.abs(s.intersections[i].t1-expected[i])<4e-5);
  }
  if(input.family==='circle'&&input.domain==='infinite'&&h===0)assert.equal(s.intersections.length,2);
 }
}
