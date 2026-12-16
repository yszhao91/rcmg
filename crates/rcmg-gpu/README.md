# rcmg-gpu：GPU 计算入口与后端实际状态

更新：2026-12-12。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库提供真实WGPU计算入口、CPU批处理参考及尚未实现设备的CUDA/CANN边界。必须按具体入口判断执行位置，不能把后端名称或返回 Ok 当成设备计算已经发生。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| WGPU 设备与提交 | `wgpu_impl::WgpuDevice` 提供设备/队列、WGSL 模块、缓冲区读写和计算提交；由 `wgpu-backend` 启用，依赖 wgpu 0.19。 | [源码](src/wgpu_impl.rs) |
| CPU 批量矩阵乘法 | `batch_ops::batch_matmul_cpu` 返回 `BatchMatmulResult`；实际在 CPU 循环计算。 | [源码](src/batch_ops.rs) |
| 调度与资源描述 | `BufferManager`、`ComputeScheduler`、`ComputePass` 保存描述或命令记录；这些结构自身不等于 GPU 分配或提交。 | [源码](src/compute.rs) |
| 内核源码 | `kernels` 保存计算着色器来源；是否由实际管线调用，需沿设备/绑定/dispatch 链核验。 | [源码](src/kernels.rs) |
| CUDA/CANN | `new`及分配/复制/提交/同步明确返回`gpu.cuda.unavailable`或`gpu.cann.unavailable`；默认描述不代表检测到设备。 | [源码](src/cuda.rs) |

## 适用边界

- `auto_select_backend` 中 CUDA/CANN 检测尚未接通；只有启用 `wgpu-backend` 后尝试创建真实 WGPU 设备，否则返回错误。不存在已实现的 CUDA→CANN→WGPU 自动硬件路由。
- 无device/queue且无消费者的`wgpu_backend::WgpuBackend`已退役，真实入口仍为`wgpu_impl::WgpuDevice`。不存在OpenCL、CudaContext或DeviceBuffer实现。
- WGPU 构造使用 `pollster::block_on`；读回使用 `device.poll(Maintain::Wait)`。现有同步宿主假设尚不能当成浏览器安全异步接口。
- 设备创建测试采用 `if let Ok(...)`，无设备时可跳过正文；该测试通过不能证明真实 GPU dispatch、读回数值、设备失效或吞吐已验收。

## Rust、FFI 与 Web

Rust：存在上述入口；默认 features 为空。`std`、`wgpu-backend`、`cuda`、`cann` 分别声明，后两者的 feature 不会补出硬件实现。FFI/JS：当前七个 JS 算法接口不调用本 GPU 库。Web：未提供本库真实浏览器 GPU 计算验收；`no_std` 声明不代表 WGPU 依赖闭包无 std。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[后端与选择正文](src/backend.rs)、[CANN不可用边界](src/cann.rs)、[实际 feature/版本](Cargo.toml)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。


## 首版错误语义 / First-release error semantics

CUDA/CANN默认值是未初始化描述：device_id=-1、容量/计算能力为0，名称明确不可用。
它不探测硬件、分配设备资源或确认工作完成。所有设备操作返回上述稳定错误码；
读回失败保持原目标切片不变。`Default`不再调用会失败的构造并unwrap。

`CudaKernelConfig::new_1d/new_2d`改为Result，零block尺寸返回
`gpu.cuda.block_size.zero`；原1000/256及1920×1080/16×16解析结果保持。
这只是维度描述，设备上限/可执行性须由实际设备验证；零工作量可作为空描述保留。

```rust
use rcmg_gpu::cuda::{CudaBackend, CudaKernelConfig};
assert_eq!(CudaBackend::new().err(), Some("gpu.cuda.unavailable"));
let config = CudaKernelConfig::new_1d(1000, 256)?;
assert_eq!(config.grid_dim, (4, 1, 1));
# Ok::<(), &'static str>(())
```

*CUDA/CANN device operations explicitly fail as unavailable; their default descriptors
are not discovered hardware. Failed reads leave the destination unchanged. Checked CUDA
launch descriptions reject zero block extents, without claiming device admissibility.
The empty duplicate WGPU facade has been removed; the real WGPU device remains the
execution entry. This repair does not implement CUDA/CANN or certify browser GPU execution.*

## 矢量裁剪 WGSL

`kernels::VECTOR_TILE_WGSL` 是无设备依赖的 WGSL 函数。宿主声明只读存储数组 `clip_words: array<u32>`，上传同版本 rcmg-algo 的 `VectorClipTile::words()` 小端数据。单页调用 `vector_tile_covers(uv)`，拼接页使用 `vector_tile_covers_at(page, uv)`，page 为已校验的页首字索引，单位 u32。输入 UV 左下闭、右上开，返回 true 表示位于替换域。页首偏移、存储范围和版本一致性由提交方核验，禁止传入未经校验的外部缓冲。

函数不创建队列，不做纹理采样，不执行数据上传。按需在片元阶段丢弃原地表，替换面的生成、混合 LOD 接缝、采样覆盖率和碰撞由各自的调用链验证。
