//! 旋转最小化标架驱动的实体扫掠。
//!
//! 路径标架由 `rcmg-curve` 唯一提供，本模块只负责 CAD 扫掠参数、网格构造和管道便利
//! 接口。

mod build;
mod joined;
mod model;
mod pipe;
pub(crate) use joined::normalized;
pub use joined::{JoinedSweepError, sweep_polyline_region};

pub use build::sweep;
pub use model::{SweepError, SweepParams, SweepResult};
pub use pipe::pipe_sweep;

#[cfg(test)]
#[path = "sweep/tests.rs"]
mod tests;
