// 三库浏览器验收支持：本地静态服务、实际浏览器GPU观测、截图像素统计。
import { createServer } from 'node:http';
import { readFile, realpath, stat } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';
import { createHash } from 'node:crypto';

export async function serve(rootDirectory, port) {
  const root = await realpath(rootDirectory);
  const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript',
    '.mjs': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json',
    '.png': 'image/png', '.svg': 'image/svg+xml', '.css': 'text/css; charset=utf-8',
    '.ttf': 'font/ttf', '.otf': 'font/otf', '.woff2': 'font/woff2' };
  const server = createServer(async (request, response) => {
    try {
      const pathname = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
      if (pathname === '/favicon.ico') { response.writeHead(204); response.end(); return; }
      const candidate = resolve(root, `.${pathname}`);
      if (candidate !== root && !candidate.startsWith(root + sep)) throw new Error('Path outside root');
      const item = await stat(candidate);
      const file = await realpath(item.isDirectory() ? resolve(candidate, 'index.html') : candidate);
      if (!file.startsWith(root + sep)) throw new Error('Resolved path outside root');
      const bytes = await readFile(file);
      response.writeHead(200, { 'Content-Type': types[extname(file)] ?? 'application/octet-stream',
        'Content-Length': bytes.length, 'Cache-Control': 'no-store' });
      response.end(bytes);
    } catch (error) {
      response.writeHead(error.code === 'ENOENT' ? 404 : 400, { 'Content-Type': 'text/plain' });
      response.end(String(error));
    }
  });
  await new Promise((accept, reject) => {
    server.once('error', reject);
    server.listen(port, '127.0.0.1', accept);
  });
  return server;
}

// 在页面原代码运行前安装，只旁观实际请求，不另建Adapter、不提高Device权限。
export function observeGpu() {
  const evidence = window.__xorBrowserEvidence = { adapters: [], devices: [], gpuErrors: [],
    deviceLoss: [], hookErrors: [], canvasConfigurations: [], queueSubmissions: 0 };
  const limits = object => {
    const values = {};
    for (let prototype = object; prototype; prototype = Object.getPrototypeOf(prototype)) {
      for (const key of Object.getOwnPropertyNames(prototype)) {
        try { if (typeof object[key] === 'number') values[key] = object[key]; } catch {}
      }
    }
    return values;
  };
  try {
    if (!navigator.gpu) return;
    const originalContext = HTMLCanvasElement.prototype.getContext, observed = new WeakSet();
    HTMLCanvasElement.prototype.getContext = function(kind, ...args) {
      const context = originalContext.call(this, kind, ...args);
      if (kind === 'webgpu' && context && !observed.has(context)) {
        observed.add(context); const configure = context.configure;
        context.configure = function(descriptor) {
          const result = configure.call(this, descriptor);
          evidence.canvasConfigurations.push({format:descriptor.format, width:this.canvas.width,height:this.canvas.height});
          return result;
        };
      }
      return context;
    };
    const gpu = navigator.gpu;
    const requestAdapter = gpu.requestAdapter;
    gpu.requestAdapter = async function(options) {
      const adapter = await requestAdapter.call(this, options);
      if (!adapter) { evidence.adapters.push({ unavailable: true }); return adapter; }
      const info = adapter.info;
      const record = { options, features: Array.from(adapter.features), limits: limits(adapter.limits),
        info: info ? { vendor: info.vendor, architecture: info.architecture,
          device: info.device, description: info.description, subgroupMinSize: info.subgroupMinSize,
          subgroupMaxSize: info.subgroupMaxSize, isFallbackAdapter: info.isFallbackAdapter } : null };
      evidence.adapters.push(record);
      const requestDevice = adapter.requestDevice;
      adapter.requestDevice = async function(descriptor) {
        const device = await requestDevice.call(this, descriptor);
        evidence.devices.push({ label: device.label, features: Array.from(device.features),
          limits: limits(device.limits) });
        device.addEventListener('uncapturederror', event => evidence.gpuErrors.push(event.error.message ?? String(event.error)));
        device.lost.then(info => evidence.deviceLoss.push({ reason: info.reason, message: info.message }));
        const submit=device.queue.submit;
        device.queue.submit=function(commands){
          const result=submit.call(this,commands);evidence.queueSubmissions++;return result;
        };
        return device;
      };
      return adapter;
    };
  } catch (error) { evidence.hookErrors.push(String(error)); }
}

