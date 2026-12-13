import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {randomInput} from '../components/random_inputs.mjs';
test('复合壳体生成输入保留指定加工情景、绝对容差及可重放性',async()=>{
  const c=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
  const entry=c.examples.find(e=>e.runtime?.case_id==='boolean-housing');
  for(const template of Object.values(entry.runtime.presets))for(const seed of [0,7,42,4294967295]){
    const value=await randomInput('boolean-housing',seed,template,true);
    assert.deepEqual(value,await randomInput('boolean-housing',seed,template,true));
    for(const key of ['rows','columns','side_ports','finish','geometric_tolerance_m'])assert.equal(value[key],template[key]);
    assert.ok(value.scale>=.6&&value.scale<=1.6&&value.wall_m>=.18&&value.wall_m<=.28&&value.radius_m>=.1&&value.radius_m<=.18);
    assert.notDeepEqual(value,template);assert.ok(value!==template);
  }
});
