//! GPU 计算入口、资源描述与 CPU 批处理。
//!
//! `wgpu-backend` 启用真实的 `wgpu_impl::WgpuDevice`（wgpu 0.19），
//! 提供设备、缓冲区读写、WGSL 与计算提交。构造阻塞等待，读回包含
//! `device.poll(Maintain::Wait)`，不能据此宣称浏览器异步运行已就绪。
//! `cuda`、`cann` 未实现设备，创建/内存/提交/同步均明确返回不可用。
//! 自动选择尚未接通 CUDA/CANN 检测，仅可尝试已启用的真实 WGPU 后端。
//! `buffer` / `compute` 的描述记录不自动提交；`batch_ops::batch_matmul_cpu`
//! 在 CPU 执行。具体设备运行、读回正确性和性能须分别验收。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

#[cfg(not(feature = "std"))]
extern crate alloc;

/// 缓冲区管理
pub mod buffer;

/// 计算调度
pub mod compute;

/// GPU 计算内核
pub mod kernels;

/// 批量计算操作
pub mod batch_ops;

/// WGPU 后端实现
#[cfg(feature = "wgpu-backend")]
pub mod wgpu_impl;

mod backend;
pub use backend::GpuBackend;
#[cfg(feature = "std")]
pub use backend::auto_select_backend;

/// 尚未实现设备的CANN边界；操作明确返回不可用。
pub mod cann;
/// 尚未实现设备的CUDA边界；操作明确返回不可用。
pub mod cuda;
