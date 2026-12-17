// 打包已经过同一示例预设核验的 Web 绑定，离线页不发起网络请求。
import {readFile,writeFile} from 'node:fs/promises';
import {dirname,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createRequire} from 'node:module';
import {gzipSync} from 'node:zlib';

const here=dirname(fileURLToPath(import.meta.url));
const docs=resolve(here,'../../../docs');
const {build}=createRequire(resolve(docs,'package.json'))('esbuild');
const [pkg,destination,route]=process.argv.slice(2);
if(!pkg||!destination||!destination.endsWith('.html'))throw Error('用法 node bundle.mjs <showcase Web 包目录> <输出.html>');
const bindings=resolve(pkg,'rcmg_showcase.js');
const wasm=await readFile(resolve(pkg,'rcmg_showcase_bg.wasm'));
const template=await readFile(resolve(here,'view.html'),'utf8');
const license=await readFile(resolve(docs,'node_modules/three/LICENSE'),'utf8');
const result=await build({
  entryPoints:[resolve(here,'view.mjs')],format:'esm',target:'es2022',
  // 将多行 GLSL 模板转为转义字符串，保留着色器原始字节和离线文件的空白检查。
  supported:{'template-literal':false},
  define:{SPATIAL_DEFAULT:JSON.stringify(route==='--space')},
  alias:{showcase:bindings},nodePaths:[resolve(docs,'node_modules')],
  bundle:true,minify:true,write:false
});
const code=result.outputFiles[0].text;
const payload=gzipSync(wasm,{level:9}).toString('base64');
await writeFile(destination,template.replace('/* bundle */',()=>`/* Three.js\n${license} */\nconst WASM_GZIP="${payload}";\n${code}`),'utf8');
