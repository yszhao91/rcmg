import test from 'node:test';
import assert from 'node:assert/strict';
import {selectCases} from '../../../examples/showcase/case-selection.mjs';
test('未知、空白或重复案例身份不能以零测试通过',()=>{
 const entries=[{runtime:{case_id:'a'}},{runtime:{case_id:'b'}}];const before=structuredClone(entries);
 assert.throws(()=>selectCases([]));
 assert.deepEqual(selectCases(entries,'a'),[entries[0]]);assert.deepEqual(selectCases(entries),entries);
 for(const id of ['missing',''])assert.throws(()=>selectCases(entries,id));
 assert.throws(()=>selectCases([...entries,entries[0]],'a'));assert.deepEqual(entries,before);
});
