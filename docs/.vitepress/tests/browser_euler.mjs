import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertEuler} from '../../../examples/showcase/euler-oracle.mjs';
export async function checkEuler({page,url,run,returned,pixels,output}){
 await run('四个独立Euler能力：真实前后帧、邻接/映射、孔、负控、参数和复制代码',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const r=await page.request.get(url+'demos/showcase/'+name);assert.equal(r.status(),200);await writeFile(resolve(types,'showcase',name),await r.body());
  }
  item.cases=[];
  for(const [id,scenarios] of [['topo-delete-leaf',['leaf']],['topo-join-faces',['shared-edge','with-hole','budget']],['topo-join-edges',['collinear','bend','branch']],['topo-split-edge',['shared-split']]]){
   for(const scenario of scenarios){
    await page.goto(url+'examples/showcase-'+id+'/'+scenario+'.html');const lab=page.locator('[data-lab]');await returned(lab);
    const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);let data=await read();assertEuler(data.output,data.input,id);
    const step=lab.getByRole('combobox',{name:'操作步骤 / Operation step',exact:true});
    await step.selectOption('0');const before=await pixels(lab);await step.selectOption('1');const after=await pixels(lab);
    if(data.output.summary.status==='committed')assert.notEqual(before,after);
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);assertEuler(copied.actual,data.input,id);
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    await writeFile(resolve(types,id+'-'+scenario+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(id==='topo-delete-leaf'){
     await lab.locator('[data-parameter=width_m]').fill('2');
     await page.waitForFunction(()=>{const l=document.querySelector('[data-lab]');return l.dataset.state==='returned'&&JSON.parse(l.querySelector('.rcmg-result').textContent).input.width_m===2;});
     data=await read();assertEuler(data.output,data.input,id);assert.equal(data.output.summary.after.vertices_m.at(-1)[0],4);
     // 参数更新保留用户视角；实走“适配画面”，不能截取被裁掉的末端假装完整展示。
     await lab.getByRole('button',{name:'重置视角 / Reset view',exact:true}).click();
     await page.waitForFunction(()=>!document.querySelector('[data-lab] .view-clipped'));
     assert.equal(await lab.getByText('部分几何超出画面，可适配视角',{exact:true}).count(),0);
    }
    await page.screenshot({path:resolve(output,id+'-'+scenario+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);data=await read();assertEuler(data.output,data.input,id);
    item.cases.push({id,scenario,status:data.output.summary.status,generated:data.input});
   }
  }
 });
}
