import { samplePolynomial, transformPoints4 } from '@PACKAGE@';
import { sampleBezier3 } from '@PACKAGE@/node';
const values: Float64Array = samplePolynomial(new Float64Array([1, 2]), new Float64Array([3]), 32);
if (values[0] !== 7) throw new Error('TypeScript编译后真实WASM输出不符');
if (false) {
  // @ts-expect-error 普通数组不是原TypedArray合同，不能让any声明蒙混过关。
  samplePolynomial([1, 2], new Float64Array([3]), 32);
  // @ts-expect-error 结果不是字符串。
  const wrong: string = transformPoints4(new Float64Array(16), new Float64Array(4), 32);
  void wrong;
}
void sampleBezier3;
console.log(JSON.stringify({status:'passed', mode:'typescript-emitted-node', value:values[0]}));
