// 规范材料出站/显示工具；三角化调用原Mesh，不在JS实现材料算法。
export const copyPlanarRegion=r=>({coordinates:[...r.coordinates],ringEnds:[...r.ringEnds],regionEnds:[...r.regionEnds],edgeSourceEnds:[...r.edgeSourceEnds],sourceEdges:[...r.sourceEdges],sourceParameters:[...r.sourceParameters],estimatedAreaM2:r.estimatedAreaM2,workUnits:r.workUnits,outputBytes:r.outputBytes});
export function regionRings(result){
 const rings=[];let start=0;
 for(const end of result.ringEnds){const ring=[];for(let i=start;i<end;i++)ring.push(result.coordinates.slice(2*i,2*i+2));rings.push(ring);start=end;}
 return rings;
}
export function regionTriangles(api,result,tolerance_m,max_work=2000000){
 const triangles=[];let first=0;
 for(const endRing of result.regionEnds){
  const start=first===0?0:result.ringEnds[first-1],end=result.ringEnds[endRing-1];
  const xy=result.coordinates.slice(2*start,2*end),ends=result.ringEnds.slice(first,endRing).map(n=>n-start);
  const indices=api.triangulatePolygon(new Float64Array(xy),new Uint32Array(ends),tolerance_m,max_work);
  for(let i=0;i<indices.length;i+=3)triangles.push([...indices.slice(i,i+3)].map(k=>[xy[2*k],xy[2*k+1],0]));
  first=endRing;
 }
 return triangles;
}
export const contourScene=(rings,color,closed=true,triangles=[])=>({dimension:2,lines:rings.filter(r=>r.length).map(r=>({points:(closed?[...r,r[0]]:r).map(p=>[...p,0]),color,dots:false})),triangles,labels:[]});
