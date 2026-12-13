// 仅生成米制作者数据，内缩/闭合/相交均由原WASM计算。
const rectangle=(x,y,w,h)=>[[x,y],[x+w,y],[x+w,y+h],[x,y+h]];
export function offsetInput(input,stroke=false){
 for(const [key,value] of Object.entries(input))if(typeof value==='number'&&!Number.isFinite(value))throw new Error(`Nonfinite ${key}`);
 if(!Number.isInteger(input.join)||input.join<0||input.join>3)throw new Error('Invalid join');
 for(const key of ['width_m','height_m','half_width_m','neck_width_m','hole_width_m','gap_m'])if(key in input&&input[key]<=0)throw new Error(`Expected positive ${key}`);
 const w=input.width_m,h=input.height_m;let paths;
 if(!stroke){
  if(input.shape==='holes'){
   for(const key of ['columns','rows'])if(!Number.isInteger(input[key])||input[key]<1||input[key]>8)throw new Error('Demo rows/columns must be1..8');
   paths=[rectangle(0,0,w,h)];
   for(let y=0;y<input.rows;y++)for(let x=0;x<input.columns;x++)paths.push(rectangle((x+1)*w/(input.columns+1)-input.hole_width_m/2,(y+1)*h/(input.rows+1)-input.hole_width_m/2,input.hole_width_m,input.hole_width_m));
  }else if(input.shape==='neck'){
   const a=(h-input.neck_width_m)/2,b=(h+input.neck_width_m)/2;
   paths=[[[0,0],[.4*w,0],[.4*w,a],[.6*w,a],[.6*w,0],[w,0],[w,h],[.6*w,h],[.6*w,b],[.4*w,b],[.4*w,h],[0,h]]];
  }else if(input.shape==='islands')paths=[0,1,2].map(i=>rectangle(i*(w+input.gap_m),0,w,h));
  else if(input.shape==='corner')paths=[[[0,0],[w,0],[w,.3*h],[.35*w,.3*h],[.35*w,h],[0,h]]];
  else if(input.shape==='rectangle')paths=[rectangle(0,0,w,h)];
  else throw new Error('Unknown offset author shape');
 }else{
  if(!Number.isInteger(input.cap)||input.cap<0||input.cap>2||typeof input.closed!=='boolean')throw new Error('Invalid stroke cap/closed');
  if(input.shape==='line')paths=[[[0,0],[w,0]]];
  else if(input.shape==='corner')paths=[[[0,0],[.35*w,0],[.35*w,h],[w,.4*h]]];
  else if(input.shape==='crossing')paths=[[[0,0],[w,h]],[[0,h],[w,0]]];
  else if(input.shape==='rectangle')paths=[rectangle(0,0,w,h)];
  else throw new Error('Unknown stroke author shape');
 }
 let end=0;return {coordinates:paths.flat(2),ends:paths.map(p=>end+=p.length),paths};
}
export function offsetOptions(api,input){
 const o=new api.PlanarOffsetOptions(input.tolerance_m);
 for(const key of ['join','miter_limit','cap','arc_tolerance_m','max_work','max_output_bytes'])if(key in input)o[key]=input[key];
 return o;
}
