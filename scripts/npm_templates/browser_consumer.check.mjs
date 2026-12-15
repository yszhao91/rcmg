// 干净tgz消费→原Vite生产构建→真实HTTP/Chrome。没有额外npm安装或WASM拷贝补丁。
import assert from 'node:assert/strict';
import { mkdir, readFile, writeFile, stat, access } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { collectPage, failureMessages, pixelEvidence, serve } from '../browser_support.mjs';

const here = dirname(fileURLToPath(import.meta.url)), root = resolve(here, '../../..');
const options = { tarball:'', name:'@xort/rcmg', output:'', port:8806,
  vite:resolve(root,'rcmg/docs/node_modules/vite'), playwright:resolve(root,'apps/xor-app/editor-web/node_modules/playwright'),
  chrome:'C:/Program Files/Google/Chrome/Application/chrome.exe', npmCli:resolve(dirname(process.execPath),'node_modules/npm/bin/npm-cli.js') };
for (let i=2;i<process.argv.length;i++) {
  const key=process.argv[i].replace(/^--/,''), value=process.argv[++i];
  assert.ok(key in options && value && !value.startsWith('--'), '非法CLI参数'); options[key]=key==='port'?Number(value):value;
}
assert.match(options.name,/^(?:@[a-z0-9][a-z0-9._-]*\/)?[a-z0-9][a-z0-9._-]*$/);
assert.ok(options.tarball && options.output && Number.isInteger(options.port) && options.port>0 && options.port<65536);
for (const key of ['tarball','output','vite','playwright','chrome','npmCli']) options[key]=resolve(options[key]);
try { await access(options.output); throw new Error('输出目录已经存在，拒绝覆盖原件'); } catch (error) { if(error.code!=='ENOENT')throw error; }
await mkdir(options.output,{recursive:true});
const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
const report={status:'running',started_utc:new Date().toISOString(),options,cases:[],builds:[],
  runner_sha256:hash(await readFile(fileURLToPath(import.meta.url))),
  tarball_sha256:hash(await readFile(options.tarball)),
  limitations:['仅当前真实npm tarball、Vite版本和Chrome，不代表其他bundler/浏览器或公开发布。','没有核验npm scope控制权。']};
