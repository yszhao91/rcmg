//! 普通欧氏二维点集Delaunay的唯一Owner；不替代Mesh原子PSLG/CDT。
//! 长度m，原身份u64；判号由固定Spade后端承担，不以容差焊接输入。
mod build;
mod cohort;
#[cfg(test)]
mod contract_tests;
mod edit;
mod edit_types;
mod hints;
mod model;
mod prepare;
mod queries;
mod snapshot;
mod types;
pub mod voronoi;
pub use edit_types::{DelaunayEditMode, DelaunayEditReport};
pub use model::Delaunay2;
use model::{Backend, Site};
pub use queries::DelaunaySiteView;
pub use types::*;
