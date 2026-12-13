// 验证真实目标控件、奇异初值、随机重放和复制调用；不以页面存在代替求解成功。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {mkdir,writeFile,copyFile} from 'node:fs/promises';
import {executeCopiedJS} from './browser_showcase.mjs';
import {examplePath,scenarios} from '../example_routes.mjs';
import {assertRobotIK} from '../../../examples/showcase/robot-ik-oracle.mjs';
export async function checkRobotIK({page,url,run,returned,pixels,output,catalog,directory}){
 const entry=catalog.examples.find(e=>e.id==='showcase-robot-position-ik');assert.ok(entry);
 const copies=resolve(output,'copied-robot-ik');await mkdir(resolve(copies,'showcase'),{recursive:true});
 for(const name of ['rcmg_showcase.d.ts','rcmg_showcase_bg.wasm.d.ts'])await copyFile(resolve(directory,'demos/showcase',name),resolve(copies,'showcase',name));
 const receipt=async lab=>{await returned(lab);const r=JSON.parse(await lab.locator('.rcmg-result').textContent());assertRobotIK(r.output,r.input);return r;};
 await run('位置IK六个独立情形与真实JS/TS复制',async item=>{
  item.cases=[];
  for(const variant of scenarios(entry)){
   await page.goto(url+examplePath(entry,variant).slice(1));const lab=page.locator('[data-lab]');
   const r=await receipt(lab),s=r.output.summary;
   assert.equal(s.status,['singular-seed','outside-outer-reach'].includes(variant.id)?'unresolved':'converged');
   const copied=await executeCopiedJS(page,lab);assert.deepEqual(copied.actual,r.output);assertRobotIK(copied.actual,r.input);
   await writeFile(resolve(copies,variant.id+'.mjs'),copied.js,'utf8');
   await lab.locator('.rcmg-code-language select').selectOption('ts');
   await lab.getByRole('button',{name:'复制 / Copy',exact:true}).click();
   await writeFile(resolve(copies,variant.id+'.mts'),await page.evaluate(()=>navigator.clipboard.readText()),'utf8');
   await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).click();
   await lab.screenshot({path:resolve(output,'robot-ik-'+variant.id+'.png')});
   item.cases.push({scenario:variant.id,input:r.input,summary:s});
  }
 });
 await run('目标控件改变实际姿态且随机种子可重放',async item=>{
  await page.goto(url+examplePath(entry,scenarios(entry)[0]).slice(1));const lab=page.locator('[data-lab]');
  const initial=await receipt(lab),image=await pixels(lab);
  await lab.locator('[data-parameter=target_x_m]').fill('1.2');await lab.locator('[data-parameter=target_y_m]').fill('0.8');
  await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();const changed=await receipt(lab);
  assert.equal(changed.output.summary.status,'converged');assert.notDeepEqual(changed.output.summary.joint_positions_m,initial.output.summary.joint_positions_m);
  assert.notEqual(await pixels(lab),image);
  await lab.locator('.advanced-parameters summary').click();
  await lab.locator('[data-parameter=max_iterations]').fill('1');
  await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
  const limited=await receipt(lab);assert.equal(limited.output.summary.status,'unresolved');
  await lab.locator('[data-parameter=max_iterations]').fill('200');
  await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
  const recovered=await receipt(lab);assert.equal(recovered.output.summary.status,'converged');
  item.iteration_budget={limited:limited.output.summary,recovered:recovered.output.summary};
  const replay=lab.locator('.rcmg-seed-replay');if(await replay.getAttribute('open')===null)await replay.locator('summary').click();
  const records=[];
  for(const seed of ['42','42','7']){
   await lab.getByLabel('随机种子 / Random seed',{exact:true}).fill(seed);
   await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();records.push(await receipt(lab));
  }
  assert.deepEqual(records[0].input,records[1].input);assert.deepEqual(records[0].output,records[1].output);
  assert.notDeepEqual(records[1].input,records[2].input);item.generated=records;item.changed=changed;
  await page.setViewportSize({width:390,height:844});
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
  await lab.screenshot({path:resolve(output,'robot-ik-mobile.png')});await page.setViewportSize({width:1440,height:1080});
 });
}
