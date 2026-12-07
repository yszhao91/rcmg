import {selectExample,openFilters} from './browser_select.mjs';
// 原生步骤、空集、约束诊断与主题筛选的真实网页交互；不重做算法。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
export async function checkGeometry(context){
  const {page,url,run,returned,pixels,output}=context;
  await run('几何约束分组、前后快照与诊断不改变原回执',async item=>{
    await page.goto(url+'labs.html');
    await openFilters(page);
    const focus=page.getByLabel('重点示例 / Focus',{exact:false});
    await focus.selectOption('constraint-curves');
    assert.equal(await page.locator('[data-select-example]').count(),7);
    await focus.selectOption('');
    await selectExample(page,'showcase-constraint-system-rectangle');
    const lab=page.locator('[data-lab=showcase-constraint-system-rectangle]');await returned(lab);
    assert.equal(await lab.locator('.rcmg-solver-state').getAttribute('data-converged'),'true');
    assert.equal(await lab.locator('canvas').getAttribute('data-dimension'),'2');
    const raw=await lab.locator('.rcmg-result').textContent();
    const steps=lab.getByRole('combobox',{name:'操作步骤 / Operation step'});
    await steps.selectOption('0');const before=await pixels(lab);
    await steps.selectOption('1');assert.notEqual(await pixels(lab),before);
    assert.equal(await lab.locator('.rcmg-result').textContent(),raw);
    item.rectangle=JSON.parse(raw).output.summary;
    await page.screenshot({path:resolve(output,'constraint-rectangle.png'),fullPage:true});
    await selectExample(page,'showcase-constraint-system-conflict');
    const conflict=page.locator('[data-lab=showcase-constraint-system-conflict]');await returned(conflict);
    assert.equal(await conflict.locator('.rcmg-solver-state').getAttribute('data-converged'),'false');
    assert.equal(await conflict.getAttribute('data-state'),'returned');
    item.conflict=JSON.parse(await conflict.locator('.rcmg-result').textContent()).output.summary;
  });
  await run('实体画线推拉步骤与合法空布尔结果可预览',async item=>{
    await selectExample(page,'showcase-model-patch-pull');
    const lab=page.locator('[data-lab=showcase-model-patch-pull]');await returned(lab);
    assert.equal(await lab.locator('canvas').getAttribute('data-up-axis'),'z');
    const raw=await lab.locator('.rcmg-result').textContent();const data=JSON.parse(raw);
    const steps=lab.getByRole('combobox',{name:'操作步骤 / Operation step'});
    assert.equal(await steps.locator('option').count(),7);
    await steps.selectOption('0');const before=await pixels(lab);
    await steps.selectOption('6');assert.notEqual(await pixels(lab),before);
    assert.equal(await lab.locator('.rcmg-result').textContent(),raw);
    assert.ok(Math.abs(data.output.summary.final.volume_m3-1.125)<1e-6);
    item.modeling=data.output.summary;
    await page.screenshot({path:resolve(output,'model-patch-pull.png'),fullPage:true});
    await selectExample(page,'showcase-boolean-exact-relations');
    const boolean=page.locator('[data-lab=showcase-boolean-exact-relations]');await returned(boolean);
    await boolean.locator('.rcmg-presets button').filter({hasText:'equal / difference'}).click();await returned(boolean);
    const result=JSON.parse(await boolean.locator('.rcmg-result').textContent());
    assert.equal(result.output.summary.steps[0].solids,0);
    assert.equal(result.output.scene.triangles.length,0);
    assert.equal(await boolean.locator('.rcmg-visual').getAttribute('data-preview-state'),'ready');
    assert.equal(await page.locator('canvas').count(),1);
    item.empty_result=result.output.summary;
  });
  await checkSplineProjection(context);
}

export async function checkSplineProjection({page,url,run,returned,pixels,output}) {
  await run('复杂样条反求参数实际执行AD/Hessian，控件与种子可重放',async item=>{
    await page.goto(url+'labs.html');await selectExample(page,'showcase-constraint-point-on-curve');
    const lab=page.locator('[data-lab="showcase-constraint-point-on-curve"]');await returned(lab);
    const receipt=async()=>{await returned(lab);return JSON.parse(await lab.locator('.rcmg-result').textContent());};
    item.presets=[];
    for(const name of ['unclamped-end','nonuniform-repeated-knot','active-span-64-controls']) {
      await lab.locator(`[data-preset="${name}"]`).click();
      const r=await receipt(),s=r.output.summary;
      assert.equal(s.converged,true);assert.equal(r.input.solve_for,'parameter');
      assert.ok(s.jacobian_diagnostics.some(d=>d.automatic_evaluations>0));
      assert.ok(s.jacobian_diagnostics.every(d=>d.finite_difference_evaluations===0));
      assert.ok(s.hessian_diagnostics.some(d=>d.exact_evaluations>0));
      assert.ok(s.hessian_diagnostics.every(d=>d.finite_difference_evaluations===0));
      const probe=i=>r.output.frames[i].scene.labels.find(l=>l.text.startsWith('q(')).point;
      assert.notDeepEqual(probe(0),probe(1));
      const step=lab.getByRole('combobox',{name:'操作步骤 / Operation step'});
      await step.selectOption('0');const before=await pixels(lab);await step.selectOption('1');
      assert.notEqual(await pixels(lab),before);item.presets.push({name,...r});
      await lab.screenshot({path:resolve(output,name+'.png')});
    }
    assert.equal(await lab.locator('[data-parameter="curve"] option').count(),13);
    assert.equal(await lab.locator('.rcmg-presets button').count(),4);
    await lab.locator('[data-parameter="solve_for"]').selectOption('point');
    await lab.getByRole('button',{name:'更新结果 / Run',exact:true}).click();
    let r=await receipt();assert.equal(r.input.solve_for,'point');assert.deepEqual(r.output.summary.fixed_entities,[0,1]);
    const slider=lab.locator('[data-parameter="fraction"]');await slider.press('Home');await receipt();
    for(let i=0;i<25;i++){await slider.press('ArrowRight');await receipt();}
    r=await receipt();assert.equal(r.input.fraction,.25);item.control=r;
    await lab.locator('.rcmg-seed-replay summary').click();item.random=[];
    for(const seed of ['42','42','7']){
      await lab.getByLabel('随机种子 / Random seed',{exact:true}).fill(seed);
      await lab.getByRole('button',{name:'按种子生成 / Replay seed',exact:true}).click();
      const r=await receipt();assert.equal(r.output.summary.converged,true);item.random.push(r);
    }
    assert.deepEqual(item.random[0].input,item.random[1].input);
    assert.notDeepEqual(item.random[1].input,item.random[2].input);
  });
}
