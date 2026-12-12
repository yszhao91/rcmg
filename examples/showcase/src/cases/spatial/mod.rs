//! 空间示例只调用原索引；输入投影、查询顺序与显示均与内核实现分离。
mod bounds;
mod discrete;
mod input;
mod points;
pub use bounds::run as bounds;
pub use discrete::{events, interval, morton, sweep};
pub(super) use input::box_lines;
pub use points::run as points;
