import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertSampling,samplingCases} from '../../../examples/showcase/sampling-oracle.mjs';
import {examplePath,scenarios} from '../example_routes.mjs';
export async function checkSampling({page,url,run,returned,pixels,output,catalog}){
 await run('五类独立采样：原点值、非法域、可调参数、随机输入和JS/TS代码',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await page.request.get(url+'demos/showcase/'+name);assert.equal(response.status(),200);
   await writeFile(resolve(types,'showcase',name),await response.body());
  }
  item.cases=[];
  for(const entry of catalog.examples.filter(e=>samplingCases.includes(e.runtime?.case_id))){
   const id=entry.runtime.case_id;
   for(const [index,variant] of scenarios(entry).entries()){
    await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');await returned(lab);
    const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);
    let data=await read();assertSampling(data.output,data.input,id);
    if(index===0){
     const before=await pixels(lab);await lab.locator('[data-parameter=count]').fill('64');
     await page.waitForFunction(()=>{const l=document.querySelector('[data-lab]');return l.dataset.state==='returned'&&JSON.parse(l.querySelector('.rcmg-result').textContent).input.count===64;});
     data=await read();assertSampling(data.output,data.input,id);assert.notEqual(before,await pixels(lab));
    }
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);assertSampling(copied.actual,data.input,id);
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    await writeFile(resolve(types,id+'-'+variant.id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    await page.screenshot({path:resolve(output,id+'-'+variant.id+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);
    data=await read();assertSampling(data.output,data.input,id);
    item.cases.push({id,scenario:variant.id,status:data.output.summary.status,generated:data.input});
   }
  }
  assert.equal(item.cases.length,13);
 });
}
