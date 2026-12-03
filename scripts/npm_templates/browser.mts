import init, { sampleBezier3 } from '@PACKAGE@';
import explicitInit from '@PACKAGE@/web';
// 此叶仅验证Bundler条件类型；HTTP/真实浏览器运行另行验收。
const initialize: typeof explicitInit = init;
const values: Float64Array = sampleBezier3(new Float64Array(12), new Float64Array([0.5]), 100);
if (false) {
  // @ts-expect-error strictNullChecks 下 null 不属于原初始化合同。
  initialize(null);
}
void values;
