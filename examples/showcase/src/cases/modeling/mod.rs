//! 原直接几何作者的逐笔操作与场景作用域示例；不在演示中实现拓扑算法。
mod input;
pub(super) mod snapshot;
mod strokes;
mod volumes;
pub use strokes::run as lines;
pub use volumes::run as solid;
