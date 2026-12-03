# rcmg-gpu：GPU 计算入口与后端实际状态

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库同时含真实 WGPU 计算入口、CPU 批处理参考实现和模拟后端。必须按具体入口判断执行位置，不能把后端名称或返回 Ok 当成设备计算已经发生。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| WGPU 设备与提交 | `wgpu_impl::WgpuDevice` 提供设备/队列、WGSL 模块、缓冲区读写和计算提交；由 `wgpu-backend` 启用，依赖 wgpu 0.19。 | [源码](src/wgpu_impl.rs) |
| CPU 批量矩阵乘法 | `batch_ops::batch_matmul_cpu` 返回 `BatchMatmulResult`；实际在 CPU 循环计算。 | [源码](src/batch_ops.rs) |
| 调度与资源描述 | `BufferManager`、`ComputeScheduler`、`ComputePass` 保存描述或命令记录；这些结构自身不等于 GPU 分配或提交。 | [源码](src/compute.rs) |
| 内核源码 | `kernels` 保存计算着色器来源；是否由实际管线调用，需沿设备/绑定/dispatch 链核验。 | [源码](src/kernels.rs) |
| CUDA/CANN | `cuda` 和 `cann` 当前为模拟设备/调用，不能用于证明 NVIDIA/昇腾后端已经实现。 | [源码](src/cuda.rs) |

## 适用边界

- `auto_select_backend` 中 CUDA/CANN 检测尚未接通；只有启用 `wgpu-backend` 后尝试创建真实 WGPU 设备，否则返回错误。不存在已实现的 CUDA→CANN→WGPU 自动硬件路由。
- `wgpu_backend::WgpuBackend` 仍是无 device/queue 的占位类型，与 `wgpu_impl::WgpuDevice` 不同。没有此处旧说明所称的 OpenCL 后端或 `CudaContext`/`DeviceBuffer` API。
- WGPU 构造使用 `pollster::block_on`；读回使用 `device.poll(Maintain::Wait)`。现有同步宿主假设尚不能当成浏览器安全异步接口。
- 设备创建测试采用 `if let Ok(...)`，无设备时可跳过正文；该测试通过不能证明真实 GPU dispatch、读回数值、设备失效或吞吐已验收。

## Rust、FFI 与 Web

Rust：存在上述入口；默认 features 为空。`std`、`wgpu-backend`、`cuda`、`cann` 分别声明，后两者的 feature 不会补出硬件实现。FFI/JS：当前七个 JS 算法接口不调用本 GPU 库。Web：未提供本库真实浏览器 GPU 计算验收；`no_std` 声明不代表 WGPU 依赖闭包无 std。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[后端与选择正文](src/lib.rs)、[CANN 模拟正文](src/cann.rs)、[实际 feature/版本](Cargo.toml)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。
