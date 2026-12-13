// 纯Worker适配，只消费正式WASM/原Mesh；不导入文档路由或DOM。
import {offsetInput,offsetOptions} from "./planar_offset_input.mjs";
import {copyPlanarRegion,regionRings,regionTriangles,contourScene} from "./planar_presentation.mjs";
export function runPlanarOffset(api,input,stroke){
 const author=offsetInput(input,stroke),options=offsetOptions(api,input);
 let packed;
 try{packed=stroke?api.polylineStroke(new Float64Array(author.coordinates),new Uint32Array(author.ends),input.closed,input.half_width_m,options):api.polygonOffset(new Float64Array(author.coordinates),new Uint32Array(author.ends),input.distance_m,options);}
 finally{options.free();}
 const material=packed.takeMaterial(),normalized=packed.takeNormalizedInput();let result;
 try{result={material:copyPlanarRegion(material),normalized:copyPlanarRegion(normalized),generatedCoordinates:[...packed.generatedCoordinates],generatedEnds:[...packed.generatedEnds],generatedPaths:[...packed.generatedPaths],generatedSourceKinds:[...packed.generatedSourceKinds],generatedSourceIndices:[...packed.generatedSourceIndices],outputBytes:packed.outputBytes};}
 finally{material.free();normalized.free();packed.free();}
 const before=contourScene(author.paths,'#3973a8',!stroke||input.closed);
 const triangles=regionTriangles(api,result.material,input.tolerance_m);
 const after=contourScene(regionRings(result.material),'#148563',true,triangles);
 // 空材料仍以输入作为显示参考，不伪造输出边界或面积。
 return {...result,scene:after,frames:[{title:'原作者：蓝色',scene:before},{title:'原核实际材料：绿色',scene:after}],summary:{demo:stroke?'planar-stroke-api':'planar-offset-api',area_m2:result.material.estimatedAreaM2,regions:result.material.regionEnds.length,holes:result.material.ringEnds.length-result.material.regionEnds.length,generated_pieces:result.generatedEnds.length,work_units:result.material.workUnits,output_bytes:result.outputBytes,precision:'f64 m；材料容差与圆连接弦高分别控制。生成片不是净边界；显示三角化另走原Mesh且另计预算。'}};
}
