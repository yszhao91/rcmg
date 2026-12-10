import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {writeFile,mkdir} from 'node:fs/promises';
import {assertSobol} from '../../../examples/showcase/sobol-oracle.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
export async function checkSobol({page,url,run,returned,pixels,output}){
 await run('真实Sobol数字网：三情形、参数、数字移位、种子与复制代码',async item=>{
  item.inputs=[];const types=resolve(output,'types');await mkdir(types,{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await page.request.get(url+'demos/showcase/'+name);assert.equal(response.status(),200);
   await mkdir(resolve(types,'showcase'),{recursive:true});await writeFile(resolve(types,'showcase',name),await response.body());
  }
  for(const id of ['origin','digital-shift','non-power']){
   await page.goto(url+'examples/showcase-sobol-2d/'+id+'.html');const lab=page.locator('[data-lab]');await returned(lab);
   const receipt=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);
   let data=await receipt();assertSobol(data.output,data.input);item.inputs.push(data.input);
   if(id==='origin'){
    const before=await pixels(lab);await lab.locator('[data-parameter=count]').fill('256');
    await page.waitForFunction(()=>{const l=document.querySelector('[data-lab]');return l.dataset.state==='returned'&&JSON.parse(l.querySelector('.rcmg-result').textContent).input.count===256;});
    data=await receipt();assertSobol(data.output,data.input);assert.notEqual(before,await pixels(lab));
    await page.screenshot({path:resolve(output,'sobol-256.png'),fullPage:true});
   }
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);assertSobol(copied.actual,data.input);
   await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   await writeFile(resolve(types,id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);data=await receipt();assertSobol(data.output,data.input);item.inputs.push(data.input);
  }
 });
}
