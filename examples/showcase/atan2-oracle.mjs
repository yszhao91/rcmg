// 独立解析偏导；相对误差检查不能让1e-200的非零导数被零冒充。
import assert from 'node:assert/strict';
const close=(actual,expected)=>{
 assert.ok(Number.isFinite(actual));
 if(expected===0)assert.ok(Math.abs(actual)<3e-14);
 else assert.ok(Math.abs(actual/expected-1)<3e-13,JSON.stringify({actual,expected}));
};
export function assertAngleAD(output,input,{expectedError=null}={}){
 const s=output.summary;assert.equal(s.demo,'atan2-differentiation');
 if(expectedError){assert.equal(s.accepted,false);assert.equal(s.error_code,expectedError);return;}
 assert.equal(s.accepted,true,JSON.stringify({input,s}));
 const sx=10**input.x_exponent,sy=10**input.y_exponent,x=input.x*sx,y=input.y*sy;
 assert.ok(x!==0||y!==0);close(s.angle_rad,Math.atan2(y,x));
 let fy,fx;
 // 用有界坐标比核验，既不求原平方和也不调用AD实现。
 if(Math.abs(x)>=Math.abs(y)){const r=y/x,d=1+r*r;fy=(1/x)/d;fx=-(r/x)/d;}
 else{const r=x/y,d=1+r*r;fy=(r/y)/d;fx=-(1/y)/d;}
 const ay=input.differentiate==='parameters'?sy:1,ax=input.differentiate==='parameters'?sx:1;
 const gy=fy*ay,gx=fx*ax;close(s.gradient_yx[0],gy);close(s.gradient_yx[1],gx);
 assert.deepEqual(s.variable_order,['y','x']);assert.equal(s.gradient_units,input.differentiate==='parameters'?'rad/parameter':'rad/m');
 if(input.order==='second'){
  close(s.hessian_yx[0][0],2*gy*(fx*ay));close(s.hessian_yx[1][1],-2*(fy*ax)*gx);
  close(s.hessian_yx[0][1],(fx*ay)*gx-gy*(fy*ax));close(s.hessian_yx[1][0],s.hessian_yx[0][1]);
 }
 assert.equal(output.scene.dimension,2);
}
