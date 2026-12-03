//! 保留解析曲面、修剪环和p-curve的唯一精确缝合Owner。
extern crate alloc;
mod copy_state;
mod error;
mod operation;
mod pcurve_migration;
mod seams;
mod shell;
mod source_maps;
mod types;
mod vertex_weld;
pub use error::ExactBRepSewingError;
pub use operation::{sew_brep_faces, sew_brep_faces_with_boundary};
pub use seams::{BRepSewingEdgeCorrespondence, BRepSewingSeams};
pub use source_maps::{BRepSewingEdgeMap, BRepSewingInputMap};
pub use types::*;

#[cfg(test)]
mod strict_tests;
