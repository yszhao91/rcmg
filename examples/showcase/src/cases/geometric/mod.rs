//! 公开几何约束的真实求解消费者；使用原求解器与原诊断，不能用残差展示冒充求解。
mod arcs;
pub(super) mod chord;
mod circles;
mod curve_options;
mod curve_pair;
mod curve_splines;
mod curves;
mod derivative_diagnostics;
pub(super) mod dimensions;
#[cfg(test)]
mod distance_tests;
mod draw;
mod draw_curve_probe;
mod fixture;
mod length_fixture;
mod lines;
mod points;
mod runner;
pub(super) mod shape;
mod systems;
pub use runner::run;
pub use systems::run as system;
