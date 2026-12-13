// 正式偏移演示适配；参数/材料/生成片均出自同一Owner，Three.js仅显示。
import {withBase} from 'vitepress';
import catalog from '../../examples/catalog.json' with {type:'json'};
import {createShowcaseWorkerClient} from './showcase_worker_client.mjs';
import {offsetInput} from './planar_offset_input.mjs';
let client;
function load(){client??=createShowcaseWorkerClient(()=>new Worker(new URL('./formal_planar_worker.mjs',import.meta.url),{type:'module'}),new URL(withBase('/demos/pkg/rcmg_ffi.js'),location.href).href);return Promise.resolve(client);}
export function offsetCode(input,stroke){
 const author=offsetInput(input,stroke);
 return ['// 0.2 development: use the matching generated pkg, not published npm0.1.0.',
 'import init, * as rcmg from "./pkg/rcmg_ffi.js";','await init();',
 `const options=new rcmg.PlanarOffsetOptions(${input.tolerance_m});`,
 ...['join','miter_limit','cap','arc_tolerance_m','max_work','max_output_bytes'].filter(k=>k in input).map(k=>`options.${k}=${JSON.stringify(input[k])};`),
 `const packed=rcmg.${stroke?'polylineStroke':'polygonOffset'}(new Float64Array(${JSON.stringify(author.coordinates)}),new Uint32Array(${JSON.stringify(author.ends)}),${stroke?`${input.closed}, ${input.half_width_m}`:input.distance_m},options);`,
 'options.free();','const material=packed.takeMaterial(),normalized=packed.takeNormalizedInput();',
 'const regions=[material,normalized].map(r=>({coordinates:[...r.coordinates],ringEnds:[...r.ringEnds],regionEnds:[...r.regionEnds],edgeSourceEnds:[...r.edgeSourceEnds],sourceEdges:[...r.sourceEdges],sourceParameters:[...r.sourceParameters],estimatedAreaM2:r.estimatedAreaM2,workUnits:r.workUnits,outputBytes:r.outputBytes}));',
 'const result={material:regions[0],normalized:regions[1],generatedCoordinates:[...packed.generatedCoordinates],generatedEnds:[...packed.generatedEnds],generatedPaths:[...packed.generatedPaths],generatedSourceKinds:[...packed.generatedSourceKinds],generatedSourceIndices:[...packed.generatedSourceIndices],outputBytes:packed.outputBytes};',
 'material.free();normalized.free();packed.free();','console.log(result);',''].join('\n');
}
function experiment(stroke){
 const entry=catalog.examples.find(e=>e.id===(stroke?'web_planar_stroke':'web_planar_offset')),id=entry.runtime.case_id;
 return {id,api:stroke?'polylineStroke':'polygonOffset',title:entry.title,description:entry.description,renderer:'three',upAxis:'z',presets:entry.runtime.presets,load,cancel:()=>client?.cancel(id),run:(api,input)=>api.runExample(id,JSON.stringify(input)).then(JSON.parse),code:input=>offsetCode(input,stroke)};
}
export const planarOffsetExperiments=[experiment(false),experiment(true)];
