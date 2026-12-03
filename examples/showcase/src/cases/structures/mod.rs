//! 基础结构示例：仅装配输入、原方法与可见回执。
mod arena;
mod connectivity;
mod dependency;
mod dynamic;
mod input;
mod numeric;
mod schedule;
pub use arena::arena;
pub use connectivity::{disjoint, rollback};
pub use dependency::dependency;
pub use dynamic::dynamic;
pub use numeric::{interval, sparse};
pub use schedule::schedule;
