//! GPU 计算入口、资源描述与 CPU 批处理。
//!
//! `wgpu-backend` 启用真实的 `wgpu_impl::WgpuDevice`（wgpu 0.19），
//! 提供设备、缓冲区读写、WGSL 与计算提交。构造阻塞等待，读回包含
//! `device.poll(Maintain::Wait)`，不能据此宣称浏览器异步运行已就绪。
//! `cuda`、`cann` 目前为模拟后端；其成功返回不表示执行了设备计算。
//! `wgpu_backend::WgpuBackend` 是另一占位类型，不能替代真实设备入口。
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

/// GPU 后端抽象
pub trait GpuBackend {
    /// 后端名称
    fn name(&self) -> &str;

    /// 设备名称
    fn device_name(&self) -> &str;

    /// 计算能力（CUDA compute capability 或等效）
    fn compute_capability(&self) -> (u32, u32);

    /// 全局内存大小（字节）
    fn global_memory_size(&self) -> usize;
}

/// CUDA 模拟后端；尚未接通 NVIDIA 设备计算。
pub mod cuda;

/// CANN 模拟后端；尚未接通昇腾设备计算。
pub mod cann;

/// WGPU 后端（跨平台回退）
#[cfg(feature = "wgpu")]
pub mod wgpu_backend {
    use super::*;

    /// WGPU 后端实现
    /// 完整实现需要 wgpu::Device 和 wgpu::Queue
    pub struct WgpuBackend {
        // 占位符结构，实际使用时需要添加 device 和 queue 字段
    }

    impl GpuBackend for WgpuBackend {
        fn name(&self) -> &str {
            "WGPU"
        }

        fn device_name(&self) -> &str {
            // WGPU 设备名称需要通过 wgpu::Adapter::get_info() 查询
            // 当前返回占位符，实际使用时需要存储 AdapterInfo
            "Generic GPU"
        }

        fn compute_capability(&self) -> (u32, u32) {
            (1, 0)
        }

        fn global_memory_size(&self) -> usize {
            0
        }
    }
}

/// 尝试创建已启用的真实 WGPU 后端，否则返回无可用后端错误。
/// CUDA/CANN 检测尚未接通；此入口不是已经实现的硬件优选策略。
#[cfg(feature = "std")]
pub fn auto_select_backend() -> Result<Box<dyn GpuBackend>, &'static str> {
    #[cfg(feature = "cuda")]
    {
        // NVIDIA GPU 检测需要调用 CUDA Runtime API
        // 实现方式：调用 cudaGetDeviceCount() 检查设备数量
        // if cuda_available() {
        //     return Ok(Box::new(cuda::CudaBackend::new()?));
        // }
    }

    #[cfg(feature = "cann")]
    {
        // 华为昇腾检测需要调用 CANN Runtime API
        // 实现方式：调用 aclrtGetDeviceCount() 检查设备数量
        // if cann_available() {
        //     return Ok(Box::new(cann::CannBackend::new()?));
        // }
    }

    #[cfg(feature = "wgpu-backend")]
    {
        if let Ok(device) = wgpu_impl::WgpuDevice::new() {
            return Ok(Box::new(device));
        }
    }

    Err("No GPU backend available")
}

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder() {
        // GPU 抽象层测试需要实际的 GPU 设备
        // 当前仅作为占位符，实际测试应在集成测试中进行
    }
}
