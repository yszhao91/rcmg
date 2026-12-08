// 独立示例与输入情形都从唯一目录读取，不复制预设输入或新增算法计数。
const safe=/^[a-z0-9][a-z0-9_-]*$/;
export function examplePath(entry,scenario){
 if(!safe.test(entry.id)||(scenario&&!safe.test(scenario.id)))throw new Error('Invalid example route');
 return `/examples/${entry.id}${scenario?'/'+scenario.id:''}.html`;
}
export function scenarios(entry){return entry.input_scenarios||[];}
export function scenarioTitle(entry,scenario){return scenario?`${entry.title}：${scenario.preset.split(' / ')[0]}`:entry.title;}
export function legacyExample(catalog,hash){
 const id=hash.replace(/^#/,'');return catalog.examples.find(entry=>entry.id===id||entry.visual_url?.split('#')[1]===id);
}
export function validateRoutes(catalog){
 const paths=new Set();
 for(const entry of catalog.examples){
  const presetNames=Object.keys(entry.runtime?.presets||{});
  if(presetNames.length>1&&(scenarios(entry).length!==presetNames.length||new Set(scenarios(entry).map(s=>s.preset)).size!==presetNames.length))throw new Error(`Every preset needs an independent scenario: ${entry.id}`);
  for(const scenario of [undefined,...scenarios(entry)]){
   const path=examplePath(entry,scenario);if(paths.has(path))throw new Error(`Duplicate route: ${path}`);paths.add(path);
   if(scenario&&!Object.hasOwn(entry.runtime?.presets||{},scenario.preset))throw new Error(`Missing scenario preset: ${entry.id}/${scenario.id}`);
  }
 }
 return paths;
}
