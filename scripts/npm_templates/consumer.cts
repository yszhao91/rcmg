import rcmg = require('@PACKAGE@');
const values: Float64Array = rcmg.samplePolynomial(new Float64Array([2, 3]), new Float64Array([4]), 32);
if (values[0] !== 14) throw new Error('TypeScript CommonJS真实WASM输出不符');
console.log(JSON.stringify({status:'passed', mode:'typescript-emitted-commonjs', value:values[0]}));
