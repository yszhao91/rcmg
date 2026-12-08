// 仅保留页面输入草稿；几何结果由原WASM重算，避免长期缓存全部大场景。
const inputs=new Map();
export const recallInput=id=>inputs.get(id);
export function rememberInput(id,value){if(value.input.length>65536)return;inputs.delete(id);inputs.set(id,value);if(inputs.size>128)inputs.delete(inputs.keys().next().value);}
