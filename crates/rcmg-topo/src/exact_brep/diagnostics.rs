//! 基础BRep健康查询的唯一Owner；CAD和Xor直接消费原模型与API。
mod model;
pub use model::*;
mod kinds;
pub use kinds::{curve_kind, surface_kind};
mod query;
pub use query::diagnose_exact_brep;

#[cfg(test)]
mod tests;