export function collectPage(page) {
  const logs = { console: [], pageErrors: [], requestFailures: [], httpFailures: [], fontLoads: [] };
  page.on('console', message => logs.console.push({ type: message.type(), text: message.text(),
    location: message.location() }));
  page.on('pageerror', error => logs.pageErrors.push(String(error.stack ?? error)));
  page.on('requestfailed', request => logs.requestFailures.push({ url: request.url(),
    method: request.method(), failure: request.failure() }));
  page.on('response', response => {
    if (response.status() >= 400) logs.httpFailures.push({ url: response.url(), status: response.status() });
    if (new URL(response.url()).pathname.endsWith('/xor-ui-demo-sans.otf')) {
      void response.body().then(bytes => logs.fontLoads.push({url:response.url(), status:response.status(),
        bytes:bytes.length, sha256:createHash('sha256').update(bytes).digest('hex')}))
        .catch(error => logs.pageErrors.push(`Font response could not be inspected: ${error}`));
    }
  });
  return logs;
}

export function failureMessages(logs, gpu) {
  const errors = logs.console.filter(entry => entry.type === 'error'
    || /(?:初始化失败|绘制失败|窗口创建失败|panicked at|validation error|out of memory|uncaught)/i.test(entry.text));
  return [
    ...errors.map(entry => entry.text), ...logs.pageErrors,
    ...logs.requestFailures.map(entry => `request failed: ${entry.url} ${JSON.stringify(entry.failure)}`),
    ...logs.httpFailures.map(entry => `HTTP ${entry.status}: ${entry.url}`),
    ...(gpu?.hookErrors ?? []), ...(gpu?.gpuErrors ?? []),
    ...(gpu?.deviceLoss ?? []).map(info => `device lost: ${JSON.stringify(info)}`),
  ];
}

export function pixelEvidence(buffer, PNG) {
  const png = PNG.sync.read(buffer);
  const histogram = new Map();
  let counted = 0, opaque = 0, darkest = 255, lightest = 0, blue = 0, warm = 0;
  // 排除HTML canvas的边框，不能把一像素边框当作渲染器成功。
  for (let y = 4; y < png.height - 4; y++) {
    for (let x = 4; x < png.width - 4; x++) {
      const at = (y * png.width + x) * 4;
      const [r, g, b, a] = png.data.subarray(at, at + 4);
      const key = ((r >> 3) << 10) | ((g >> 3) << 5) | (b >> 3);
      histogram.set(key, (histogram.get(key) ?? 0) + 1);
      counted++;
      if (a > 240) opaque++;
      const luminance = (r + g + b) / 3;
      darkest = Math.min(darkest, luminance); lightest = Math.max(lightest, luminance);
      if (b > r + 12 && b > g + 6) blue++;
      if (r > b + 12 && r > g + 6) warm++;
    }
  }
  const dominant = Math.max(0, ...histogram.values());
  return { width: png.width, height: png.height, pixels: counted,
    quantizedColors: histogram.size, dominantFraction: counted ? dominant / counted : 1,
    differingPixels: counted - dominant, opaqueFraction: counted ? opaque / counted : 0,
    luminanceRange: lightest - darkest, bluePixels: blue, warmPixels: warm,
    sha256: createHash('sha256').update(buffer).digest('hex') };
}

export async function inputArtifacts(root, pagePath, packageName) {
  pagePath = new URL(pagePath, 'http://localhost').pathname;
  const directory = resolve(root, pagePath.replace(/^[\/]+/, ''), '..');
  const candidates = [resolve(root, pagePath.replace(/^[\/]+/, '')),
    resolve(directory, 'pkg', `${packageName}.js`), resolve(directory, 'pkg', `${packageName}_bg.wasm`)];
  const dependencies = packageName === 'web_scene'
    ? ['main.mjs','controls.mjs','viewport.mjs','studio.mjs','studio.css','showcase.mjs','catalog.json',
      'render_ready.mjs','pso_experiment.mjs','material_panel.mjs','navigation.mjs','assets/checker.xsl','assets/normals.xsl','model_asset.mjs','assets/model/manifest.json',
      'assets/model/ToyCar.payload.gz','assets/studio.xsl','assets/studio_small_09_1k.hdr']
    : packageName === 'minimal'
    ? ['gallery.js','font_start.js','capability_nav.js','gallery.css','assets/xor-ui-demo-sans.otf','assets/font-provenance.json'] : [];
  if (dependencies.length) dependencies.push(`pkg/${packageName}.d.ts`, `pkg/${packageName}_bg.wasm.d.ts`);
  for (const file of dependencies) candidates.push(resolve(directory,file));
  const artifacts = [];
  for (const path of candidates) {
    try {
      const bytes = await readFile(path);
      artifacts.push({ path, bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') });
    } catch (error) { artifacts.push({ path, unavailable: String(error) }); }
  }
  return artifacts;
}
