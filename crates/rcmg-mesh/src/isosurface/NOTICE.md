# 经典 Marching Cubes 表来源

`table.rs` 的 256×16 三角表来自 PyMCubes，固定提交
`649095092a629acdd1d9588d44d589ab7a9cae5b`。
原文件：https://github.com/pmneila/PyMCubes/blob/649095092a629acdd1d9588d44d589ab7a9cae5b/mcubes/src/marchingcubes.cpp

Copyright (c) 2012-2015, P. M. Neila。完整 BSD-3-Clause 许可见
[LICENSE-PyMCubes](LICENSE-PyMCubes)，来源和字节摘要见 [UPSTREAM.json](UPSTREAM.json)。
本次只机械转写数值表；网格合同、滚动边缓存、容量检查和 Rust 调度为 Xor 实现。
二进制发行必须随附该许可。经典表不是 MC33；面鞍点与体内歧义未做拓扑认证，
不能把全 256 索引可处理、共享边一致当成任意标量场的拓扑正确性证明。
