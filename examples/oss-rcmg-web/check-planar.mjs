// 正式生成的Node WASM消费者；这里只构造/核对输入，不实现第二份布尔算法。
import assert from 'node:assert/strict';
import test from 'node:test';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
const api=createRequire(import.meta.url)(process.env.RCMG_NODE_PACKAGE
  ?resolve(process.env.RCMG_NODE_PACKAGE,'rcmg_ffi.js'):'./pkg-node/rcmg_ffi.js');
const a=()=>new Float64Array([0,0,2,0,2,2,0,2]);
const b=()=>new Float64Array([1,1,3,1,3,3,1,3]);
const ends=()=>new Uint32Array([4]);
const close=(x,y,perimeter=16)=>assert.ok(Math.abs(x-y)<=1e-9*perimeter,`${x} vs ${y}`);

test('正式polygonBoolean四操作、TypedArray及所有来源',()=>{
  for(const [op,area] of [[0,7],[1,1],[2,3],[3,6]]){
    const options=new api.PlanarBooleanOptions(1e-9);options.operation=op;
    const input=a(),before=[...input];let r;
    try{
      r=api.polygonBoolean(input,ends(),b(),ends(),options);
      assert.ok(r.coordinates instanceof Float64Array);assert.ok(r.ringEnds instanceof Uint32Array);
      close(r.estimatedAreaM2,area);assert.deepEqual([...input],before);
      assert.equal(r.edgeSourceEnds.length,r.coordinates.length/2);
      assert.equal(r.sourceEdges.length/3,r.sourceParameters.length/2);
      assert.equal(r.edgeSourceEnds.at(-1),r.sourceEdges.length/3);
      const bytes=[r.coordinates,r.ringEnds,r.regionEnds,r.edgeSourceEnds,r.sourceEdges,r.sourceParameters]
        .reduce((sum,array)=>sum+array.byteLength,0);
      assert.equal(r.outputBytes,bytes);assert.ok(r.workUnits>0);
    }finally{r?.free();options.free();}
  }
});

test('24孔复杂构件：改变孔数仍保每孔、面积与原输入来源',()=>{
  for(const count of [1,6,12,24]){
    const holes=[],rings=[];
    for(let i=0;i<count;i++){
      const x=2+(i%6)*5,y=2+Math.floor(i/6)*4;
      holes.push(x,y,x+1,y,x+1,y+1,x,y+1);rings.push(holes.length/2);
    }
    const options=new api.PlanarBooleanOptions(1e-9);let r;
    try{
      r=api.polygonBoolean(new Float64Array([0,0,40,0,40,20,0,20]),ends(),new Float64Array(holes),new Uint32Array(rings),options);
      close(r.estimatedAreaM2,800-count,120+4*count);
      assert.equal(r.ringEnds.length,count+1);assert.deepEqual([...r.regionEnds],[count+1]);
      const sources=r.sourceEdges,cohorts=new Set();
      for(let i=0;i<sources.length;i+=3)if(sources[i]===1)cohorts.add(sources[i+1]);
      assert.equal(cohorts.size,count);
    }finally{r?.free();options.free();}
  }
});

test('同边双来源不任取首项；结果数组独立且释放对象后仍可用',()=>{
  const options=new api.PlanarBooleanOptions(1e-9);options.operation=api.PlanarBooleanOperation.Union;
  const r=api.polygonBoolean(a(),ends(),a(),ends(),options);
  const xy=r.coordinates;xy[0]=1000;
  assert.notEqual(r.coordinates[0],1000);assert.equal(r.sourceEdges.length,24);
  const original=r.coordinates,source=r.sourceEdges;
  r.free();options.free();assert.equal(original.length,8);assert.equal(source.length,24);
  assert.ok([...original].every(Number.isFinite));assert.throws(()=>r.coordinates);
});

test('布局/数值/输入/工作/输出预算拒绝，恢复选项后同一WASM可继续',()=>{
  const options=new api.PlanarBooleanOptions(1e-9);
  const call=()=>api.polygonBoolean(a(),ends(),b(),ends(),options);
  try{
    assert.throws(()=>api.polygonBoolean(a().subarray(0,7),ends(),b(),ends(),options),/layout:/);
    assert.throws(()=>api.polygonBoolean(a(),new Uint32Array([3]),b(),ends(),options),/layout:/);
    options.max_input_vertices=7;assert.throws(call,/budget:/);options.max_input_vertices=8;
    options.max_work=0;assert.throws(call,/BudgetExceeded/);options.max_work=100000;
    options.max_output_bytes=1;assert.throws(call,/budget:/);options.max_output_bytes=100000;
    options.tolerance_m=NaN;assert.throws(call,/InvalidInput/);options.tolerance_m=1e-9;
    const r=call();close(r.estimatedAreaM2,3);r.free();
  }finally{options.free();}
});

test('合法空结果与零字节输出上限；不会把拒绝伪装为空成功',()=>{
  const options=new api.PlanarBooleanOptions(1e-9);options.max_output_bytes=0;let r;
  try{
    r=api.polygonBoolean(a(),ends(),a(),ends(),options);
    assert.equal(r.outputBytes,0);assert.equal(r.coordinates.length,0);assert.equal(r.estimatedAreaM2,0);
    assert.throws(()=>api.polygonBoolean(a(),ends(),b(),ends(),options),/budget:/);
  }finally{r?.free();options.free();}
});

test('JS数值预算不会负数回绕、小数截断或丢失非有限输入',()=>{
  const options=new api.PlanarBooleanOptions(1e-9);
  try{
    for(const field of ['max_input_vertices','max_intermediate_records','max_work','max_output_bytes']){
      const original=options[field];
      for(const invalid of [-1,1.5,NaN,Infinity,4294967296]){
        options[field]=invalid;
        assert.throws(()=>api.polygonBoolean(a(),ends(),b(),ends(),options),/options:/);
      }
      options[field]=original;
    }
    const r=api.polygonBoolean(a(),ends(),b(),ends(),options);close(r.estimatedAreaM2,3);r.free();
  }finally{options.free();}
});
