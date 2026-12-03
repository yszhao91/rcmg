//! 通用标准件目录与装配接口语义。

mod catalog;
mod geometry;
mod types;

pub use catalog::StandardPartCatalog;
pub use geometry::{
    MaterializedStandardPart, StandardPartGeometryError, StandardPartGeometryFactory,
    StandardPartRepresentationKind,
};
pub use types::{
    CatalogSource, ConnectionInterface, InterfaceKind, StandardPartCategory,
    StandardPartDefinition, StandardPartEnvelope,
};
