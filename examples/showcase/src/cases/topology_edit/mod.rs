//! 独立Euler示例共用作者夹具/显示投影，各入口只调用Topo真实操作。
mod author;
mod display;
mod execute;
pub(crate) use display::describe_boundary;
pub use execute::run;
