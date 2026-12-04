import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {selectExample} from './browser_select.mjs';
export async function checkDirectory({page,url,run,returned,catalog}) {
  await run('文档分层导航、完整示例目录与站内模块阅读',async item=>{
    await page.goto(url+'start.html');
    await page.getByRole('heading',{name:/文档与示例导航/}).waitFor();
    await page.goto(url+'examples.html');
    assert.equal(await page.locator('.rcmg-directory-group').count(),10);
    const links=page.locator('.rcmg-directory-group li>a');
    assert.equal(await links.count(),catalog.examples.length);
    const urls=await links.evaluateAll(nodes=>nodes.map(node=>node.href));
    assert.equal(new Set(urls).size,catalog.examples.length);
    await page.locator('.rcmg-directory input').fill('矩形');
    assert.equal(await links.count(),1);await links.first().click();
    const lab=page.locator('[data-lab=showcase-constraint-system-rectangle]');await returned(lab);
    assert.equal(await page.locator('.rcmg-example-list details[open]').count(),1);
    assert.equal(await lab.getByRole('tab',{name:'预览 / Preview',exact:true}).getAttribute('aria-selected'),'true');
    assert.equal(await lab.locator('.rcmg-metrics').getAttribute('open'),null);
    assert.ok(await lab.locator('.rcmg-observation').isVisible());
    await page.goto(url+'reference/rcmg-core.html');
    assert.ok((await page.locator('.vp-doc').textContent()).includes('rcmg-core'));
    for(const module of catalog.capability_groups) assert.equal((await page.request.get(url+'reference/'+module.id+'.html')).status(),200,module.id);
    item.unique_examples=urls.length;
  });
}
export async function checkClarity(context) {
  await checkDirectory(context);
  const {page,url,run,returned,pixels,output}=context;
  await run('综合演示入口、参数化开槽与四连杆驱动',async item=>{
    await page.goto(url+'labs.html');
    const plate=page.locator('[data-lab=showcase-project-parametric-plate]');await returned(plate);
    assert.equal(await page.locator('[data-select-example]').count(),6);
    const receipt=JSON.parse(await plate.locator('.rcmg-result').textContent());
    assert.equal(receipt.output.summary.steps.at(-1).solids,1);
    const canvas=await plate.locator('canvas').boundingBox(),controls=await plate.locator('.rcmg-lab-controls').boundingBox();
    assert.ok(controls.x>=canvas.x+canvas.width,'desktop controls must sit beside the view');
    await page.evaluate(()=>scrollTo(0,0));await page.screenshot({path:resolve(output,'workflow-plate-desktop.png'),fullPage:false});
    await selectExample(page,'showcase-constraint-system-four-bar');
    const mechanism=page.locator('[data-lab=showcase-constraint-system-four-bar]');await returned(mechanism);
    const before=JSON.parse(await mechanism.locator('.rcmg-result').textContent()).output;
    const driver=mechanism.locator('[data-parameter=drive_angle_rad]');await driver.focus();await driver.press('ArrowRight');await returned(mechanism);
    const after=JSON.parse(await mechanism.locator('.rcmg-result').textContent()).output;
    assert.notDeepEqual(after.summary.after_parameters[2],before.summary.after_parameters[2]);
    assert.equal(after.summary.converged,true);assert.deepEqual(after.summary.after_parameters.slice(0,2),before.summary.after_parameters.slice(0,2));
    await pixels(mechanism);const sceneBounds=await mechanism.locator('canvas').boundingBox();
    await page.mouse.move(sceneBounds.x+sceneBounds.width*.4,sceneBounds.y+sceneBounds.height*.5);await page.mouse.down();
    await page.mouse.move(sceneBounds.x+sceneBounds.width*.48,sceneBounds.y+sceneBounds.height*.55,{steps:4});await page.mouse.up();
    const anchor=mechanism.locator('.rcmg-point-labels span').filter({hasText:/^0$/});
    const anchorPosition=await anchor.getAttribute('style');
    await driver.scrollIntoViewIfNeeded();const track=await driver.boundingBox();
    const oldAngle=JSON.parse(await mechanism.locator('.rcmg-result').textContent()).input.drive_angle_rad;
    await page.mouse.move(track.x+track.width*.5,track.y+track.height*.5);await page.mouse.down();
    try {
      await page.mouse.move(track.x+track.width*.65,track.y+track.height*.5,{steps:5});
      await page.waitForFunction(old=>{const lab=document.querySelector('[data-lab=showcase-constraint-system-four-bar]');
        return lab?.dataset.state==='returned' && JSON.parse(lab.querySelector('.rcmg-result').textContent).input.drive_angle_rad!==old;},oldAngle);
      item.updated_before_mouse_release=true;
      assert.equal(await anchor.getAttribute('style'),anchorPosition,'driving the mechanism must preserve the user view and fixed anchor projection');
    } finally {await page.mouse.up();}
    item.plate=receipt.output.summary;item.linkage=after.summary;
    await page.setViewportSize({width:390,height:844});await page.goto(url+'labs.html');
    const mobile=page.locator('[data-lab=showcase-project-parametric-plate]');await returned(mobile);await page.evaluate(()=>scrollTo(0,0));
    assert.equal(await page.locator('.rcmg-mobile-directory').getAttribute('open'),null);
    await page.screenshot({path:resolve(output,'workflow-plate-mobile-before.png'),fullPage:true});
    assert.ok((await mobile.locator('canvas').boundingBox()).y<844,'mobile should show geometry before the control form');
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
    await page.screenshot({path:resolve(output,'workflow-plate-mobile.png'),fullPage:false});await page.setViewportSize({width:1400,height:1000});
  });
  await run('全部交互入口的数值控件与真实表单提交',async item=>{
    await page.goto(url+'labs.html');
    const entries=context.catalog.examples.filter(entry=>entry.kind==='web_lab');
    for(const entry of entries) {
      await selectExample(page,entry.id);
      const lab=page.locator(`[data-lab="${entry.visual_url.split('#')[1]}"]`);await returned(lab);
      assert.ok(await lab.locator('form').evaluate(form=>form.noValidate && form.checkValidity()),entry.id);
      await lab.getByRole('button',{name:'运行 WASM / Run',exact:true}).click();await returned(lab);
    }
    item.submitted_examples=entries.length;
  });
  await run('尺寸控件驱动真实求解、叠加与残差图不修改原回执',async item=>{
    await page.goto(url+'labs.html#showcase-constraint-system-rectangle');
    const lab=page.locator('[data-lab=showcase-constraint-system-rectangle]');await returned(lab);
    await lab.locator('[data-parameter=target_width_m]').fill('3.6');
    await lab.locator('[data-parameter=target_height_m]').fill('0.8');
    await lab.locator('[data-parameter=target_height_m]').blur();
    assert.ok(await lab.locator('form').evaluate(form=>form.checkValidity()),'continuous geometric dimensions must not be quantized by an HTML step grid');
    await lab.getByRole('button',{name:'运行 WASM / Run',exact:true}).click();await returned(lab);
    const raw=await lab.locator('.rcmg-result').textContent(),receipt=JSON.parse(raw);
    const p=receipt.output.summary.after_parameters;
    assert.ok(Math.abs(p[2][0]-3.6)<1e-4&&Math.abs(p[2][1]-.8)<1e-4);
    assert.ok((await lab.locator('.rcmg-point-labels').textContent()).includes('target 3.600'));
    assert.ok(await lab.locator('.rcmg-residual-chart svg').isVisible());
    const before=await pixels(lab);await lab.getByRole('checkbox',{name:/叠加初始轮廓/}).check();
    assert.notEqual(await pixels(lab),before);
    assert.equal(await lab.locator('.rcmg-result').textContent(),raw);
    assert.equal(await page.locator('canvas').count(),1);
    await page.screenshot({path:resolve(output,'dimensional-sketch-overlay.png'),fullPage:true});
    item.dimensions=receipt.output.summary.dimensional_targets_m;
    await page.setViewportSize({width:390,height:844});
    assert.ok(await lab.locator('[data-parameter=target_width_m]').isVisible());
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
    await page.screenshot({path:resolve(output,'dimensional-sketch-mobile.png'),fullPage:true});
    await page.setViewportSize({width:1400,height:1000});
  });
  await run('积分分区和动态范围查询展示真实算法差异',async item=>{
    await page.goto(url+'labs.html#showcase-integration');
    const lab=page.locator('[data-lab=showcase-integration]');await returned(lab);
    const intervals=lab.locator('[data-parameter=intervals]');await intervals.fill('2');await intervals.blur();
    await lab.getByRole('button',{name:'运行 WASM / Run',exact:true}).click();await returned(lab);
    const a=JSON.parse(await lab.locator('.rcmg-result').textContent());const before=await pixels(lab);
    await intervals.fill('4');await intervals.blur();await lab.getByRole('button',{name:'运行 WASM / Run',exact:true}).click();await returned(lab);
    const b=JSON.parse(await lab.locator('.rcmg-result').textContent());
    assert.ok(Math.abs(a.output.summary.trapezoid_error-4*b.output.summary.trapezoid_error)<1e-12);
    assert.notEqual(await pixels(lab),before);item.integration=b.output.summary;
    await page.screenshot({path:resolve(output,'integration-partitions.png'),fullPage:true});
    await page.goto(url+'labs.html#showcase-spatial-dynamic');
    const spatial=page.locator('[data-lab=showcase-spatial-dynamic]');await returned(spatial);
    const raw=await spatial.locator('.rcmg-result').textContent();const receipt=JSON.parse(raw);
    const steps=spatial.getByRole('combobox',{name:'操作步骤 / Operation step'});
    assert.equal(await steps.locator('option').count(),3);
    await steps.selectOption('0');const initial=await pixels(spatial);await steps.selectOption('2');
    assert.notEqual(await pixels(spatial),initial);assert.equal(await spatial.locator('.rcmg-result').textContent(),raw);
    item.spatial=receipt.output.summary;
    await page.screenshot({path:resolve(output,'spatial-update-stages.png'),fullPage:true});
  });
}
