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
 return {...(api.ConstraintSketch ? {sketch:verifySketch(api,require_)}:{}), material_union:7,offset:96,stroke:24,clipped_cell:7.5,original_bigint:String(huge),ownership:'copied arrays survive free; take transfers once'};
}

// 0.3 同时核验原 0.2 出站面。Node、浏览器主线程与 Worker 从各自的已安装入口调用。
function verifySketch(api,check){
 const data=Float64Array.of(0,0,0,0,-1,0,0,1,0,0,0,1);
 const close=(x,y)=>check(Math.abs(x-y)<1e-4,`unexpected value ${x} vs ${y}`);
 const project=api.projectCircularArc(data,false,Float64Array.of(2,0,0));
 close(project[0],.5);close(project[4],1);
 const cut=api.splitCircularArc(data,false,.5);
 check(cut.length===24,'split');close(cut[6],1);close(cut[15],1);
 const part=api.trimCircularArc(data,true,.25,.75);close(part[3],-Math.SQRT1_2);
 const line=Float32Array.of(1,-2,1,-1);
 const hits=api.intersectCircularArcLine(new Float32Array(data),false,line,1,1e-5);
 check(hits.length===6 && hits[5]===1,'ray tangency');close(hits[2],2);
 const rejected=(f,reason)=>{try{f()}catch(e){check(String(e).includes(reason),String(e));return}throw Error('expected '+reason)};
 rejected(()=>api.splitCircularArc(data,false,0),'ParameterOutside');
 rejected(()=>api.trimCircularArc(new Float64Array(12),false,.2,.8),'Degenerate');
 const s=new api.ConstraintSketch();
 try {
  const a=s.addPoint(-1,0,true),b=s.addPoint(1,0,true),c=s.addPoint(0,0,false);
  s.arcRadii(c,a,b);
  const h=s.arcSagitta(c,a,b,true,.5);
  // 第二个独立弧保持固定尺寸。局部编辑的自由度、秩和残差都只应统计第一弧。
  const d=s.addPoint(3,0,true),e=s.addPoint(5,0,true),f=s.addPoint(4,0,false);
  s.arcRadii(f,d,e);s.arcSagitta(f,d,e,true,.5);
  let r=s.solve();
  try {check(r.converged && r.remainingDof===0 && r.regionCount===2,'initial solve');close(s.pointsM()[5],-.75)} finally {r.free()}
  const old=s.fork();
  try {
   for(const value of [.8,1.,1.25,1.5,.5]){
    r=s.editLengths(Uint32Array.of(h),Float32Array.of(value));
    try {check(r.converged && r.regionCount===1 && r.remainingDof===0,'edit');close(s.pointsM()[5],(value-1/value)*.5);close(s.pointsM()[11],-.75)} finally {r.free()}
   }
   const before=s.pointsM();
   rejected(()=>s.editLengths(Uint32Array.of(h,h),Float32Array.of(.6,.7)),'InvalidInput');
   check(s.pointsM().every((v,i)=>v===before[i]),'partial batch');
   old.distance(a,b,3);
   r=old.solve();
   try {check(!r.converged && r.diagnostics().length>0 && r.pointRegions().length>0,'conflict')} finally {r.free()}
   close(old.pointsM()[5],-.75);
  }finally {old.free()}
  return {constraints:verifyConstraintFamilies(api,check,rejected),edits:5,conflict:true,arc_t:project[0],ray_t:hits[2]};
 }finally{s.free()}
}

