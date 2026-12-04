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
  if(!await button.count())await page.getByRole('button',{name:'全部实验 / All labs',exact:true}).click();
  for(const group of await button.locator('xpath=ancestor::details').all()) {
    if(await group.getAttribute('open')===null)await group.locator(':scope > summary').click();
  }
  await button.click();
}
