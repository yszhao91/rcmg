// 默认根导入必须由Vite选择Web条件；没有手动加载器或另一份算法实现。
import init, * as api from '@PACKAGE@';
import { verifyRelease2 } from './release2_checks.mjs';
const f = values => new Float64Array(values);
const equal = (actual, expected, name) => {
  if (JSON.stringify([...actual]) !== JSON.stringify(expected)) throw new Error(name + '输出不符');
};
const require_ = (condition, message) => { if (!condition) throw new Error(message); };
let workerProof;
const canvas = document.querySelector('canvas'), context = canvas.getContext('2d');
function clear() { context.fillStyle = '#fff'; context.fillRect(0, 0, canvas.width, canvas.height); }
function draw(curve, parameter, value) {
  clear(); context.strokeStyle = '#2472bf'; context.lineWidth = 3; context.beginPath();
  for (let i = 0; i < curve.length; i += 3) {
    const x = 50 + curve[i] * 70, y = 220 - curve[i + 1] * 50;
    if (i) context.lineTo(x, y); else context.moveTo(x, y);
  }
  context.stroke(); context.fillStyle = '#148563'; context.beginPath();
  context.arc(520 + parameter * 40, 150 - value * 12, 9, 0, 2 * Math.PI); context.fill();
  context.fillStyle = '#203048'; context.font = '18px system-ui';
  context.fillText(`x=${parameter}, p(x)=${value}`, 410, 275);
}
function run() {
  try {
    const parameter = Number(document.querySelector('#parameter').value), budget = Number(document.querySelector('#budget').value);
    require_(Number.isFinite(parameter) && Number.isInteger(budget) && budget >= 0 && budget <= 100000, '输入必须有限且预算为有界整数');
    const polynomial = api.samplePolynomial(f([1, 2]), f([parameter]), budget);
    equal(polynomial, [1 + 2 * parameter], '多项式');
    const pair = api.segmentClosestPair(f([0,0,0,1,0,0,0,2,0,1,2,0]), f([1e-6,1e-12,1e-8,1e-10]));
    require_(pair[8] <= 4 && pair[9] >= 4, '线段距离证书');
    const triangles = api.triangulatePolygon(f([0,0,2,0,2,2,0,2]), new Uint32Array([4]), 1e-9, 10000);
    require_(triangles.length === 6, '三角索引长度');
    equal([...new Set(triangles)].sort(), [0,1,2,3], '三角原点来源');
    const transform = api.transformPoints4(f([1,0,0,0,0,1,0,0,0,0,1,0,2,3,4,1]), f([1,2,3,1]), 100);
    equal(transform, [3,5,7,1], '矩阵');
    const curve = api.sampleBezier3(f([0,0,0,0,4,2,4,4,2,4,0,0]), Float64Array.from({length:33}, (_, i) => i / 32), 1000);
    equal(curve.slice(48, 51), [2,3,1.5], '曲线中点');
    const bvh = api.queryBvh(f([0,0,0,1,1,1,4,0,0,5,1,1]), f([1,0,0,2,1,1]), 100, 100);
    equal(bvh.slice(4 + bvh[0] * 9), [0], 'BVH原ID');
    const roots = api.isolatePolynomialRoots(f([-2,0,1]), f([0,2]), f([1e-10,1e-12,0]), 128);
    require_(roots[0] === 0 && Math.abs(roots[6] - Math.SQRT2) < 1e-9, '根区间');
    const limited = api.isolatePolynomialRoots(f([-2,0,1]), f([0,2]), f([1e-10,1e-12,0]), 1);
    require_(limited[0] === 1, '根深度限制不能伪装收敛');
    draw(curve, parameter, polynomial[0]);
    const release2 = typeof api.DelaunayGraph === 'function' ? verifyRelease2(api) : null;
    const result = { status:'passed', api_count:7, release2, worker:workerProof, parameter, value:polynomial[0], pair:[...pair], triangles:[...triangles],
      transform:[...transform], curve:[...curve], bvh:[...bvh], roots:[...roots], limited:[...limited] };
    document.querySelector('#result').textContent = JSON.stringify(result, null, 2);
    document.querySelector('#status').textContent = release2 ? '真实 WASM：基础接口与布尔、偏移、对偶图验证通过' : '真实 WASM：7 项基础 API 验证通过';
    document.documentElement.dataset.state = 'passed';
  } catch (error) {
    clear(); document.documentElement.dataset.state = 'error';
    document.querySelector('#result').textContent = JSON.stringify({status:'error', error:String(error)});
    document.querySelector('#status').textContent = '本次未完成：' + error;
  }
}
document.querySelector('form').addEventListener('submit', event => { event.preventDefault(); run(); });
try {
  await init(); // 默认URL必须由Vite产物正确解析到真正HTTP .wasm，不传伪造bytes。
  workerProof=await new Promise((resolve,reject)=>{
    const worker=new Worker(new URL('./browser_worker.mjs',import.meta.url),{type:'module'});
    const timer=setTimeout(()=>{worker.terminate();reject(new Error('npm Worker timeout'));},30000);
    const finish=()=>{clearTimeout(timer);worker.terminate();};
    worker.onerror=event=>{finish();reject(new Error(event.message));};
    worker.onmessage=event=>{finish();event.data.status==='passed'?resolve(event.data):reject(new Error(event.data.error));};
    worker.postMessage({run:true});
  });
  document.querySelector('#run').disabled = false; run();
} catch (error) {
  document.documentElement.dataset.state = 'failed';
  document.querySelector('#status').textContent = '初始化失败：' + error;
}
