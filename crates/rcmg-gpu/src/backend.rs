//! 后端元数据与真实设备选择；不将配置模板当成硬件。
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

/// 尝试创建已启用的真实 WGPU 后端，否则返回无可用后端错误。
/// CUDA/CANN 检测尚未接通；此入口不是已经实现的硬件优选策略。
#[cfg(feature = "std")]
pub fn auto_select_backend() -> Result<Box<dyn GpuBackend>, &'static str> {
    #[cfg(feature = "wgpu-backend")]
    {
        if let Ok(device) = crate::wgpu_impl::WgpuDevice::new() {
            return Ok(Box::new(device));
        }
    }

    Err("No GPU backend available")
}
