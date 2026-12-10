// 全站示例侧栏只投影唯一catalog和既有路由；不维护第二份例子或输入清单。
import {examplePath,scenarios} from '../example_routes.mjs';
import {exampleDirectory} from './example_directory.mjs';
export function localExamplePath(path,base='/'){
 const clean=decodeURI(path.split(/[?#]/)[0]);
 return base!=='/'&&clean.startsWith(base)?'/'+clean.slice(base.length):clean;
}
const text=entry=>`${entry.id} ${entry.title} ${entry.title_en||''} ${entry.description||''} ${entry.modules.join(' ')}`.toLowerCase();
export function exampleNavigation(catalog,{query='',path='/',base='/'}={}){
 const current=localExamplePath(path,base),terms=query.trim().toLowerCase().split(/\s+/).filter(Boolean);
 let activeEntry,activeScenario;
 const rows=catalog.examples.map(entry=>{
  const variants=scenarios(entry);
  if(examplePath(entry)===current)activeEntry=entry;
  for(const variant of variants)if(examplePath(entry,variant)===current){activeEntry=entry;activeScenario=variant;}
  const parentMatch=terms.every(term=>text(entry).includes(term));
  const matching=parentMatch?variants:variants.filter(s=>terms.every(term=>(text(entry)+' '+s.preset.toLowerCase()).includes(term)));
  return {...entry,variants:matching,parentMatch};
 });
 const entries=rows.filter(e=>e.parentMatch||e.variants.length);
 return {groups:exampleDirectory(catalog,entries),total:catalog.examples.length,matched:entries.length,
  activeEntry:activeEntry?.id,activeScenario:activeScenario?.id,activeGroup:activeEntry?.navigation_group,current};
}
