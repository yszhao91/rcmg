// 只生成原 WASM 接口的调用代码，不在示例中实现第二份算法。
export function exampleCode(experiment, input, language = 'ts') {
  if (experiment.kind === 'showcase') return [
    '// Browser ES module: use the matching examples/showcase WASM package.',
    'import init, { runExample } from "./showcase/rcmg_showcase.js";',
    'await init();',
    `const input = ${JSON.stringify(input, null, 2)};`,
    `const result = JSON.parse(runExample(${JSON.stringify(experiment.entry.runtime.case_id)}, JSON.stringify(input)));`,
    'console.log(result);', '',
  ].join('\n');
  // JSON.stringify 会把 Infinity 改写为 null；拒绝这类输入，不展示与原输入不同的调用。
  const pending = [input];
  while (pending.length) {
    const value = pending.pop();
    if (typeof value === 'number' && Number.isFinite(value)) continue;
    if (typeof value === 'boolean' || typeof value === 'string') continue;
    if (value && typeof value === 'object') { pending.push(...Object.values(value)); continue; }
    throw new Error('示例输入只允许有限JSON数据 / Finite JSON data required');
  }
  const typed = language === 'ts';
  if(experiment.code)return experiment.code(input,language);
  const header = [
    '// 浏览器 ES module / Browser ES module. Keep pkg/*.wasm beside the generated JS.',
    'import init, * as rcmg from "./pkg/rcmg_ffi.js";',
    '', 'await init();', '',
  ];
  if (experiment.id === 'roots') {
    const declare = (name, value) => `const ${name}${typed ? ': Float64Array' : ''} = new Float64Array(${JSON.stringify(value)});`;
    return [...header, declare('coefficients', input.coefficients), declare('interval', input.interval),
      declare('tolerances', input.tolerances),
      `const parameters = Float64Array.from({ length: ${input.samples} },`,
      `  (_, i) => interval[0] + (interval[1] - interval[0]) * i / ${input.samples - 1});`,
      '', `const roots = rcmg.isolatePolynomialRoots(coefficients, interval, tolerances, ${input.maxDepth});`,
      `const values = rcmg.samplePolynomial(coefficients, parameters, ${input.maxWork});`,
      'const result = { roots: Array.from(roots), parameters: Array.from(parameters), values: Array.from(values) };',
      'console.log(result);', ''].join('\n');
  }
  const expression = experiment.call(input);
  const resultType = typed ? `: ReturnType<typeof rcmg.${experiment.api}>` : '';
  return [...header, `const result${resultType} = ${expression};`,
    'console.log(Array.from(result));', ''].join('\n');
}
