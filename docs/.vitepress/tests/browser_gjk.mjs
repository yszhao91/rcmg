import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
import {assertGjk} from '../../../examples/showcase/gjk-oracle.mjs';
export async function checkGjk({page,url,run,returned,pixels,output}){
 await run('GJK独立球/盒例：接触、分离、退化与未决，真实参数、随机及复制代码',async item=>{
  const types=resolve(output,'types');await mkdir(resolve(types,'showcase'),{recursive:true});
  for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts']){
   const response=await page.request.get(url+'demos/showcase/'+name);assert.equal(response.status(),200);await writeFile(resolve(types,'showcase',name),await response.body());
  }
  item.cases=[];
  for(const [id,scenarios]of [['gjk-spheres',['overlap','touch','separated','budget']],['gjk-boxes',['face','edge','corner','plane','separated','budget']]]){
   for(const scenario of scenarios){
    await page.goto(url+'examples/showcase-'+id+'/'+scenario+'.html');const lab=page.locator('[data-lab]');await returned(lab);
    const read=()=>lab.locator('.rcmg-result').textContent().then(JSON.parse);let data=await read();assertGjk(data.output,data.input);
    assert.match(await lab.locator('.changed-metrics').textContent(),/接近状态.*(分离|容差内|尚未判定)/);
    if(scenario==='budget')assert.equal(data.output.summary.status,'unresolved');
    else assert.notEqual(data.output.summary.status,'unresolved');
    const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,data.output);assertGjk(copied.actual,data.input);
    await lab.locator('.rcmg-code-language select').selectOption('ts');await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
    await writeFile(resolve(types,id+'-'+scenario+'.ts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
    await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
    if(scenario==='overlap'||scenario==='face'){
     const before=await pixels(lab);await lab.locator('[data-parameter=offset_x_m]').fill('4');
     await page.waitForFunction(()=>{const l=document.querySelector('[data-lab]');return l.dataset.state==='returned'&&JSON.parse(l.querySelector('.rcmg-result').textContent).input.offset_x_m===4;});
     data=await read();assertGjk(data.output,data.input);assert.equal(data.output.summary.status,'separated');
     await lab.getByRole('button',{name:'重置视角 / Reset view',exact:true}).click();
     await page.waitForFunction(()=>!document.querySelector('[data-lab] .view-clipped'));
     assert.notEqual(before,await pixels(lab));
    }
    await page.screenshot({path:resolve(output,id+'-'+scenario+'.png'),fullPage:true});
    await lab.getByRole('button',{name:'换一组输入',exact:true}).click();await returned(lab);data=await read();assertGjk(data.output,data.input);
    item.cases.push({id,scenario,status:data.output.summary.status,generated:data.input});
   }
  }
 });
}
