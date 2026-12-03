# rcmg-simd：固定宽度运算与平台回退

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

当前公开类型是 F32x4、F64x2、I32x4、U32x4。x86/x86_64 使用原 SSE 指令路径；其它目标包括 WASM 使用标量回退，保持同一调用面。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 四路单精度 | `F32x4` 的构造、算术、dot、sqrt/rsqrt、mul_add/fmadd、分量读取和数组转换。 | [源码](src/f32x4.rs) |
| 双路双精度 | `F64x2` 提供对应双精度运算；实际舍入由选中的指令/标量分支决定。 | [源码](src/f64x2.rs) |
| 整数向量 | `I32x4`、`U32x4` 提供固定宽整数运算，具体支持的方法以类型实现为准。 | [源码](src/i32x4.rs) |
| 非 x86 路径 | 条件编译保留同类型的标量存储和运算；标量数学辅助使用 libm。 | [源码](src/scalar_math.rs) |

## 适用边界

- 当前没有公开 F32x8，也不宣称已实现独立 AVX2、NEON 或 wasm simd128 后端；旧目录中的对应类型/文件规划不能用作调用签名。
- mul_add/fmadd 命名不保证所有目标都执行硬件融合乘加或跨平台逐位一致；须查看具体 target_feature 分支。
- 固定宽类型操作不等于任意大向量/矩阵自动批处理。旧“所有操作单指令”和无实测的 4～8 倍性能结论不作为发布合同。

## Rust、FFI 与 Web

Rust：crate 为 no_std，实际依赖 libm。Web：可通过标量回退参与原矩阵/几何计算，不代表浏览器 SIMD 指令验收。FFI：没有独立 SIMD JS 对象，宿主消费上层算法接口。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[类型导出](src/lib.rs)、[浮点运算测试](src/tests_f32.rs)、[平方根测试](src/tests_sqrt.rs)、[依赖](Cargo.toml)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。
