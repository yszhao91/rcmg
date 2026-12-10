import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertRegistration} from '../../../examples/showcase/registration-oracle.mjs';
export async function checkRegistration({page,url,run,returned,pixels,output}){
 await run('独立ICP/NDT/里程计：前后点集、真实参数、拒绝/预算、种子与复制代码',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await page.request.get(url+'demos/showcase/'+name);assert.equal(response.status(),200);
   await writeFile(resolve(types,'showcase',name),await response.body());
  }
  item.cases=[];
  for(const [id,scenarios] of [['registration-icp',['room','rigid','noise','budget','no-overlap']],['registration-ndt',['room','rigid','noise','budget','no-overlap','fine-cells','small']],['odometry-rigid',['straight','turn','square']]]){
   for(const scenario of scenarios){
    await page.goto(url+'examples/showcase-'+id+'/'+scenario+'.html');const lab=page.locator('[data-lab]');await returned(lab);
    const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);let data=await read();assertRegistration(data.output,data.input,id);
    if(id.startsWith('registration-')){
     assert.match(await lab.locator('.changed-metrics').textContent(),/结果/);
     if(data.output.frames.length>1){
      const step=lab.getByRole('combobox',{name:'操作步骤 / Operation step',exact:true});
      await step.selectOption('0');const before=await pixels(lab);await step.selectOption('1');const after=await pixels(lab);
      assert.notEqual(before,after);
     }
    }
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);assertRegistration(copied.actual,data.input,id);
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    await writeFile(resolve(types,id+'-'+scenario+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(scenario==='rigid'){
     const before=await pixels(lab);await lab.locator('[data-parameter=offset_x_m]').fill('0.2');
     await page.waitForFunction(()=>{const l=document.querySelector('[data-lab]');return l.dataset.state==='returned'&&JSON.parse(l.querySelector('.rcmg-result').textContent).input.offset_x_m===.2;});
     data=await read();assertRegistration(data.output,data.input,id);
     // 最终配准可重叠：观察求解前帧，不能用相同结果画面否定参数确实改变输入。
     await lab.getByRole('combobox',{name:'操作步骤 / Operation step',exact:true}).selectOption('0');
     assert.notEqual(before,await pixels(lab));
    }
    await page.screenshot({path:resolve(output,id+'-'+scenario+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);
    data=await read();assertRegistration(data.output,data.input,id);
    item.cases.push({id,scenario,status:data.output.summary.status||'positions',generated:data.input});
   }
  }
 });
}
