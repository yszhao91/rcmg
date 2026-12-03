//! 公开几何约束的真实求解消费者；使用原求解器与原诊断，不能用残差展示冒充求解。
mod arcs;
mod circles;
mod curves;
mod draw;
mod fixture;
mod lines;
mod points;
mod runner;
mod systems;
pub use runner::run;
pub use systems::run as system;
