import { verify } from "./contract.mjs";
import { segmentPresets, polygonPresets, defaultTolerance, segmentInput, polygonInput } from "./demo_inputs.mjs";
import { drawSegments, drawPolygon, clearDrawing } from "./demo_draw.mjs";

const $ = selector => document.querySelector(selector);
let binding;
let attempt = 0;
const json = value => JSON.stringify(value, null, 2);
const apiImport = 'import init, * as rcmg from "./pkg/rcmg_ffi.js";\nawait init();\n';

function status(kind, state, message) {
  const output = $(`#${kind}-status`);
  output.dataset.state = state;
  output.textContent = message;
  $(`#${kind}-result`).dataset.state = state;
}

function failure(kind, error) {
  status(kind, "error", `未产生结果：${String(error)}。修改输入后可重试。`);
  $(`#${kind}-result`).textContent = json({ status: "error", error: String(error) });
  clearDrawing($(`#${kind}-canvas`), "本次计算失败，已清除上一次图像。");
}

function runSegments() {
  if (!binding) return;
  $("#segment-code").textContent = "输入检查中…";
  try {
    const points = Array.from({ length: 4 }, (_, i) =>
      Array.from({ length: 3 }, (_, j) => $(`#point-${i}-${j}`).value));
    const input = segmentInput(points, Array.from({ length: 4 }, (_, i) => $(`#tol-${i}`).value));
    $("#segment-code").textContent = `${apiImport}\nconst pair = rcmg.segmentClosestPair(\n  new Float64Array(${JSON.stringify([...input.endpoints])}),\n  new Float64Array(${JSON.stringify([...input.tolerance])})\n);`;
    const started = performance.now();
    const pair = binding.segmentClosestPair(input.endpoints, input.tolerance);
    const elapsed = performance.now() - started;
    if (pair.length !== 11 || [...pair].some(value => !Number.isFinite(value))) throw new Error("WASM 返回值不满足已公开的 11 项有限数值合同。");
    $("#segment-result").textContent = json({
      status: "passed", elapsedMs: elapsed,
      parameters: { tA: pair[0], tB: pair[1] },
      closestPoints: { P: [...pair.slice(2, 5)], Q: [...pair.slice(5, 8)] },
      certificate: { squaredDistance: { lower: pair[8], upper: pair[9] }, pointCoordinateError: pair[10] },
      rawCertificate: [...pair], input: { endpoints: [...input.endpoints], tolerance: [...input.tolerance] },
    });
    drawSegments($("#segment-canvas"), input.endpoints, pair);
    status("segment", "passed", `已计算 · ${elapsed.toFixed(3)} ms · 平方距离区间 [${pair[8]}, ${pair[9]}]`);
  } catch (error) {
    if ($("#segment-code").textContent === "输入检查中…") $("#segment-code").textContent = "输入未通过检查，尚未调用 WASM。";
    failure("segment", error);
  }
}

function runPolygon() {
  if (!binding) return;
  $("#polygon-code").textContent = "输入检查中…";
  try {
    const input = polygonInput($("#polygon-rings").value, $("#polygon-epsilon").value, $("#polygon-budget").value);
    $("#polygon-code").textContent = `${apiImport}\nconst indices = rcmg.triangulatePolygon(\n  new Float64Array(${JSON.stringify([...input.coordinates])}),\n  new Uint32Array(${JSON.stringify([...input.ringEnds])}),\n  ${input.tolerance}, ${input.maxWork}\n);`;
    const started = performance.now();
    const indices = binding.triangulatePolygon(input.coordinates, input.ringEnds, input.tolerance, input.maxWork);
    const elapsed = performance.now() - started;
    if (indices.length % 3 || [...indices].some(index => index >= input.coordinates.length / 2)) throw new Error("WASM 返回了无效的原顶点索引合同。");
    const triangles = Array.from({ length: indices.length / 3 }, (_, i) => [...indices.slice(i * 3, i * 3 + 3)]);
    $("#polygon-result").textContent = json({ status: "passed", elapsedMs: elapsed,
      triangleCount: triangles.length, vertexCount: input.coordinates.length / 2, triangles,
      input: { rings: input.rings, ringEnds: [...input.ringEnds], distanceTolerance: input.tolerance, maxWork: input.maxWork },
    });
    drawPolygon($("#polygon-canvas"), input.coordinates, input.ringEnds, indices);
    status("polygon", "passed", `已计算 · ${elapsed.toFixed(3)} ms · ${triangles.length} 个三角形 · ${input.rings.length - 1} 个输入孔环`);
  } catch (error) {
    if ($("#polygon-code").textContent === "输入检查中…") $("#polygon-code").textContent = "输入未通过检查，尚未调用 WASM。";
    failure("polygon", error);
  }
}

