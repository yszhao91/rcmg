//! CANN 后端实现（华为昇腾）
//!
//! 提供 CANN（Compute Architecture for Neural Networks）后端的接口定义。
//! 实际的 CANN 集成需要昇腾 CANN SDK 和华为昇腾硬件。

#[cfg(not(feature = "std"))]
use alloc::string::{String, ToString};
#[cfg(feature = "std")]
use std::string::{String, ToString};

use super::GpuBackend;

/// CANN 设备信息
#[derive(Debug, Clone)]
pub struct CannDeviceInfo {
    /// 设备 ID
    pub device_id: i32,
    /// 设备名称
    pub name: String,
    /// 计算能力版本
    pub compute_capability: (u32, u32),
    /// 全局内存大小（字节）
    pub global_memory: usize,
    /// AI Core 数量
    pub ai_core_count: u32,
    /// 最大工作组大小
    pub max_work_group_size: u32,
}

impl Default for CannDeviceInfo {
    fn default() -> Self {
        Self {
            device_id: -1,
            name: "CANN backend unavailable".to_string(),
            compute_capability: (0, 0),
            global_memory: 0,
            ai_core_count: 0,
            max_work_group_size: 0,
        }
    }
}

/// CANN 后端
#[derive(Default)]
pub struct CannBackend {
    device_info: CannDeviceInfo,
}

const UNAVAILABLE: &str = "gpu.cann.unavailable";

impl CannBackend {
    /// 尚未实现硬件后端，明确返回不可用；没有设备初始化副作用。
    pub fn new() -> Result<Self, &'static str> {
        Err(UNAVAILABLE)
    }
    /// 默认值是未初始化描述，字段不代表探测到的硬件。
    pub fn device_info(&self) -> &CannDeviceInfo {
        &self.device_info
    }
    /// 未分配设备内存，返回不可用。
    pub fn malloc(&self, _size: usize) -> Result<CannBuffer, &'static str> {
        Err(UNAVAILABLE)
    }
    /// 未获得设备句柄，返回不可用。
    pub fn free(&self, _buffer: CannBuffer) -> Result<(), &'static str> {
        Err(UNAVAILABLE)
    }
    /// 不执行复制，也不确认完成。
    pub fn memcpy_h2d(&self, _dst: &CannBuffer, _src: &[u8]) -> Result<(), &'static str> {
        Err(UNAVAILABLE)
    }
    /// 不修改主机目标切片，不确认设备读回。
    pub fn memcpy_d2h(&self, _dst: &mut [u8], _src: &CannBuffer) -> Result<(), &'static str> {
        Err(UNAVAILABLE)
    }
    /// 当前无设备算子；输入输出均不修改。
    pub fn launch_operator(
        &self,
        _operator: &str,
        _inputs: &[&CannBuffer],
        _outputs: &[&CannBuffer],
    ) -> Result<(), &'static str> {
        Err(UNAVAILABLE)
    }

    /// 没有设备工作可同步，返回不可用。
    pub fn synchronize(&self) -> Result<(), &'static str> {
        Err(UNAVAILABLE)
    }
}

impl GpuBackend for CannBackend {
    fn name(&self) -> &str {
        "CANN"
    }

    fn device_name(&self) -> &str {
        &self.device_info.name
    }

    fn compute_capability(&self) -> (u32, u32) {
        self.device_info.compute_capability
    }

    fn global_memory_size(&self) -> usize {
        self.device_info.global_memory
    }
}

/// CANN 设备缓冲区
pub struct CannBuffer {
    ptr: usize, // 在实际实现中，这是 void*
    size: usize,
}

impl CannBuffer {
    /// 获取缓冲区大小
    pub fn size(&self) -> usize {
        self.size
    }

    /// 获取设备指针（未实现设备）
    pub fn ptr(&self) -> usize {
        self.ptr
    }
}

/// CANN 算子配置
#[derive(Debug, Clone)]
pub struct CannOperatorConfig {
    /// 算子名称
    pub name: String,
    /// 输入张量数量
    pub input_count: usize,
    /// 输出张量数量
    pub output_count: usize,
}

impl CannOperatorConfig {
    /// 创建算子配置
    pub fn new(name: &str, input_count: usize, output_count: usize) -> Self {
        Self {
            name: name.to_string(),
            input_count,
            output_count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cann_backend_creation() {
        let backend = CannBackend::default();
        assert_eq!(backend.name(), "CANN");
        assert_eq!(backend.compute_capability(), (0, 0));
    }

    #[test]
    fn test_cann_device_info() {
        let backend = CannBackend::default();
        let info = backend.device_info();
        assert_eq!(info.device_id, -1);
        assert_eq!(info.global_memory, 0);
        assert_eq!(info.ai_core_count, 0);
    }

    #[test]
    fn test_cann_malloc() {
        let backend = CannBackend::default();
        assert!(backend.malloc(2048).is_err());
    }

    #[test]
    fn test_cann_operator_config() {
        let config = CannOperatorConfig::new("MatMul", 2, 1);
        assert_eq!(config.name, "MatMul");
        assert_eq!(config.input_count, 2);
        assert_eq!(config.output_count, 1);
    }

    #[test]
    fn test_cann_synchronize() {
        let backend = CannBackend::default();
        assert_eq!(backend.synchronize(), Err(UNAVAILABLE));
    }

    #[test]
    fn unavailable_copy_and_submission_never_modify_destination_or_acknowledge() {
        let backend = CannBackend::default();
        // 显式无效句柄负控，未分配设备资源。
        let buffer = CannBuffer { ptr: 0, size: 4 };
        let mut dst = [0xa5; 4];
        assert_eq!(backend.memcpy_h2d(&buffer, &[1, 2, 3, 4]), Err(UNAVAILABLE));
        assert_eq!(backend.memcpy_d2h(&mut dst, &buffer), Err(UNAVAILABLE));
        assert_eq!(dst, [0xa5; 4]);
        assert_eq!(
            backend.launch_operator("MatMul", &[&buffer], &[&buffer]),
            Err(UNAVAILABLE)
        );
        assert_eq!(backend.free(buffer), Err(UNAVAILABLE));
    }
}
