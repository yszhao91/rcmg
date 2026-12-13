// 作者生成/出站打包/显示与复制代码，几何只调用同一正式WASM图与Topo。
import catalog from '../../examples/catalog.json' with {type:'json'};
import {delaunayModel,packDelaunayResult,delaunayScene,delaunayCode} from './delaunay_demo.mjs';
export const voronoiPresets=()=>catalog.examples.find(e=>e.id==='web_voronoi_cells').runtime.presets;
export async function voronoiModel(params){
 const model=await delaunayModel({...params,family:params.family>4?0:params.family});
 if(params.family===5){model.coordinates=[0,4,0,-2].map(x=>params.origin_m+x*params.size_m);model.source_ids=['0','1'];}
 if(params.family===6){model.coordinates=[0,100,0,0].map(x=>params.origin_m+x*params.size_m);model.source_ids=['0','1'];}
 return model;
}
export function voronoiPresentation(params){
 if(![0,1].includes(params.mode)||![0,1,2].includes(params.domain)||!Number.isFinite(params.domain_size_m)||params.domain_size_m<=0||!Number.isFinite(params.tolerance_m)||params.tolerance_m<=0)throw new Error('Invalid Voronoi domain parameters');
 const r=params.domain_size_m,o=params.origin_m;
 const rings=params.domain===2?[[[-r,-r],[r,-r],[r,r],[r/2,r],[r/2,-r/2],[-r/2,-r/2],[-r/2,r],[-r,r]]]:[[[-r,-r],[r,-r],[r,r],[-r,r]]];
 if(params.domain===1)rings.push([[-r*.3,-r*.3],[r*.3,-r*.3],[r*.3,r*.3],[-r*.3,r*.3]]);
 const coordinates=[],ends=[];for(const ring of rings){for(const q of ring)coordinates.push(o+q[0],o+q[1]);ends.push(coordinates.length/2);}
 return {kind:'voronoi',mode:params.mode,domain:{coordinates,ends},tolerance_m:params.tolerance_m};
}
export function voronoiSnapshot(api,graph,presentation){
 const v=graph.voronoi(4194304),primal=v.takePrimal();
 let snapshot;
 try{
  snapshot={...packDelaunayResult(primal),voronoi:{vertices:[...v.vertices],vertexBounds:[...v.vertexBounds],exactPaths:[...v.exactPaths],edgeKinds:[...v.edgeKinds],edgeVertices:[...v.edgeVertices],edgeDirections:[...v.edgeDirections],lineOrigins:[...v.lineOrigins],zeroLengths:[...v.zeroLengths],cellEnds:[...v.cellEnds],cellKinds:[...v.cellKinds],incidences:[...v.incidences],outputBytes:v.outputBytes},presentation,cells:[]};
 }finally{primal.free();v.free();}
 if(presentation.mode===1){
  const o=new api.VoronoiClipOptions();o.tolerance_m=presentation.tolerance_m;let work=0,bytes=0;
  try{for(let i=0,begin=0;i<snapshot.sourceEnds.length;i++){
   if(snapshot.sourceEnds.length>128)throw new Error('裁剪演示最多128个站点；减少点数后生成');
   o.max_work=2000000-work;
   const id=snapshot.sourceIds[begin];begin=snapshot.sourceEnds[i];
   const result=graph.clipVoronoiCell(BigInt(id),new Float64Array(presentation.domain.coordinates),new Uint32Array(presentation.domain.ends),o),m=result.takeMaterial();
   try{
    work+=result.workUnits;bytes+=result.outputBytes;if(bytes>4194304)throw new Error('Voronoi demo output Capacity');
    const cell={site:i,sourceId:String(result.sourceId),coordinates:[...m.coordinates],ringEnds:[...m.ringEnds],regionEnds:[...m.regionEnds],area_m2:m.estimatedAreaM2,error_m:result.constructionError,neighbors:[...result.neighborSources].map(String),work_units:result.workUnits,output_bytes:result.outputBytes,triangles:[]};
    let firstRing=0;
    for(const regionEnd of cell.regionEnds){
     const start=firstRing===0?0:cell.ringEnds[firstRing-1],end=cell.ringEnds[regionEnd-1];
     const xy=cell.coordinates.slice(start*2,end*2),ends=cell.ringEnds.slice(firstRing,regionEnd).map(n=>n-start);
     const indices=api.triangulatePolygon(new Float64Array(xy),new Uint32Array(ends),presentation.tolerance_m,2000000);
     for(let j=0;j<indices.length;j+=3)cell.triangles.push([...indices.slice(j,j+3)].map(k=>[xy[2*k],xy[2*k+1],0]));
     firstRing=regionEnd;
    }
    snapshot.cells.push(cell);
   }finally{m.free();result.free();}
  }}finally{o.free();}
  snapshot.clipTotals={work_units:work,output_bytes:bytes,area_m2:snapshot.cells.reduce((n,c)=>n+c.area_m2,0)};
 }
 return snapshot;
}
const colors=['#75b8d1','#e7b96c','#a5c67b','#bb9bd0','#dd9c9b','#7ac9b9','#a5b6e2'];
export function voronoiScene(snapshot,selected,hovered,showPrimal=false){
 const primal=delaunayScene(snapshot,selected,hovered),lines=primal.lines.filter(l=>l.points_only),triangles=[],triangle_colors=[];
 if(showPrimal)lines.push(...primal.lines.filter(l=>!l.points_only).map(l=>({...l,color:'#b5bdcc'})));
 const domain=snapshot.presentation.domain;let begin=0;
 for(const end of domain.ends){const ring=[];for(let i=begin;i<end;i++)ring.push([domain.coordinates[2*i],domain.coordinates[2*i+1],0]);lines.push({points:[...ring,ring[0]],color:'#535f73',dots:false});begin=end;}
 if(snapshot.presentation.mode===1){
  for(const cell of snapshot.cells){
   const color=colors[cell.site%colors.length];triangles.push(...cell.triangles);triangle_colors.push(...cell.triangles.map(()=>color));let begin=0;
   for(const end of cell.ringEnds){const ring=[];for(let i=begin;i<end;i++)ring.push([cell.coordinates[2*i],cell.coordinates[2*i+1],0]);lines.push({points:[...ring,ring[0]],color:cell.sourceId===selected?'#d54166':'#397b79',dots:false});begin=end;}
  }
 }else{
  const v=snapshot.voronoi,point=i=>[v.vertices[2*i],v.vertices[2*i+1],0];
  // 仅显示窗口：无界方向延伸量为域对角线，真实Ray/Line合同保在原回执。
  const xs=domain.coordinates.filter((_,i)=>i%2===0),ys=domain.coordinates.filter((_,i)=>i%2===1),length=Math.hypot(Math.max(...xs)-Math.min(...xs),Math.max(...ys)-Math.min(...ys));
  for(let i=0;i<v.edgeKinds.length;i++){
   const kind=v.edgeKinds[i];let points;
   if(kind===0){if(v.zeroLengths[i])continue;points=[point(v.edgeVertices[2*i]),point(v.edgeVertices[2*i+1])];}
   else{const d=v.edgeDirections.slice(2*i,2*i+2),size=Math.hypot(...d),u=d.map(x=>x/size*length);const a=kind===1?point(v.edgeVertices[2*i]):[...v.lineOrigins.slice(2*i,2*i+2),0];points=[kind===1?a:[a[0]-u[0],a[1]-u[1],0],[a[0]+u[0],a[1]+u[1],0]];}
   lines.push({points,color:kind===0?'#148563':'#c57927',dots:false});
  }
 }
 const xs=domain.coordinates.filter((_,i)=>i%2===0),ys=domain.coordinates.filter((_,i)=>i%2===1);
 return {dimension:2,lines,triangles,triangle_colors,labels:[],display_bounds:[[Math.min(...xs),Math.min(...ys),0],[Math.max(...xs),Math.max(...ys),0]]};
}
export function voronoiCode(model,operations,presentation){
 // 复用原作者构建/重放合同，随后插入真正对偶/材料调用；不重新实现内核。
 const base=delaunayCode(model,operations).replace('s.free(); graph.free();','s.free();');
 const lines=[base,'const dual=graph.voronoi(4194304);','const primal=dual.takePrimal();','const voronoi={ vertices:[...dual.vertices], vertexBounds:[...dual.vertexBounds], edgeKinds:[...dual.edgeKinds], edgeVertices:[...dual.edgeVertices], edgeDirections:[...dual.edgeDirections], lineOrigins:[...dual.lineOrigins], zeroLengths:[...dual.zeroLengths], cellEnds:[...dual.cellEnds], cellKinds:[...dual.cellKinds], incidences:[...dual.incidences] };','primal.free(); dual.free();','console.log(voronoi);'];
 if(presentation.mode===1){
  lines.push(`const domain=${JSON.stringify(presentation.domain)};`,'const clipOptions=new rcmg.VoronoiClipOptions();',`clipOptions.tolerance_m=${presentation.tolerance_m};`,'const cells=[];','for(let i=0,begin=0;i<result.sourceEnds.length;i++){',' const id=BigInt(result.sourceIds[begin]);begin=result.sourceEnds[i];',' const cell=graph.clipVoronoiCell(id,new Float64Array(domain.coordinates),new Uint32Array(domain.ends),clipOptions);',' const material=cell.takeMaterial();',' cells.push({sourceId:String(cell.sourceId), coordinates:[...material.coordinates],ringEnds:[...material.ringEnds],regionEnds:[...material.regionEnds],area_m2:material.estimatedAreaM2,error_m:cell.constructionError});',' material.free();cell.free();','}','clipOptions.free();console.log(cells);');
 }
 return [...lines,'graph.free();',''].join('\n');
}
export const voronoiExperiment={id:'voronoi-cells',api:'DelaunayGraph',editorKind:'voronoi',title:'Voronoi对偶与有限区域',description:'绿线有限对偶，橙线无界方向；裁剪页显示彩色单元、孔与多片。',presets:voronoiPresets()};
