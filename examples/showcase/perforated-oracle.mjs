// 仅验收矩形构件：独立坐标网格积分，不用于页面结果、裁剪或生产算法。
import assert from 'node:assert/strict';

export function rectangularMaterialArea(input) {
  const boxes = rings => rings.map(ring => {
    assert.equal(ring.length,4,'oracle只接受四顶点轴对齐矩形');
    const xs=[...new Set(ring.map(p=>p[0]))],ys=[...new Set(ring.map(p=>p[1]))];
    assert.equal(xs.length,2);assert.equal(ys.length,2);
    for(let i=0;i<4;i++)assert.ok(ring[i][0]===ring[(i+1)%4][0]||ring[i][1]===ring[(i+1)%4][1]);
    const signed=ring.reduce((s,p,i)=>s+p[0]*ring[(i+1)%4][1]-p[1]*ring[(i+1)%4][0],0);
    assert.notEqual(signed,0);
    return {x:Math.min(...xs),X:Math.max(...xs),y:Math.min(...ys),Y:Math.max(...ys),sign:Math.sign(signed)};
  });
  const a=boxes(input.subject),b=boxes(input.clip),all=[...a,...b];
  const xs=[...new Set(all.flatMap(r=>[r.x,r.X]))].sort((x,y)=>x-y);
  const ys=[...new Set(all.flatMap(r=>[r.y,r.Y]))].sort((x,y)=>x-y);
  const filled=(rs,x,y)=>{
    const hits=rs.filter(r=>x>r.x&&x<r.X&&y>r.y&&y<r.Y);
    if(input.fill_rule==='evenodd')return hits.length%2===1;
    assert.equal(input.fill_rule,'nonzero');return hits.reduce((s,r)=>s+r.sign,0)!==0;
  };
  let area=0;
  for(let i=1;i<xs.length;i++)for(let j=1;j<ys.length;j++){
    const x=(xs[i-1]+xs[i])/2,y=(ys[j-1]+ys[j])/2;
    const A=filled(a,x,y),B=filled(b,x,y);
    const keep={union:A||B,intersection:A&&B,difference:A&&!B,xor:A!==B}[input.operation];
    assert.equal(typeof keep,'boolean');
    if(keep)area+=(xs[i]-xs[i-1])*(ys[j]-ys[j-1]);
  }
  return area;
}

export function assertPerforatedMaterial(output,input) {
  const expected=rectangularMaterialArea(input);
  assert.ok(Math.abs(output.summary.area_m2-expected)<=1e-8*Math.max(1,expected),`材料域面积 ${output.summary.area_m2} != 独立网格积分 ${expected}`);
  assert.equal(output.summary.input_vertices,input.subject.concat(input.clip).reduce((n,r)=>n+r.length,0));
}
