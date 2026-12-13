// 固定wasm-bindgen0.2.118生成合同：函数同名；类需真实构造和析构入口。
export function requireFFIExports(binding,wasmExports,names){
 for(const name of names){
  if(!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name))throw new Error('Invalid formal export name');
  const fn=binding.includes(`function ${name}(`)&&wasmExports.has(name);
  const stem=name.toLowerCase();
  const cls=binding.includes(`export class ${name} {`)
    &&wasmExports.has(`${stem}_new`)&&wasmExports.has(`__wbg_${stem}_free`);
  if(!fn&&!cls)throw new Error(`资源阶段的 JS/WASM 缺少 ${name}；不可使用旧包`);
 }
}
