import assert from 'node:assert/strict';
import test from 'node:test';
import {slotHistory} from '../components/slot_history.mjs';
import {parameterControls} from '../components/input_fields.mjs';
import {readFile} from 'node:fs/promises';
test('保留最近 32 个成功的输入，取消和失败不消费重做，提交新尺寸才换分支',()=>{
  const h=slotHistory();
  for(let i=0;i<40;i++)h.accept(String(i));
  assert.equal(h.current,'39');
  for(let i=38;i>=8;i--)h.accept(String(i),-1);
  assert.ok(!h.undo&&h.redo);
  assert.equal(h.adjacent(1),'9');
  assert.throws(()=>h.accept('15',1));
  assert.equal(h.current,'8');
  h.accept('9',1);h.accept('9');
  assert.ok(h.redo);
  h.accept('42');
  assert.ok(!h.redo);
  assert.equal(h.adjacent(-1),'9');
});
test('原生驱动尺寸无多余角度或求解输入',async()=>{
 const c=JSON.parse(await readFile(new URL('../../examples/catalog.json',import.meta.url),'utf8'));
 for(const key of ['constraint-arc-sagitta-points','constraint-distance-relation-points']){
  const entry=c.examples.find(e=>e.runtime?.case_id===key);
  for(const input of Object.values(entry.runtime.presets)){
   const controls=parameterControls({entry,presets:entry.runtime.presets},input);
   assert.deepEqual(controls.map(c=>c.key).sort(),Object.keys(input).sort());
  }
 }
});
