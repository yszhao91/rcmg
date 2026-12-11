// 只核对轴对齐/互不相交孔的独立解析不变量；所有拓扑与显示仍由Rust Owner提供。
import assert from 'node:assert/strict';
const near=(a,b,budget=1e-10)=>assert.ok(Math.abs(a-b)<=budget,`${a} != ${b} (budget ${budget})`);
export function assertBoolean(output,input,id){
 const s=output.summary,r=s.final;assert.equal(s.demo,id);
 assert.equal(r.face_sources.length,r.faces);assert.ok(r.face_sources.every(row=>row.length>0));
 if(id==='boolean-copy-array'){
  const n=input.rows*input.columns,pitch=Math.fround(input.pitch_m),h=Math.fround(input.thickness_m),radius=Math.fround(Math.fround(input.radius_fraction)*pitch);
  const width=Math.fround((input.columns+1)*pitch),depth=Math.fround((input.rows+1)*pitch),blank=width*depth*h;
  const area=input.shape==='cylinder'?Math.PI*radius**2:4*radius**2;
  assert.equal(s.copy_count,n);assert.equal(s.steps.length,n);assert.equal(output.frames.length,n+1);
  near(input.shape==='cylinder'?s.cutter_radius_m:s.cutter_half_width_m,radius);
  s.steps.forEach((step,i)=>{
   assert.equal(step.audit_present,true);assert.equal(step.solids,1);assert.equal(step.inner_loops,2*(i+1));assert.equal(step.faces_with_holes,2);
   assert.equal(step.cylindrical_faces,input.shape==='cylinder'?i+1:0);
   const expected=blank-(i+1)*area*h;near(step.analytic_volume_m3,expected);
   const roundoff=blank*256*2**-23,curved=input.shape==='cylinder'?(i+1)*2*Math.PI*radius*step.mass_chord_tolerance_m*h:0;
   near(step.volume_m3,expected,roundoff+curved);near(step.volume_error_m3,step.volume_m3-expected);
  });
 }else{
  const scale=input.scale_m,o=Math.fround(input.origin_x_m),b=Math.fround(input.origin_x_m+2*scale+input.gap_m);
  const width=Math.fround(2*scale),depth=width,height=Math.fround(scale),aEnd=Math.fround(o+width),bEnd=Math.fround(b+width);
  near(s.stored_gap_m,b-aEnd);near(s.gap_quantization_error_m,s.stored_gap_m-input.gap_m);
  const overlap=Math.max(0,Math.min(aEnd,bEnd)-Math.max(o,b))*depth*height;
  const a=(aEnd-o)*depth*height,c=(bEnd-b)*depth*height;
  const expected={union:a+c-overlap,intersection:overlap,difference:a-overlap,xor:a+c-2*overlap}[input.operation];
  near(r.stored_axis_volume_m3,expected);near(r.volume_m3,expected,Math.max(1e-10,expected*2e-5));
  if(expected===0){assert.equal(r.solids,0);assert.equal(r.audit_present,false);}else assert.equal(r.audit_present,true);
 }
}
