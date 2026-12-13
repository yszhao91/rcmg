// 只通过已安装包消费；独立解析预期，不引用源码/演示内核。
export function verifyRelease2(api){
 const require_=(ok,message)=>{if(!ok)throw new Error(message);};
 const near=(a,b)=>require_(Math.abs(a-b)<1e-8,`${a} != ${b}`);
 const f=v=>new Float64Array(v),u=v=>new Uint32Array(v);
 const boolean=new api.PlanarBooleanOptions(1e-9);boolean.operation=api.PlanarBooleanOperation.Union;
 const union=api.polygonBoolean(f([0,0,2,0,2,2,0,2]),u([4]),f([1,1,3,1,3,3,1,3]),u([4]),boolean);
 try{near(union.estimatedAreaM2,7);require_(union.sourceEdges.length>0,'Boolean来源丢失');}finally{union.free();boolean.free();}
 const offset=new api.PlanarOffsetOptions(1e-9);offset.join=api.PlanarJoin.Miter;offset.cap=api.PlanarCap.Square;
 const expanded=api.polygonOffset(f([0,0,10,0,10,6,0,6]),u([4]),1,offset),material=expanded.takeMaterial(),normalized=expanded.takeNormalizedInput();
 try{near(material.estimatedAreaM2,96);near(normalized.estimatedAreaM2,60);require_(expanded.generatedSourceKinds.length>0,'生成来源丢失');}
 finally{material.free();normalized.free();expanded.free();}
 const stroke=api.polylineStroke(f([0,0,10,0]),u([2]),false,1,offset),band=stroke.takeMaterial(),empty=stroke.takeNormalizedInput();
 try{near(band.estimatedAreaM2,24);require_(empty.coordinates.length===0,'开放线不应变成填充作者材料');}finally{band.free();empty.free();stroke.free();offset.free();}
 const options=new api.DelaunayOptions();options.strategy=api.DelaunayStrategy.Incremental;
 const huge=18446744073709551615n,graph=new api.DelaunayGraph(f([0,0,2,0,0,2,0,0]),new BigUint64Array([1n,2n,3n,huge]),options);options.free();
 try{
  require_(graph.siteCount===3&&graph.sourceCount===4,'重复位置来源不完整');
  const update=graph.movePoint(huge,.5,.5);require_(update.after===1n,'BigInt修订无效');update.free();
  require_(graph.nearestSources(.5,.5,8)[0]===huge,'u64身份被Number窄化');
  const dual=graph.voronoi(1048576),primal=dual.takePrimal(),copy=primal.coordinates;
  try{require_(dual.edgeKinds.length===primal.edges.length/2,'原/对偶关系错误');require_(dual.vertexBounds.length===dual.vertices.length*2,'外心包围错误');}
  finally{primal.free();dual.free();}
  require_(copy.length>0&&copy.every(Number.isFinite),'free破坏已复制数组');
 }finally{graph.free();}
 const twoOptions=new api.DelaunayOptions(),two=new api.DelaunayGraph(f([-1,0,1,0]),new BigUint64Array([10n,20n]),twoOptions);twoOptions.free();
 const clip=new api.VoronoiClipOptions();clip.fill_rule=api.PlanarFillRule.EvenOdd;
 const cell=two.clipVoronoiCell(10n,f([-2,-2,2,-2,2,2,-2,2,-.5,-.5,.5,-.5,.5,.5,-.5,.5]),u([4,8]),clip),region=cell.takeMaterial();
 try{near(region.estimatedAreaM2,7.5);require_(cell.neighborSources[0]===20n,'邻域身份错误');require_(cell.constructionError<=clip.tolerance_m,'构造误差超限');}
 finally{region.free();cell.free();clip.free();two.free();}
 return {material_union:7,offset:96,stroke:24,clipped_cell:7.5,original_bigint:String(huge),ownership:'copied arrays survive free; take transfers once'};
}
