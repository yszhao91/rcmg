//! 按稳定 LoopId 选择性移除曲面内部裁剪。

mod copy;
mod engine;
mod model;

pub use engine::remove_selected_inner_trims;
pub use model::{ExactSelectiveUntrimError, ExactSurfaceInnerTrimSelection};
