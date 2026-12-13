// 只生成作者输入、转换正式WASM结果和绘图；不提供第二份DT/最近邻内核。
import catalog from '../../examples/catalog.json' with {type:'json'};
import {seedWords} from './seed_words.mjs';
export const delaunayPresets=()=>catalog.examples.find(e=>e.id==='web_delaunay_edit').runtime.presets;
const circle=[[5,0],[4,3],[3,4],[0,5],[-3,4],[-4,3],[-5,0],[-4,-3],[-3,-4],[0,-5],[3,-4],[4,-3]];
export async function delaunayModel(params){
 for(const [key,min,max] of [['count',0,512],['family',0,4],['seed',0,4294967295],['strategy',0,2],['star_limit',0,4096]])if(!Number.isInteger(params[key])||params[key]<min||params[key]>max)throw new Error(`Invalid ${key}`);
 if(!Number.isFinite(params.size_m)||params.size_m<=0||params.size_m>10000||!Number.isFinite(params.origin_m)||Math.abs(params.origin_m)>1e12)throw new Error('Invalid demo dimensions');
 const words=await seedWords('delaunay-edit',params.seed,2*params.count),xy=[],ids=[];
 for(let i=0;i<params.count;i++){
  let x=20*words[2*i]-10,y=20*words[2*i+1]-10;
  if(params.family===1){x=i; y=0;}
  if(params.family===2)[x,y]=circle[i%circle.length];
  if(params.family===3){x=i;y=(words[2*i+1]-.5)*1e-8;}
  if(params.family===4&&i%4===3){x=20*words[0]-10;y=20*words[1]-10;}
  xy.push(params.origin_m+x*params.size_m,params.origin_m+y*params.size_m);ids.push(String(i));
 }
 return {coordinates:xy,source_ids:ids,options:{strategy:params.strategy,max_sources:1024,max_sites:1024,max_work:2000000,max_local_star_degree:params.star_limit}};
}
export function buildDelaunay(api,model){
 const options=new api.DelaunayOptions();Object.assign(options,model.options);
 try{return new api.DelaunayGraph(new Float64Array(model.coordinates),new BigUint64Array(model.source_ids.map(BigInt)),options);}finally{options.free();}
}
export function delaunaySnapshot(graph){
 const s=graph.snapshot(1048576);
 try{return packDelaunayResult(s);}finally{s.free();}
}
export const packDelaunayResult=s=>({coordinates:[...s.coordinates],sourceIds:[...s.sourceIds].map(String),sourceEnds:[...s.sourceEnds],edges:[...s.edges],triangles:[...s.triangles],oppositeHalfedges:[...s.oppositeHalfedges],hull:[...s.hull],revision:String(s.revision),dimension:s.dimension,outputBytes:s.outputBytes});
export function applyDelaunayEdit(graph,operation){
 const update=operation.kind==='insert'?graph.insert(BigInt(operation.id),...operation.xy):operation.kind==='move'?graph.movePoint(BigInt(operation.id),...operation.xy):operation.kind==='remove'?graph.remove(BigInt(operation.id)):null;
 if(!update)throw new Error('Unknown edit');
 try{return {mode:update.mode,before:String(update.before),after:String(update.after),work_units:update.work_units,old_degree:update.old_degree};}finally{update.free();}
}
export function delaunayScene(s,selected,hovered){
 const point=i=>[s.coordinates[2*i],s.coordinates[2*i+1],0],lines=[],triangles=[];
 for(let i=0;i<s.edges.length;i+=2)lines.push({points:[point(s.edges[i]),point(s.edges[i+1])],color:'#3973a8',dots:false});
 for(let i=0;i<s.triangles.length;i+=3)triangles.push(s.triangles.slice(i,i+3).map(point));
 if(s.hull.length>1)lines.push({points:[...s.hull,s.hull[0]].map(point),color:'#18866e',dots:false});
 for(let i=0,start=0;i<s.sourceEnds.length;i++){
  const ids=s.sourceIds.slice(start,s.sourceEnds[i]);start=s.sourceEnds[i];
  lines.push({points:[point(i)],color:ids.includes(selected)?'#d54166':ids.includes(hovered)?'#c57927':'#275f9d',points_only:true});
 }
 // 空集显示固定参考框，仍保持维数Empty，不伪造站点/三角。
 if(!s.coordinates.length)lines.push({points:[[-1,-1,0],[1,-1,0],[1,1,0],[-1,1,0],[-1,-1,0]],color:'#b5bdcc',dots:false});
 return {dimension:2,lines,triangles,labels:[]};
}
export function delaunayCode(model,operations){
 return ['// 0.2 development: matching generated pkg required; npm0.1.0 does not include this API.',
  'import init, * as rcmg from "./pkg/rcmg_ffi.js";','await init();',`const model = ${JSON.stringify(model,null,2)};`,
  'const options = new rcmg.DelaunayOptions();','Object.assign(options, model.options);',
  'const graph = new rcmg.DelaunayGraph(new Float64Array(model.coordinates), new BigUint64Array(model.source_ids.map(BigInt)), options);','options.free();',
  ...operations.map(op=>`graph.${op.kind==='move'?'movePoint':op.kind==='insert'?'insert':'remove'}(${op.id}n${op.xy?', '+op.xy.join(', '):''}).free();`),
  'const s = graph.snapshot(1048576);','const result = { coordinates: [...s.coordinates], sourceIds: [...s.sourceIds].map(String), sourceEnds: [...s.sourceEnds], edges: [...s.edges], triangles: [...s.triangles], oppositeHalfedges: [...s.oppositeHalfedges], hull: [...s.hull], revision: String(s.revision), dimension: s.dimension, outputBytes: s.outputBytes };',
  's.free(); graph.free();','console.log(result);',''].join('\n');
}
export const delaunayExperiment={id:'delaunay-edit',api:'DelaunayGraph',editorKind:'delaunay',title:'点集Delaunay编辑',description:'单击加点、拖点、删除；蓝线三角网、绿色凸包，重复点保留身份。',presets:delaunayPresets()};
