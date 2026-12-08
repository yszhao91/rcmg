// 展开真实目录与筛选，不强制点击隐藏项。
export async function openDirectory(page) {
  await page.waitForFunction(()=>document.querySelector('.rcmg-example-sidebar input')?.disabled===false);
  const directory=page.locator('.rcmg-mobile-directory');
  if(await directory.getAttribute('open')===null)await directory.locator(':scope > summary').click();
}
export async function openFilters(page) {
  await openDirectory(page);
  const filters=page.locator('.rcmg-filter-options');
  if(await filters.getAttribute('open')===null)await filters.locator(':scope > summary').click();
}
export async function selectExample(page,id) {
  await openDirectory(page);
  const button=page.locator(`[data-select-example="${id}"]`);
  if(!await button.count())throw new Error(`Example excluded by active filters: ${id}`);
  for(const group of await button.locator('xpath=ancestor::details').all()) {
    if(await group.getAttribute('open')===null)await group.locator(':scope > summary').click();
  }
  await button.click();
}

export async function choosePreset(lab,name){
 await lab.getByLabel('示例预设 / Preset',{exact:true}).selectOption(typeof name==='number'?{index:name}:name);
}
export async function presetOptions(lab){return lab.getByLabel('示例预设 / Preset',{exact:true}).locator('option').evaluateAll(items=>items.map(item=>item.value));}
