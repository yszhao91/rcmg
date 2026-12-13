"""固定seed的独立Fraction判号金值；不导入Rust/robust，不比较两个近似实现。"""
from fractions import Fraction as F
from pathlib import Path
import math
import random
import struct


def determinant(points):
    a,b,c,d=[[F.from_float(float(x)) for x in p] for p in points]
    (ax,ay),(bx,by),(cx,cy)=[[p[0]-d[0],p[1]-d[1]] for p in [a,b,c]]
    return (ax*ax+ay*ay)*(bx*cy-cx*by)+(bx*bx+by*by)*(cx*ay-ax*cy)+(cx*cx+cy*cy)*(ax*by-bx*ay)


def main():
    rng=random.Random(0x52434D473032);cases=[]
    for y in [-1.,math.nextafter(-1.,0.),math.nextafter(-1.,-math.inf),0.,2.]:
        for scale in [2.**-20,1.,2.**20]:
            cases.append([(scale,0.),(0.,scale),(-scale,0.),(0.,y*scale)])
    for _ in range(48):cases.append([(float(rng.randint(-100000,100000)),float(rng.randint(-100000,100000))) for _ in range(4)])
    for _ in range(48):
        origin=math.ldexp(float(rng.randint(-10000,10000)),20)
        step=math.ldexp(1.,rng.randint(-8,8));slope=math.ldexp(float(rng.randint(-4,4)),-3)
        points=[(origin+i*step,origin+slope*i*step) for i in range(4)]
        index=rng.randrange(4);x,y=points[index];points[index]=(x,math.nextafter(y,math.inf if rng.randrange(2) else -math.inf))
        cases.append(points)
    for _ in range(64):
        cases.append([tuple(math.ldexp(float(rng.randint(-(1<<26),1<<26)),rng.randint(-20,20)-26) for _ in range(2)) for _ in range(4)])
    bits=lambda value:struct.unpack('>Q',struct.pack('>d',value))[0]
    rows=['# f64 bits: ax,ay,bx,by,cx,cy,dx,dy; final field exact rational sign. seed0x52434D473032']
    for points in cases:
        value=determinant(points);sign=(value>0)-(value<0)
        rows.append(','.join([*(f'{bits(x):016x}' for point in points for x in point),str(sign)]))
    target=Path(__file__).resolve().parents[1]/'crates/rcmg-geometry/tests/data/incircle_fraction.csv'
    target.parent.mkdir(parents=True,exist_ok=True);target.write_text('\n'.join(rows)+'\n',encoding='utf-8')
    print(f'Wrote {len(cases)} independent exact rational fixtures')


if __name__=='__main__':main()
