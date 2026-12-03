//! GPU 计算抽象层
//!
//! 提供跨平台 GPU 计算能力，支持多种后端：
//! - **CUDA**（优先，NVIDIA GPU）
//! - **CANN**（华为昇腾 NPU/GPU）
//! - **WGPU**（跨平台回退，Vulkan/Metal/DX12/WebGPU）
//!
//! # 后端选择策略
//!
//! 1. 检测 NVIDIA GPU → 使用 CUDA
//! 2. 检测华为昇腾 → 使用 CANN
//! 3. 其他情况 → 使用 WGPU
//!
//! # 功能
//!
//! - 缓冲区管理（设备内存分配、主机-设备传输）
//! - 计算着色器调度（内核启动、工作组配置）
//! - 同步原语（事件、栅栏、流）
//! - 批处理优化（批量矩阵乘法、向量运算）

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

/// CUDA 后端（NVIDIA GPU）
pub mod cuda;

/// CANN 后端（华为昇腾）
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

/// 自动选择最佳 GPU 后端
///
/// # 选择策略
///
/// 1. 检测 NVIDIA GPU → CUDA
/// 2. 检测华为昇腾 → CANN
/// 3. 其他 → WGPU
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