function presetButtons(kind, presets, apply) {
  const container = $(`#${kind}-presets`);
  for (const [id, preset] of Object.entries(presets)) {
    const button = document.createElement("button");
    button.type = "button";
    button.dataset.preset = id;
    button.textContent = preset.label;
    button.setAttribute("aria-pressed", "false");
    button.addEventListener("click", () => {
      container.querySelectorAll("button").forEach(item => item.setAttribute("aria-pressed", String(item === button)));
      apply(preset);
    });
    container.append(button);
  }
  $(`#${kind}-form`).addEventListener("input", () => {
    container.querySelectorAll("button").forEach(item => item.setAttribute("aria-pressed", "false"));
    status(kind, "edited", "输入已修改，请运行计算。当前图像与数值仍对应上一次执行。");
  });
}

const coordinates = $("#segment-points");
for (const title of ["", "X", "Y", "Z"]) {
  const cell = document.createElement("span");
  cell.className = "axis";
  cell.textContent = title;
  coordinates.append(cell);
}
for (const [i, name] of ["A₀", "A₁", "B₀", "B₁"].entries()) {
  const label = document.createElement("span");
  label.className = "point-name";
  label.textContent = name;
  coordinates.append(label);
  for (let j = 0; j < 3; j++) {
    const input = document.createElement("input");
    input.id = `point-${i}-${j}`;
    input.type = "number";
    input.step = "any";
    input.setAttribute("aria-label", `${name} ${"XYZ"[j]}`);
    coordinates.append(input);
  }
}
presetButtons("segment", segmentPresets, preset => {
  preset.points.forEach((point, i) => point.forEach((value, j) => { $(`#point-${i}-${j}`).value = value; }));
  defaultTolerance.forEach((value, i) => { $(`#tol-${i}`).value = value; });
  runSegments();
});
presetButtons("polygon", polygonPresets, preset => {
  $("#polygon-rings").value = json(preset.rings);
  $("#polygon-epsilon").value = "1e-9";
  $("#polygon-budget").value = "100000";
  runPolygon();
});
$("#segment-form").addEventListener("submit", event => { event.preventDefault(); runSegments(); });
$("#polygon-form").addEventListener("submit", event => { event.preventDefault(); runPolygon(); });

async function initialize() {
  $("#retry-init").hidden = true;
  $("#result").textContent = "正在初始化 WASM…";
  try {
    const module = await import(`./pkg/rcmg_ffi.js?attempt=${attempt++}`);
    await module.default();
    const result = verify(module);
    $("#result").textContent = json({ status: result.status, distanceSquared: result.distanceSquared, triangles: result.triangles, area: result.area });
    document.documentElement.dataset.result = "passed";
    binding = module;
    $("#segment-controls").disabled = false;
    $("#polygon-controls").disabled = false;
    $("#segment-presets [data-preset=parallel]").click();
    $("#polygon-presets [data-preset=hole]").click();
  } catch (error) {
    document.documentElement.dataset.result = "failed";
    $("#result").textContent = `验收失败：${String(error)}`;
    $("#retry-init").hidden = false;
    console.error("RCMG 初始化或独立验收失败", error);
  }
}
$("#retry-init").addEventListener("click", initialize);
await initialize();
