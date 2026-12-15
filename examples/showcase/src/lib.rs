//! 原生与网页共用的示例消费者；计算只调用 RCMG 的原公开实现。
mod cases;
mod model;
mod runtime;
mod structure_index;
pub use cases::SlotSketch;
pub use runtime::{capability_catalog, run_example};
pub use structure_index::structure_catalog;
