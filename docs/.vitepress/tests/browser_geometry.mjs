// 原生步骤、空集、约束诊断与主题筛选的真实网页交互；不重做算法。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
export async function checkGeometry({page,url,run,returned,pixels,output}){
  await run('几何约束分组、前后快照与诊断不改变原回执',async item=>{
    await page.goto(url+'labs.html');
    const focus=page.getByLabel('重点示例 / Focus',{exact:false});
    await focus.selectOption('constraint-curves');
    assert.equal(await page.locator('[data-select-example]').count(),7);
    await focus.selectOption('');
    await page.locator('[data-select-example=showcase-constraint-system-rectangle]').click();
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
    await page.locator('[data-select-example=showcase-constraint-system-conflict]').click();
    const conflict=page.locator('[data-lab=showcase-constraint-system-conflict]');await returned(conflict);
    assert.equal(await conflict.locator('.rcmg-solver-state').getAttribute('data-converged'),'false');
    assert.equal(await conflict.getAttribute('data-state'),'returned');
    item.conflict=JSON.parse(await conflict.locator('.rcmg-result').textContent()).output.summary;
  });
  await run('实体画线推拉步骤与合法空布尔结果可预览',async item=>{
    await page.locator('[data-select-example=showcase-model-patch-pull]').click();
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
    await page.locator('[data-select-example=showcase-boolean-exact-relations]').click();
    const boolean=page.locator('[data-lab=showcase-boolean-exact-relations]');await returned(boolean);
    await boolean.locator('.rcmg-presets button').filter({hasText:'equal / difference'}).click();await returned(boolean);
    const result=JSON.parse(await boolean.locator('.rcmg-result').textContent());
    assert.equal(result.output.summary.steps[0].solids,0);
    assert.equal(result.output.scene.triangles.length,0);
    assert.equal(await boolean.locator('.rcmg-visual').getAttribute('data-preview-state'),'ready');
    assert.equal(await page.locator('canvas').count(),1);
    item.empty_result=result.output.summary;
  });
}
