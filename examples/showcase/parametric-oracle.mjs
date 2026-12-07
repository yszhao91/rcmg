// 演示输入的独立解析oracle；只供验收，不向页面/库提供计算结果。
import assert from 'node:assert/strict';
export function assertParametricNative(output,input) {
  const {family,origin_m:o,scale_m:s,fraction:u,weight:w}=input;
  const summary=output.summary, pi=Math.PI;
  const a=(o+s)-o, b=(o+2*s)-o;
  let t=u,p=[0,0,0],d=[0,0,0],dd=[0,0,0],domain=[0,1];
  if(family==='line') { p=[o+a*u,s*u,0];d=[a,s,0]; }
  else if(['circle','circular-arc','ellipse','elliptic-arc'].includes(family)) {
    let angle,multiplier,rx,ry;
    if(family==='circle'||family==='ellipse') {domain=[0,2*pi];t=2*pi*u;angle=t;multiplier=1;}
    else if(family==='circular-arc') {angle=pi/2*u;multiplier=pi/2;}
    else {angle=.1+2.2*u;multiplier=2.2;}
    [rx,ry]=(family==='circle'||family==='circular-arc')?[a,a]:[s,s/2];
    p=[o+rx*Math.cos(angle),ry*Math.sin(angle),0];
    d=[-rx*Math.sin(angle)*multiplier,ry*Math.cos(angle)*multiplier,0];
    dd=[-rx*Math.cos(angle)*multiplier**2,-ry*Math.sin(angle)*multiplier**2,0];
    if(family==='circular-arc'&&u===1)p=[o,s,0];
  } else if(family==='parabola') {
    domain=[-1,2];t=-1+3*u;p=[o+s*t,s*t*t,0];d=[s,2*s*t,0];dd=[0,2*s,0];
  } else if(family==='hyperbola') {
    domain=[-1,1];t=-1+2*u;p=[o+s*Math.cosh(t),s*Math.sinh(t),0];
    d=[s*Math.sinh(t),s*Math.cosh(t),0];dd=[s*Math.cosh(t),s*Math.sinh(t),0];
  } else if(family==='bezier') {
    p=[o+2*a*u*(1-u)+b*u*u,4*s*u*(1-u),0];
    d=[2*a*(1-2*u)+2*b*u,4*s*(1-2*u),0];dd=[2*b-4*a,-8*s,0];
  } else if(family==='rational-quadratic'||family==='bspline') {
    const factor=family==='bspline'?3:1;
    if(factor===3){domain=[2,5];t=2+3*u;}
    // Bernstein多项式及商法则，独立于WASM的局部基递推/导曲线。
    const denominator=(1-u)**2+2*w*u*(1-u)+u*u;
    const firstDen=2*(w-1)*(1-2*u), secondDen=4*(1-w);
    const ns=[2*w*a*u*(1-u)+b*u*u,4*w*s*u*(1-u),0];
    const n1=[2*w*a*(1-2*u)+2*b*u,4*w*s*(1-2*u),0];
    const n2=[2*b-4*w*a,-8*w*s,0];
    p=ns.map(v=>v/denominator);
    d=n1.map((v,i)=>(v-p[i]*firstDen)/denominator);
    dd=n2.map((v,i)=>(v-p[i]*secondDen-2*d[i]*firstDen)/denominator/factor**2);
    d=d.map(v=>v/factor);p[0]+=o;
  } else throw new Error('Unknown oracle family: '+family);
  assert.equal(summary.precision,'native f64');assert.deepEqual(summary.native_domain,domain);
  assert.ok(Math.abs(summary.parameter-t)<=4*Number.EPSILON*Math.max(1,Math.abs(t)));
  const compare=(values,expected,floor,label)=>values.forEach((value,i)=>{
    assert.ok(Number.isFinite(value),`${label}[${i}] nonfinite`);
    assert.ok(Math.abs(value-expected[i])<=floor+2e-12*Math.abs(expected[i]),
      `${family} ${label}[${i}] ${value} != ${expected[i]}`);
  });
  compare(summary.point_m,p,8*Number.EPSILON*Math.max(Math.abs(o),s),'point');
  compare(summary.first_m_per_parameter,d,s*2e-12,'first');
  compare(summary.second_m_per_parameter2,dd,s*3e-12,'second');
}
