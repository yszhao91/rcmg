//! 配置感知、层级可追溯的专业物料清单。

mod collector;
mod export;
mod model;
mod occurrence;
#[cfg(test)]
mod tests;

pub use model::{
    BOMDiagnostic, BOMDiagnosticCode, BOMItem, BOMOccurrence, BOMOccurrenceSet, BOMOptions,
    BOMPartSource, BOMPropertyRollup, BOMStructure, BillOfMaterials,
};
pub use export::{BOMDelimitedFormat, BOMExportOptions};
