// 仅画原输入和 WASM 返回索引/点；不在 JS 求交、三角化或修补几何。
function drawing(canvas, points) {
  const context = canvas.getContext("2d");
  if (!context) throw new Error("浏览器未提供 Canvas 2D。");
  const width = canvas.width, height = canvas.height, pad = 48;
  context.clearRect(0, 0, width, height);
  context.fillStyle = "#f7f9fc";
  context.fillRect(0, 0, width, height);
  // 先缩放到有限范围，避免仅用于显示的跨度计算溢出。
  const magnitude = Math.max(...points.flat().map(Math.abs), Number.MIN_VALUE);
  const normalized = points.map(point => point.map(value => value / magnitude));
  const xs = normalized.map(point => point[0]), ys = normalized.map(point => point[1]);
  const minX = Math.min(...xs), maxX = Math.max(...xs), minY = Math.min(...ys), maxY = Math.max(...ys);
  const scale = Math.min((width - 2 * pad) / (maxX - minX || 1), (height - 2 * pad) / (maxY - minY || 1));
  const project = point => [width / 2 + (point[0] / magnitude - (minX + maxX) / 2) * scale,
    height / 2 - (point[1] / magnitude - (minY + maxY) / 2) * scale];
  context.font = "13px system-ui";
  context.lineJoin = "round";
  return { context, project };
}

function path(context, points, close = false) {
  context.beginPath();
  points.forEach(([x, y], index) => index ? context.lineTo(x, y) : context.moveTo(x, y));
  if (close) context.closePath();
}

function dot(context, point, label, color, offset = -10) {
  context.fillStyle = color;
  context.beginPath();
  context.arc(...point, 4, 0, 2 * Math.PI);
  context.fill();
  context.fillText(label, point[0] + 7, point[1] + offset);
}

export function drawSegments(canvas, endpoints, pair) {
  const points = Array.from({ length: 4 }, (_, i) => [...endpoints.slice(3 * i, 3 * i + 3)]);
  const closest = [[...pair.slice(2, 5)], [...pair.slice(5, 8)]];
  const magnitude = Math.max(...points.flat().map(Math.abs), ...closest.flat().map(Math.abs), Number.MIN_VALUE);
  // 固定斜投影仅用于观察XYZ；重叠屏幕点不表示三维相交。
  const flatten = ([x, y, z]) => [x / magnitude - 0.45 * (z / magnitude), y / magnitude + 0.32 * (z / magnitude)];
  const display = [...points, ...closest].map(flatten);
  const { context, project } = drawing(canvas, display);
  const screen = display.map(project);
  for (let i = 0; i < 2; i++) {
    const color = ["#275dd6", "#ac3c80"][i];
    context.lineWidth = 3;
    context.strokeStyle = color;
    path(context, screen.slice(i * 2, i * 2 + 2));
    context.stroke();
    dot(context, screen[i * 2], `${"AB"[i]}₀`, color);
    dot(context, screen[i * 2 + 1], `${"AB"[i]}₁`, color, 20);
  }
  context.strokeStyle = "#10785c";
  context.lineWidth = 2;
  context.setLineDash([6, 4]);
  path(context, screen.slice(4));
  context.stroke();
  context.setLineDash([]);
  dot(context, screen[4], "P", "#10785c", -22);
  dot(context, screen[5], "Q", "#10785c", 30);
}

export function drawPolygon(canvas, coordinates, ringEnds, indices) {
  const points = Array.from({ length: coordinates.length / 2 }, (_, i) => [...coordinates.slice(2 * i, 2 * i + 2)]);
  const { context, project } = drawing(canvas, points);
  const screen = points.map(project);
  for (let i = 0; i < indices.length; i += 3) {
    path(context, [...indices.slice(i, i + 3)].map(index => screen[index]), true);
    context.fillStyle = i % 6 ? "#d9e5fc" : "#e5edfc";
    context.fill();
    context.lineWidth = 1;
    context.strokeStyle = "#8aa9d9";
    context.stroke();
  }
  let start = 0;
  for (const [i, end] of [...ringEnds].entries()) {
    context.lineWidth = 2;
    context.strokeStyle = i ? "#ac3c80" : "#275dd6";
    path(context, screen.slice(start, end), true);
    context.stroke();
    start = end;
  }
  screen.forEach((point, i) => dot(context, point, String(i), "#23314d"));
}

export function clearDrawing(canvas, message) {
  const context = canvas.getContext("2d");
  if (!context) return;
  context.clearRect(0, 0, canvas.width, canvas.height);
  context.fillStyle = "#687388";
  context.font = "16px system-ui";
  context.fillText(message, 24, 44);
}