let server,browser;
function command(name,args,cwd) {
  const result=spawnSync(process.execPath,args,{cwd,encoding:'utf8',timeout:60000,windowsHide:true});
  return Promise.all([writeFile(resolve(options.output,name+'.stdout.log'),result.stdout??'','utf8'),
    writeFile(resolve(options.output,name+'.stderr.log'),result.stderr??'','utf8')]).then(()=>{
      assert.equal(result.status,0,`${name}失败：${result.error??result.stderr}`); return result.stdout;
    });
}
async function capture(page,entry,label) {
  const path=resolve(options.output,entry.name+'-'+label+'.png');
  const image={path,...pixelEvidence(await page.locator('canvas').screenshot({path}),PNG)};
  entry.images.push(image); return image;
}
const require=createRequire(import.meta.url), {chromium}=require(options.playwright);
const {PNG}=require(resolve(options.playwright,'../playwright-core/lib/utilsBundle.js'));
const base=`http://127.0.0.1:${options.port}`;
async function verify(name,path,width,wasmHash) {
  const context=await browser.newContext({viewport:{width,height:900},deviceScaleFactor:1});
  const page=await context.newPage(); page.setDefaultTimeout(30000);
  const entry={name,status:'running',logs:collectPage(page),wasm:[],images:[],steps:[]};report.cases.push(entry);
  const pending=[];
  page.on('response',response=>{if(new URL(response.url()).pathname.endsWith('.wasm')) pending.push((async()=>{
    const bytes=await response.body(); entry.wasm.push({url:response.url(),status:response.status(),
      mime:response.headers()['content-type'],bytes:bytes.length,sha256:hash(bytes)});
  })());});
  const result=async()=>JSON.parse(await page.locator('#result').innerText());
  try {
    assert.ok((await page.goto(base+path,{waitUntil:'networkidle'})).ok());
    await page.waitForFunction(()=>document.documentElement.dataset.state);
    assert.equal(await page.locator('html').getAttribute('data-state'),'passed',await page.locator('#status').innerText());
    const initial=await result(); entry.steps.push(initial); assert.equal(initial.api_count,7); assert.equal(initial.value,7);
    if(['0.2','0.3','0.4'].includes(report.installed.provenance.api_profile)) {
      if(['0.3','0.4'].includes(report.installed.provenance.api_profile)) assert.equal(initial.release2.sketch.edits,5);
      assert.equal(initial.release2.material_union,7);assert.equal(initial.release2.offset,96);
      assert.equal(initial.release2.stroke,24);assert.equal(initial.release2.clipped_cell,7.5);
      assert.equal(initial.release2.original_bigint,'18446744073709551615');
      assert.deepEqual(initial.worker.release2,initial.release2);
    }
    assert.equal(initial.worker.status,'passed');assert.equal(initial.worker.value,7);
    const before=await capture(page,entry,'initial');assert.ok(before.differingPixels>100);
    await page.locator('#parameter').fill('-3');await page.locator('#run').click();
    const changed=await result();entry.steps.push(changed);assert.equal(changed.value,-5);
    const after=await capture(page,entry,'edited');assert.notEqual(after.sha256,before.sha256);
    await page.locator('#budget').fill('0');await page.locator('#run').click();
    const rejected=await result();entry.steps.push(rejected);assert.equal(rejected.status,'error');assert.match(rejected.error,/WorkBudgetExceeded/);
    assert.ok((await capture(page,entry,'rejected')).differingPixels<50);
    await page.locator('#budget').fill('32');await page.keyboard.press('Tab');await page.keyboard.press('Enter');
    const recovered=await result();entry.steps.push(recovered);assert.equal(recovered.status,'passed');assert.equal(recovered.value,-5);
    entry.layout=await page.evaluate(()=>({viewport:innerWidth,width:document.documentElement.scrollWidth}));
    assert.ok(entry.layout.width<=width+1);
    await Promise.all(pending);assert.equal(entry.wasm.length,2,'主线程和独立Worker各初始化一次同源wasm');
    for(const resource of entry.wasm){
      assert.equal(resource.sha256,wasmHash);assert.equal(resource.mime,'application/wasm');
      assert.ok(new URL(resource.url).pathname.startsWith(path));
    }
    entry.status='passed';
  }catch(error){entry.status='failed';entry.error=String(error.stack??error);}
  finally {
    await Promise.allSettled(pending); entry.failures=failureMessages(entry.logs);if(entry.failures.length)entry.status='failed';
    await page.screenshot({path:resolve(options.output,name+'-page.png'),fullPage:true});await context.close();
  }
}
try {
  const consumer=resolve(options.output,'consumer');await mkdir(consumer);
  await writeFile(resolve(consumer,'package.json'),JSON.stringify({name:'rcmg-vite-consumer',private:true,type:'module'})+'\n','utf8');
  await command('npm-install-offline',[options.npmCli,'install','--offline','--ignore-scripts','--no-audit','--no-fund',
    '--package-lock=false','--registry=http://127.0.0.1:9',options.tarball],consumer);
  for (const [source,destination] of [['browser_consumer.html','index.html'],['browser_consumer.mjs','app.mjs'],['browser_worker.mjs','browser_worker.mjs'],['release2_checks.mjs','release2_checks.mjs']]) {
    await writeFile(resolve(consumer,destination),(await readFile(resolve(here,source),'utf8')).replaceAll('@PACKAGE@',options.name),'utf8');
  }
  const installed=resolve(consumer,'node_modules',options.name);
  const wasm=await readFile(resolve(installed,'web/rcmg_ffi_bg.wasm')), wasmHash=hash(wasm);
  report.installed={package:installed,wasm_bytes:wasm.length,wasm_sha256:wasmHash,
    provenance:JSON.parse(await readFile(resolve(installed,'PROVENANCE.json'),'utf8'))};
  const {build,version}=await import(pathToFileURL(resolve(options.vite,'dist/node/index.js')).href);report.vite_version=version;
  const site=resolve(options.output,'site');
  for (const path of ['/','/nested/rcmg/']) {
    const logs=[]; const outDir=resolve(site,'.'+path);
    const logger={hasWarned:false,info:message=>logs.push({level:'info',message}),warn:message=>logs.push({level:'warn',message}),
      warnOnce:message=>logs.push({level:'warn',message}),error:message=>logs.push({level:'error',message}),clearScreen(){},hasErrorLogged(){return false;}};
    const built=await build({root:consumer,base:path,configFile:false,customLogger:logger,publicDir:false,worker:{format:'es'},
      build:{outDir,emptyOutDir:false,target:'es2022',assetsInlineLimit:0,minify:false}});
    const outputs=(Array.isArray(built)?built:[built]).flatMap(value=>value.output);
    const assets=outputs.filter(value=>value.fileName.endsWith('.wasm'));
    assert.equal(assets.length,1,'Vite必须实际输出一个wasm资产，不可仅保留运行时裸路径');
    assert.equal(hash(await readFile(resolve(outDir,assets[0].fileName))),wasmHash);
    report.builds.push({base:path,outDir,logs,files:outputs.map(value=>value.fileName)});
  }
  server=await serve(site,options.port);
  browser=await chromium.launch({executablePath:options.chrome,headless:true,args:['--no-first-run']});report.browser_version=browser.version();
  report.playwright_version=JSON.parse(await readFile(resolve(options.playwright,'package.json'),'utf8')).version;
  await verify('vite-root-desktop','/',1280,wasmHash);
  await verify('vite-nested-desktop','/nested/rcmg/',1280,wasmHash);
  await verify('vite-nested-mobile-390','/nested/rcmg/',390,wasmHash);
  report.status=report.cases.every(entry=>entry.status==='passed')?'passed':'failed';
}catch(error){report.status='failed';report.error=String(error.stack??error);}
finally {
  await browser?.close();if(server)await new Promise(done=>server.close(done));report.finished_utc=new Date().toISOString();
  const path=resolve(options.output,'npm-browser-report.json');await writeFile(path,JSON.stringify(report,null,2)+'\n','utf8');
  console.log(JSON.stringify({status:report.status,report:path,error:report.error,cases:report.cases.map(({name,status,error})=>({name,status,error}))}));
  if(report.status!=='passed')process.exitCode=1;
}
