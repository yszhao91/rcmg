// Vue 只适配输入和呈现；预设、绘图及全部计算复用原实验/绑定 Owner。
import { experiments as original } from '@rcmg-demo/labs_cases.mjs';
import { drawExperiment, resetCanvas } from '@rcmg-demo/labs_draw.mjs';
import { segmentPresets, polygonPresets, defaultTolerance, segmentInput, polygonInput } from '@rcmg-demo/demo_inputs.mjs';
import { drawSegments, drawPolygon } from '@rcmg-demo/demo_draw.mjs';
import catalog from '../../examples/catalog.json';
import { showcaseExperiments } from './showcase.mjs';
import {planarBooleanExperiment} from './planar_boolean.mjs';
import {delaunayExperiment} from './delaunay_demo.mjs';
import {voronoiExperiment} from './voronoi_demo.mjs';
import {planarOffsetExperiments} from './planar_offset_demo.mjs';

const geometry = [
  {
    id: 'segments', api: 'segmentClosestPair', title: '线段最近点与距离证书',
    description: '四个 XYZ 端点；原核计算三维最近点及距离证书。旋转视角可区分投影重叠与真实相交。',
    presets: Object.fromEntries(Object.values(segmentPresets).map(p => [p.label, { points: p.points, tolerances: defaultTolerance }])),
    run(api, input) {
      const prepared = segmentInput(input.points, input.tolerances);
      return [...api.segmentClosestPair(prepared.endpoints, prepared.tolerance)];
    },
    draw(canvas, input, output) { drawSegments(canvas, input.points.flat(), output); },
    call: input => `rcmg.segmentClosestPair(new Float64Array(${JSON.stringify(input.points.flat())}), new Float64Array(${JSON.stringify(input.tolerances)}))`,
  },
  {
    id: 'polygons', api: 'triangulatePolygon', title: '带孔多边形三角化',
    description: '原顶点索引与实际网格；孔不会因图示被填补。可编辑环、容差与工作预算。',
    presets: Object.fromEntries(Object.values(polygonPresets).map(p => [p.label, { rings: p.rings, epsilon: 1e-9, budget: 100000 }])),
    run(api, input) {
      const p = polygonInput(JSON.stringify(input.rings), input.epsilon, input.budget);
      return [...api.triangulatePolygon(p.coordinates, p.ringEnds, p.tolerance, p.maxWork)];
    },
    draw(canvas, input, output) {
      const p = polygonInput(JSON.stringify(input.rings), input.epsilon, input.budget);
      drawPolygon(canvas, p.coordinates, p.ringEnds, output);
    },
    call: input => {
      const p = polygonInput(JSON.stringify(input.rings), input.epsilon, input.budget);
      return `rcmg.triangulatePolygon(new Float64Array(${JSON.stringify([...p.coordinates])}), new Uint32Array(${JSON.stringify([...p.ringEnds])}), ${p.tolerance}, ${p.maxWork})`;
    },
  },
];
const definitions = [...geometry, planarBooleanExperiment, delaunayExperiment, voronoiExperiment, ...planarOffsetExperiments, ...showcaseExperiments, ...original.map(experiment => ({ ...experiment,
  description: experiment.id === 'bvh' ? '原 Bounds3 / BVH 的三维查询与层次回执。蓝框=输入，红框=命中，绿框=查询，灰框=内部节点；坐标须精确往返 f32。' : experiment.description,
  draw: (canvas, input, output) => drawExperiment(canvas, experiment.id, input, output),
}))];
export const experiments = definitions.map(experiment => ({ ...experiment,
  entry: catalog.examples.find(entry => entry.visual_url?.endsWith(`#${experiment.id}`)),
}));
export const categories = { foundation: '基础数值 / Foundation', numerics: '数值计算 / Numerics',
  geometry: '几何与网格 / Geometry', algorithms: '空间与求解 / Algorithms', domains: '领域应用 / Domains',
  platform: '平台接口 / Platform' };
export function sourceUrl(source) {
  return 'https://github.com/yszhao91/rcmg/blob/HEAD/' + source.path;
}
export { resetCanvas };
