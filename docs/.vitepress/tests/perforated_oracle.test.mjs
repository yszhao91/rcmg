import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {rectangularMaterialArea} from '../../../examples/showcase/perforated-oracle.mjs';
import {randomInput} from '../components/random_inputs.mjs';
const catalog=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
test('复杂24孔构件四操作独立面积、尺度变化与输入结构保持',async()=>{
 const entry=catalog.examples.find(e=>e.id==='showcase-polygon-material');
 const expected={union:909,intersection:179,difference:685,xor:730};
 for(const scenario of entry.input_scenarios.filter(s=>s.id.startsWith('perforated-'))){
  const input=entry.runtime.presets[scenario.preset];assert.equal(rectangularMaterialArea(input),expected[input.operation]);
  const scale=1.25,translated=structuredClone(input);
  for(const key of ['subject','clip'])translated[key]=input[key].map(r=>r.map(([x,y])=>[x*scale+4,y*scale-7]));
  assert.ok(Math.abs(rectangularMaterialArea(translated)-expected[input.operation]*scale**2)<1e-8);
  const generated=await randomInput('polygon-material',42,input,true);
  assert.equal(generated.subject.length,25);assert.equal(generated.clip.length,4);
  assert.notDeepEqual(generated.subject,input.subject);
  assert.deepEqual(generated,await randomInput('polygon-material',42,input,true));
  assert.ok(rectangularMaterialArea(generated)>0);
 }
});
