//! 布尔诊断开关；阶段计时复用Core唯一实现，保留既有环境与输出协议。

pub(crate) use rcmg_core::diagnostics::{data, stage, timing_enabled};

/// 返回是否启用了仅供诊断使用的布尔流水线跟踪。
#[cfg(feature = "std")]
pub(crate) fn enabled() -> bool {
    std::env::var_os("RCMG_TRACE_BOOLEAN").is_some()
}

/// `no_std` 构建不读取进程环境，也不产生诊断输出。
#[cfg(not(feature = "std"))]
pub(crate) const fn enabled() -> bool {
    false
}
