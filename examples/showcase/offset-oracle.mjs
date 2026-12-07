// 测试专用跨目标合同与独立显示覆盖oracle；不进入演示页面或生产计算。
// Rust/Windows与WASM的超越函数可差若干ULP，三角剖分也非唯一；不以数组同序冒充几何等价。
import assert from 'node:assert/strict';
const identities=/^(operand|contour|edge|path|index|dimension|input_vertices|regions|holes|pieces)$/;
function distance(p,a,b) {
  const dx=b[0]-a[0],dy=b[1]-a[1],l=dx*dx+dy*dy;
  const t=l?Math.max(0,Math.min(1,((p[0]-a[0])*dx+(p[1]-a[1])*dy)/l)):0;
  return Math.hypot(p[0]-a[0]-t*dx,p[1]-a[1]-t*dy);
}
function material(p,rings) {
  let inside=false;
  for(const r of rings)for(let i=0;i<r.length;i++) {
    const a=r[i],b=r[(i+1)%r.length];
    if(distance(p,a,b)<1e-7)return null;
    if((a[1]>p[1])!==(b[1]>p[1]) && p[0]<(b[0]-a[0])*(p[1]-a[1])/(b[1]-a[1])+a[0])inside=!inside;
  }
  return inside;
}
function cross(a,b,p) {return (b[0]-a[0])*(p[1]-a[1])-(b[1]-a[1])*(p[0]-a[0]);}
function inTriangle(p,[a,b,c]) {
  const signs=[cross(a,b,p),cross(b,c,p),cross(c,a,p)];
  return signs.every(s=>s>=-1e-12)||signs.every(s=>s<=1e-12);
}
export function assertOffsetMesh(output) {
  const s=output.summary,rings=s.boundaries.map(b=>b.points_m),points=rings.flat();
  const result={triangle_samples:0,area_m2:s.area_m2};
  for(const scene of [output.scene,output.frames[2].scene]) {
    const area=scene.triangles.reduce((sum,[a,b,c])=>sum+Math.abs(cross(a,b,c))*.5,0);
    assert.ok(Math.abs(area-s.area_m2)<=2e-10*Math.max(1,s.area_m2),'Displayed triangles do not have material area');
    if(!points.length) {assert.equal(scene.triangles.length,0);continue;}
    const xs=points.map(p=>p[0]),ys=points.map(p=>p[1]);
    const x0=Math.min(...xs),x1=Math.max(...xs),y0=Math.min(...ys),y1=Math.max(...ys);
    for(let j=0;j<13;j++)for(let i=0;i<17;i++) {
      const p=[x0+(x1-x0)*(i+.3137)/17,y0+(y1-y0)*(j+.4179)/13];
      const expected=material(p,rings);if(expected===null)continue;
      assert.equal(scene.triangles.some(t=>inTriangle(p,t)),expected,`Display coverage differs at ${p}`);result.triangle_samples++;
    }
  }
  return result;
}
export function comparePolygonOffset(actual,expected,input) {
  const report={numeric_leaves:0,max_absolute_difference:0,work_counts_identical:true,
    triangle_order:'not_required; independent area and membership checked'};
  function compare(a,b,path='output',field='') {
    if(typeof b==='number') {
      assert.ok(Number.isFinite(a),path);report.numeric_leaves++;
      if(field==='work_units') {
        assert.ok(Number.isSafeInteger(a)&&a>=0&&a<=input.max_work,path);
        if(a!==b)report.work_counts_identical=false;
      } else if(identities.test(field))assert.equal(a,b,path);
      else {
        const diff=Math.abs(a-b);assert.ok(diff<=2e-12*Math.max(1,Math.abs(a),Math.abs(b)),`${path}: ${a} != ${b}`);
        report.max_absolute_difference=Math.max(report.max_absolute_difference,diff);
      }
    } else if(field==='triangles') {
      assert.equal(a.length,b.length,path+'.length');
    } else if(b&&typeof b==='object') {
      assert.deepEqual(Object.keys(a),Object.keys(b),path);
      for(const k of Object.keys(b))compare(a[k],b[k],path+'.'+k,Array.isArray(b)?field:k);
    } else assert.equal(a,b,path);
  }
  compare(actual,expected);report.native_mesh=assertOffsetMesh(expected);report.wasm_mesh=assertOffsetMesh(actual);
  return report;
}
