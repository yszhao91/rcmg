//! 平台加速与互操作门面。

/// SIMD 后端。
#[cfg(feature = "platform-simd")]
pub mod simd {
    pub use rcmg_simd::*;
}
/// GPU 后端。
#[cfg(feature = "platform-gpu")]
pub mod gpu {
    pub use rcmg_gpu::*;
}
/// 外部语言接口。
#[cfg(feature = "platform-ffi")]
pub mod ffi {
    pub use rcmg_ffi::*;
}
