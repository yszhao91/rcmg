// 有限规模真实WASM消费者；数据生成/独立守恒检查不计入构建耗时，不声称P99。
import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
const api=createRequire(import.meta.url)(process.env.RCMG_NODE_PACKAGE?resolve(process.env.RCMG_NODE_PACKAGE,'rcmg_ffi.js'):'./pkg-node/rcmg_ffi.js');
const n=Number(process.argv[2]||100000);assert.ok([1000,10000,100000].includes(n));
const side=Math.ceil(Math.sqrt(n)),xy=new Float64Array(2*n),ids=new BigUint64Array(n);
for(let i=0;i<n;i++){xy[2*i]=i%side;xy[2*i+1]=Math.floor(i/side);ids[i]=BigInt(i);}
const options=new api.DelaunayOptions();let graph,result;
try{
 const start=performance.now();graph=new api.DelaunayGraph(xy,ids,options);const build_ms=performance.now()-start;
 const exportStart=performance.now();result=graph.snapshot(16*1024*1024);const coordinates=result.coordinates,triangles=result.triangles,hull=result.hull,opposite=result.oppositeHalfedges;
 const snapshot_and_selected_getters_ms=performance.now()-exportStart;
 assert.equal(graph.siteCount,n);assert.equal(graph.sourceCount,n);assert.equal(triangles.length/3,2*n-2-hull.length);
 let triangleArea=0,hullArea=0;
 const cross=(a,b)=>coordinates[2*a]*coordinates[2*b+1]-coordinates[2*a+1]*coordinates[2*b];
 for(let i=0;i<triangles.length;i+=3){const [a,b,c]=triangles.subarray(i,i+3);const area=cross(a,b)+cross(b,c)+cross(c,a);assert.ok(area>0);triangleArea+=area;}
 for(let i=0;i<hull.length;i++)hullArea+=cross(hull[i],hull[(i+1)%hull.length]);assert.equal(triangleArea,hullArea);
 for(let i=0;i<opposite.length;i++)if(opposite[i]!==4294967295)assert.equal(opposite[opposite[i]],i);
 const queryStart=performance.now();for(let i=0;i<128;i++){const id=(i*7919)%n;assert.deepEqual([...graph.nearestSources(xy[2*id],xy[2*id+1],1)],[BigInt(id)]);}const query128_ms=performance.now()-queryStart;
 console.log(JSON.stringify({status:'passed',runtime:'actual Node WASM',points:n,build_ms,snapshot_and_selected_getters_ms,query128_ms,output_bytes:result.outputBytes,process_peak_rss_bytes:process.resourceUsage().maxRSS*1024,scope:'One grid input and one sample; includes JS/WASM boundary and selected getter copies. Independent CCW/area/Euler/twin and source nearest checks; no P95/P99/universal frame-rate claim.'}));
}finally{result?.free();graph?.free();options.free();}
