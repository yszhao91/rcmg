// 显式只验受影响入口时，未知或重复身份不能以零案例通过。
export function selectCases(entries,caseId){
 if(!entries.length)throw new Error('No case entries to verify');
 if(caseId===undefined)return entries;
 if(typeof caseId!=='string'||!caseId.length)throw new Error('Expected a nonempty --case id');
 const selected=entries.filter(e=>e.runtime?.case_id===caseId);
 if(selected.length!==1)throw new Error(`Expected one known --case, got ${selected.length}: ${caseId}`);
 return selected;
}
// 正式FFI与showcase都可有runtime/presets；只有此分派能进入Rust showcase CLI。
export function selectShowcaseCases(entries,caseId){
 return selectCases(entries.filter(entry=>entry.runtime?.kind==='showcase'),caseId);
}
