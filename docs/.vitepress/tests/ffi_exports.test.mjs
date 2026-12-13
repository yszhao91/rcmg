import test from 'node:test';
import assert from 'node:assert/strict';
import {requireFFIExports} from '../ffi_exports.mjs';
test('函数及类都必须同时有生成JS与真实WASM入口',()=>{
 const binding='export function polygonBoolean(\nexport class DelaunayGraph {';
 const native=['polygonBoolean','delaunaygraph_new','__wbg_delaunaygraph_free'];
 requireFFIExports(binding,new Set(native),['polygonBoolean','DelaunayGraph']);
 for(const missing of native)assert.throws(()=>requireFFIExports(binding,new Set(native.filter(n=>n!==missing)),['polygonBoolean','DelaunayGraph']),/缺少/);
 assert.throws(()=>requireFFIExports('export class Fake {}',new Set(native),['DelaunayGraph']),/缺少/);
 assert.throws(()=>requireFFIExports(binding,new Set(native),['../escape']),/Invalid/);
});
