# 认证圆内谓词后端

Geometry是RCMG二维圆内判号的唯一公共Owner。`incircle_sign`保留原有限输入、degree4指数门禁、
无损2幂归一化、精确符号与显式错误合同；普通过滤与不确定情形的自适应计算采用
[GeoRust robust 1.2.0](https://docs.rs/robust/1.2.0/robust/fn.incircle.html)，固定为私有Rust依赖，
不暴露其类型，不在Xor或JavaScript复制另一套谓词。该包也已被现有Spade后端使用。

`src/certified_predicates/incircle.rs`中的过滤运算次序/误差公式参照该版本源码。
Copyright 2017 The Spade Developers; Copyright 2020 The GeoRust Project Developers.
MIT OR Apache-2.0；原许可全文保存在`licenses/robust/`，随Rust/npm源码与许可材料分发。

算法依据：[Shewchuk, Adaptive Precision Floating-Point Arithmetic and Fast Robust Geometric
Predicates, 1997](https://www.cs.cmu.edu/~quake/robust.html)。
不以容差判共圆、不降低f64为f32，也不把可靠符号当成精确代数坐标。
`used_exact_path`仍表示普通过滤未获资格后进入自适应展开路径；估计值只作诊断。
原Scalar一般展开式及其它几何构造保持各自Owner；本节点删除旧圆内Laplace生产路径，
不保留两套可切换的公开圆内实现。

**English.** The private, pinned GeoRust robust1.2.0 backend supplies adaptive incircle predicates
inside the existing Geometry owner. Original input/exponent guards, binary64 precision and errors
remain. The fast filter follows that version's arithmetic order and bound; uncertain cases use its
adaptive expansion path. No epsilon cocircularity or second host kernel is introduced. Original
MIT/Apache license texts are included alongside this notice.
