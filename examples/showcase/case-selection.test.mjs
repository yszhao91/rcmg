// 对照实际Rust分派，保全部原生覆盖；正式FFI有独立真实WASM测试，不误投CLI。
import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {selectShowcaseCases} from './case-selection.mjs';
const catalog=JSON.parse(await readFile(new URL('../../docs/examples/catalog.json',import.meta.url),'utf8'));
const routing=await readFile(new URL('./src/cases/routing.rs',import.meta.url),'utf8');
test('全部已配置showcase与真实Rust分派一一对应，无漏测/误投FFI',()=>{
 const actual=selectShowcaseCases(catalog.examples).map(e=>e.runtime.case_id);
 const expected=[...routing.matchAll(/^\s*"([a-z0-9-]+)"\s*=>/gm)].map(m=>m[1]);
 assert.equal(new Set(actual).size,actual.length);assert.deepEqual(new Set(actual),new Set(expected));
 assert.ok(catalog.examples.some(e=>e.runtime?.kind==='ffi'));
 assert.ok(!actual.includes('planar-boolean-api'));
});
test('正式FFI/未知显式选择和空原生集合不能以零案例通过',()=>{
 assert.throws(()=>selectShowcaseCases(catalog.examples,'planar-boolean-api'),/known --case/);
 assert.throws(()=>selectShowcaseCases(catalog.examples,'not-a-case'),/known --case/);
 assert.throws(()=>selectShowcaseCases(catalog.examples.filter(e=>e.runtime?.kind==='ffi')),/No case/);
 assert.equal(selectShowcaseCases(catalog.examples,'polygon-material').length,1);
});
