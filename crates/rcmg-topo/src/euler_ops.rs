//! 派生直边拓扑的有界原子编辑；精确曲面/pcurve建模仍由BRepTopology负责。
mod commit;
mod create;
mod delete;
pub(crate) mod incidence;
mod types;
pub use types::{BRepEditMap, BRepEditReport, BRepOperationError};
#[cfg(test)]
mod tests;
