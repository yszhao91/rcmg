//! 谱分解唯一数值 Owner；固定/动态包装共用借入缓冲内核。
mod basis;
mod common;
mod svd;
mod symmetric;
mod types;

pub(crate) use svd::{SvdBuffers, decompose_svd};
pub(crate) use symmetric::decompose_symmetric;
pub use types::{SpectralDiagnostics, SpectralError};
