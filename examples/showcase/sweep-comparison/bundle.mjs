// Pages 复用同站示例的 JS 和 WASM 包。离线模式整包内嵌。
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {dirname,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createRequire} from 'node:module';
import {gzipSync} from 'node:zlib';

const here=dirname(fileURLToPath(import.meta.url));
const docs=resolve(here,'../../../docs');
const {build}=createRequire(resolve(docs,'package.json'))('esbuild');
const [pkg,destination,route]=process.argv.slice(2);
if(!pkg||!destination||!destination.endsWith('.html'))throw Error('用法 node bundle.mjs <showcase Web 包目录|--online> <输出.html> [--space]');
const online=pkg==='--online';
const binding=online?{
  plugins:[{name:'pages-showcase',setup(builder){
    // 保留相对 URL，部署到仓库子路径和本地静态根时都能找到同一份绑定。
    builder.onResolve({filter:/^showcase$/},()=>({path:'../showcase/rcmg_showcase.js',external:true}));
  }}]
}:{alias:{showcase:resolve(pkg,'rcmg_showcase.js')}};
const template=await readFile(resolve(here,'view.html'),'utf8');
const license=await readFile(resolve(docs,'node_modules/three/LICENSE'),'utf8');
const result=await build({
  entryPoints:[resolve(here,'view.mjs')],format:'esm',target:'es2022',
  // 将多行 GLSL 模板转为转义字符串，保留着色器原始字节和离线文件的空白检查。
  supported:{'template-literal':false},
  define:{SPATIAL_DEFAULT:JSON.stringify(online||route==='--space'),OFFLINE:JSON.stringify(!online)},
  ...binding,nodePaths:[resolve(docs,'node_modules')],
  bundle:true,minify:true,write:false
});
const code=result.outputFiles[0].text;
let payload='';
if(!online){
  const wasm=await readFile(resolve(pkg,'rcmg_showcase_bg.wasm'));
  payload='const WASM_GZIP="'+gzipSync(wasm,{level:9}).toString('base64')+'";';
}
const page=online?template.replace('<small>RCMG</small>','<a class="home" href="../../examples.html">‹ 全部示例</a>'):template;
await mkdir(dirname(resolve(destination)),{recursive:true});
await writeFile(destination,page.replace('/* bundle */',()=>`/* Three.js\n${license} */\n${payload}\n${code}`),'utf8');
