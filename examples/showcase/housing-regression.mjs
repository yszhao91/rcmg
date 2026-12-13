// 冻结原CI首错输入，随机语料扩展不能让这份回归悄悄消失。非通用SDK入口。
import {readFile} from 'node:fs/promises';
import {spawnSync} from 'node:child_process';
import {resolve} from 'node:path';
import assert from 'node:assert/strict';
import {assertHousing} from './housing-oracle.mjs';
import {compareHousingOutputs} from './housing-mesh-oracle.mjs';
export async function housingRegressions(api,nativeCli){
 const records=[];
 for(const name of ['housing_floor_linux_wasm.json','housing_surface_order_linux_wasm.json']){
 const fixture=JSON.parse(await readFile(new URL('./tests/fixtures/'+name,import.meta.url),'utf8'));
 const record={id:name,input:fixture.input,original_public:fixture.source_public};
 const native=spawnSync(resolve(nativeCli),['boolean-housing',JSON.stringify(record.input)],{encoding:'utf8',maxBuffer:16*1024*1024,timeout:60000});
 assert.equal(native.status,0,native.stderr||String(native.error||''));
 const actual=JSON.parse(api.runExample('boolean-housing',JSON.stringify(record.input))),expected=JSON.parse(native.stdout);
 try{
  assertHousing(actual,record.input);assertHousing(expected,record.input);
  record.comparison=compareHousingOutputs(actual,expected,record.input,'frozen housing regression');
 }catch(error){error.receipt={...record,native_output:expected,wasm_output:actual};throw error;}
 records.push(record);
 }
 return records;
}
