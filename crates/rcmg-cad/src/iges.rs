//! IGES 文件解析与写出（Initial Graphics Exchange Specification）。

extern crate alloc;

mod access;
mod builder;
mod entity_writer;
mod model;
mod parser;
mod spline_parser;
mod syntax;
mod writer;

pub use crate::iges_brep::{IgesBrepImport, IgesBrepProvenance, IgesSubentityRef};
pub use crate::iges_conic::IgesConicArc;
pub use crate::iges_global::{IgesGlobalSection, IgesLengthUnit};
pub use crate::iges_topology_entities::{
    IgesEdgeEntry, IgesLoopPCurve, IgesLoopUse, IgesOrientedFace, IgesOrientedShell,
};
pub use crate::iges_transform::IgesTransformation;
pub use model::{IgesDirectoryMetadata, IgesEntity, IgesFile};

#[cfg(test)]
mod tests;