// 原生 57 种约束在同一几何上分别写入，检查全局索引与实际求解。
// 下标由各构造器返回，混合实体不得以稠密点序号替代全局标识。
function verifyConstraintFamilies(api,check,rejected){
 const s=new api.ConstraintSketch();
 const v=(...values)=>Float32Array.of(...values);
 const o=v(0,0,0),x=v(1,0,0),y=v(0,1,0),z=v(0,0,1),xy=v(1,1,0);
 try{
  const a=s.addPoint(0,0,true),lx=s.addLine(o,x,true),b=s.addPoint(1,0,true);
  const ly=s.addLine(o,y,true),l2=s.addLine(y,xy,true);
  const c=s.addPoint(0,1,true),d=s.addPoint(1,1,true),e=s.addPoint(2,0,true);
  const mid=s.addPoint(.5,0,true),minus=s.addPoint(-1,0,true),dup=s.addPoint(0,0,true);
  const top=s.addPoint3(z,true),circle=s.addCircle(o,1,z,true),other=s.addCircle(v(2,0,0),1,z,true);
  const quarter=Math.PI/2,arc=s.addArc(o,1,0,quarter,z,true);
  const line=s.addCurveLine(o,x,true),bez=s.addBezier(v(0,0,0,.5,0,0,1,0,0),true);
  const t=s.addParameter(line,0,true),u=s.addParameter(bez,0,true);
  const weight=s.addWeightParameter(1,.01,8,true),rat=s.addRationalQuadratic(o,x,xy,1,true),axis=s.addLine(o,z,true);
  rejected(()=>s.addWeightParameter(1,0,8,false),'InvalidWeightRange');
  const cases=[
   s.curveWeight(rat,1,weight),s.normalAxis(circle,axis),s.curveDirection(line,t,lx,'same'),
   s.distance(a,b,1),s.distanceX(a,b,1),s.distanceY(a,c,1),s.distanceZ(a,top,1),
   s.pointLineDistancePoints(c,a,b,1,'left',z),s.parallelDistancePoints(Uint32Array.of(a,b,c,d),1,'left',z),
   s.angle(lx,ly,quarter,'ccw',z),s.parallel(lx,l2),s.perpendicular(lx,ly),
   s.coincident(a,dup),s.tangent(l2,circle,c),s.entityCircleTangent(circle,other,false),
   s.lineHorizontal(lx),s.lineVertical(ly),s.horizontal(a,b),s.vertical(a,c),
   s.collinear(a,b,e),s.symmetric(b,minus,ly),s.equalLength(lx,ly),s.equalRadius(circle,other),
   s.equalDistance(a,b,c,d),s.radius(circle,1),s.diameter(circle,2),s.entityArcLength(arc,quarter),
   s.lockCoordinate(b,'x',1),s.fixed(mid),s.pointOnLine(mid,lx),s.pointOnCircle(b,circle),
   s.lineMidpoint(mid,lx),s.concentric(circle,arc),s.anglePoints(Uint32Array.of(a,b,a,c),quarter,'minor',z),
   s.parallelPoints(a,b,c,d),s.perpendicularPoints(a,b,a,c),s.pointOnLinePoints(mid,a,b),
   s.pointOnRayPoints(e,a,b),s.arcRadii(a,b,c),s.midpoint(mid,a,b),s.symmetricPoints(b,minus,a,c),
   s.planarSymmetricPoints(b,minus,a,c,z),s.lineCircleTangent(c,d,a,b,false),
   s.circleTangent(a,b,e,b,false),s.arcLength(a,b,c,false,quarter),s.arcSweep(a,b,c,false,quarter),
   s.pointOnCurve(a,line,t),s.pointCurveDistance(c,line,t,1),s.curveCoincident(line,t,bez,u),
   s.curveTangent(line,t,bez,u,'same',true),s.curveContinuity(line,t,bez,u,'G2','same'),
   s.equalAnglePoints(Uint32Array.of(b,a,c,c,a,b),'ccw','cw',z),
   s.curveLengthRelation(line,bez,1,0),
   s.curveLength(line,1),s.curveControlPoint(bez,'control',1,mid),
   s.arcSagitta(a,b,c,false,1-Math.SQRT1_2),s.lengthRelation(a,b,c,d,1,0)
  ];
  check(s.curveWeightValue(rat,1)===1 && s.curveNormal(circle)[2]===1,'shape values');
  check(cases.length===57 && cases.every((id,i)=>id===i),'constraint indices');
  check(s.pointIds()[1]===b && s.pointsM()[2]===1 && s.entityState(top)[2]===1,'mixed point order');
  const result=s.solve();
  try{check(result.converged,'family residuals '+Array.from(result.diagnostics()).join(','))}finally{result.free()}
  rejected(()=>s.curveWeightValue(rat,0),'InvalidCurveWeight');
  const driven=new api.ConstraintSketch();
  try{
    const curve=driven.addRationalQuadratic(o,x,xy,1,false), param=driven.addWeightParameter(2,.01,8,true);
    const direction=driven.addLine(o,x,true), ring=driven.addCircle(o,2,z,false);
    driven.curveWeight(curve,1,param); driven.normalAxis(ring,direction);
    const branch=driven.fork();
    try{
      const solution=branch.solve();
      try{
        check(solution.converged && Math.abs(branch.curveWeightValue(curve,1)-2)<1e-4,'driven weight');
        check(Math.abs(branch.curveNormal(ring)[0]-1)<1e-4 && driven.curveNormal(ring)[2]===1,'driven normal');
      }finally{solution.free()}
    }finally{branch.free()}
  }finally{driven.free()}
  rejected(()=>s.addParameter(line,1.1,true),'OutsideCurve');
  rejected(()=>s.curveContinuity(line,t,bez,u,'G3','same'),'InvalidContinuity');
  rejected(()=>s.addCircularArc(o,x,v(0,2,0),z,false,true),'InconsistentRadius');
  rejected(()=>s.addBSpline(2,v(0,0,0,1,1,1),v(),v(),false,true),'InvalidSpline');
  const pair=new api.ConstraintSketch();
  try{
   const ca=pair.addCircularArc(y,v(-1,1,0),o,z,false,true);
   const cb=pair.addBSpline(2,v(0,0,0,1,0,0,1,.5,0),v(2,2,2,5,5,5),v(1,.5,1),false,true);
   const pa=pair.addParameter(ca,1,true),pb=pair.addParameter(cb,2.15,false);
   pair.curveContinuity(ca,pa,cb,pb,'G2','same');
   const r=pair.solve();
   try{
    check(r.converged && Math.abs(pair.parameterValue(pb)-2)<1e-4,'G2 arc/NURBS');
    check(Math.abs(pair.curveFrame(cb,2)[7]-1)<1e-5,'analytic curvature');
   }finally{r.free()}
   for(const id of [pair.addCurveCircle(y,o,z,true),pair.addEllipse(y,x,y,true),
     pair.addEllipticArc(o,x,y,v(0,quarter),false,true),pair.addParabola(o,y,x,v(-1,1),true),
     pair.addHyperbola(o,y,x,false,v(-1,1),true),pair.addRationalQuadratic(o,x,xy,.5,true)]){
      check(pair.curveFrame(id,.25).every(Number.isFinite),'finite frame');
   }
  }finally{pair.free()}
  return cases.length;
 }finally{s.free()}
}
