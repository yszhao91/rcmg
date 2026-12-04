# rcmg-tensor：CPU f32 张量与显式形状操作

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

当前 `Tensor` 是持有 `Vec<f32>`、`Shape` 和行主序 `strides` 的 CPU 数据结构，不是泛型 `Tensor<T>`，也没有已接通的 GPU 执行后端。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 创建和索引 | `Tensor::zeros`、`ones`、`from_slice`、`scalar`、`get`、`set`；`Shape = Vec<usize>`。 | [源码](src/lib.rs) |
| 形状操作 | `reshape` 返回持有数据副本的新张量；`transpose` 仅支持二维。 | [源码](src/lib.rs) |
| 逐元素运算 | `add`、`mul` 要求同形；`scale` 乘标量。 | [源码](src/lib.rs) |
| 归约 | `sum`、`mean`、`max`、`min` 接受 `Option<usize>`：None 为全局，Some 为指定轴。 | [源码](src/lib.rs) |
| 矩阵与广播 | `matmul` 仅支持二维矩阵；`broadcast_to` 实际分配并填充目标张量，不是零拷贝视图。 | [源码](src/lib.rs) |

## 适用边界

- `gpu = []` 是空 feature；不会自动选择设备、分配显存或调度 shader。没有当前文档曾暗示的完整 NumPy/GPU 张量后端。
- data/shape/strides 为公开字段，调用方须维持一致性；构造和形状乘积没有统一分配/整数溢出 Result 合同。
- 非法归约轴目前返回标量默认值而非错误；零尺寸、目标维数降低等广播边界不能按完整 NumPy 语义假设。
- reshape/transpose/广播和多数算术返回拥有数据的新对象；不能据方法名宣称视图或零拷贝。

## Rust、FFI 与 Web

Rust：当前 CPU API 已实现，默认 std。Python：rcmg-ffi 的旧 PyTensor 适配仍使用与当前类型不一致的泛型/构造签名，须修正后独立编译验收；其中 NumPy 转换代码包含复制，不能把接线存在当作已经可用。JS/Web：没有 Tensor 的 JS 类导出；空 gpu feature 不能作为 WebGPU 能力证据。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[正文与内置单测](src/lib.rs)、[空 GPU feature](Cargo.toml)、[Python 消费者](../rcmg-ffi/src/python/tensor.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。
