// Vue 只适配输入和呈现；预设、绘图及全部计算复用原实验/绑定 Owner。
import { experiments as original } from '@rcmg-demo/labs_cases.mjs';
import { drawExperiment, resetCanvas } from '@rcmg-demo/labs_draw.mjs';
import { segmentPresets, polygonPresets, defaultTolerance, segmentInput, polygonInput } from '@rcmg-demo/demo_inputs.mjs';
import { drawSegments, drawPolygon } from '@rcmg-demo/demo_draw.mjs';

const geometry = [
  {
    id: 'segments', title: '线段最近点与距离证书',
    description: '四个 XYZ 端点；计算原空间最近点。固定斜投影中的重叠不代表三维相交。',
    presets: Object.fromEntries(Object.values(segmentPresets).map(p => [p.label, { points: p.points, tolerances: defaultTolerance }])),
    run(api, input) {
      const prepared = segmentInput(input.points, input.tolerances);
      return [...api.segmentClosestPair(prepared.endpoints, prepared.tolerance)];
    },
    draw(canvas, input, output) { drawSegments(canvas, input.points.flat(), output); },
    call: input => `rcmg.segmentClosestPair(new Float64Array(${JSON.stringify(input.points.flat())}), new Float64Array(${JSON.stringify(input.tolerances)}))`,
  },
  {
    id: 'polygons', title: '带孔多边形三角化',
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
export const experiments = [...geometry, ...original.map(experiment => ({ ...experiment,
  draw: (canvas, input, output) => drawExperiment(canvas, experiment.id, input, output),
}))];
export { resetCanvas };
