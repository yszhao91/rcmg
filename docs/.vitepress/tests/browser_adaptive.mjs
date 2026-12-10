import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {writeFile,mkdir} from 'node:fs/promises';
import {assertAdaptive} from '../../../examples/showcase/adaptive-oracle.mjs';
import {executeCopiedJS} from './browser_showcase.mjs';
export async function checkAdaptive({page,url,run,returned,output}){
 await run('积分预算耗尽不伪装为成功，修改预算可恢复',async item=>{
  item.cases=[];
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await page.request.get(url+'demos/showcase/'+name);assert.equal(response.status(),200);
   await writeFile(resolve(types,'showcase',name),await response.body());
  }
  for(const [id,status] of [['converged','estimated_converged'],['depth-limit','DepthLimit'],['evaluation-budget','EvaluationBudget']]){
   await page.goto(url+'examples/showcase-adaptive-integration/'+id+'.html');const lab=page.locator('[data-lab]');await returned(lab);
   const read=async()=>JSON.parse(await lab.locator('.rcmg-result').textContent());let data=await read();assertAdaptive(data.output,data.input);assert.equal(data.output.summary.termination,status);
   const copy=await executeCopiedJS(page,lab);assert.deepEqual(copy.actual,data.output);assertAdaptive(copy.actual,data.input);
   await lab.locator('.rcmg-code-language select').selectOption('ts');
   await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   await writeFile(resolve(types,id+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   if(id==='evaluation-budget'){
    await lab.locator('[data-parameter=max_evaluations]').fill('10000');
    await page.waitForFunction(()=>{const l=document.querySelector('[data-lab]');return l.dataset.state==='returned'&&JSON.parse(l.querySelector('.rcmg-result').textContent).input.max_evaluations===10000;});
    data=await read();assertAdaptive(data.output,data.input);assert.equal(data.output.summary.termination,'estimated_converged');
   }
   await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);data=await read();assertAdaptive(data.output,data.input);
   item.cases.push({id,generated:data.input,status:data.output.summary.termination});
  }
  await page.screenshot({path:resolve(output,'adaptive-restored.png'),fullPage:true});
 });
}
