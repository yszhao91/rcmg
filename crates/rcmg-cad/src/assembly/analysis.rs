//! 装配干涉、间隙和可视化分析。

mod clearance;
mod component_mesh;
mod exploded;
mod exact_mesh;
mod interference;
mod mass_properties;
mod mesh_io;
mod model;
mod parametric_mesh;

pub use clearance::{
    ClearanceAnalysis, ClearanceAnalysisOptions, ClearanceReport, ClearanceResult,
};
pub use component_mesh::AssemblyAnalysisMeshOptions;
pub use exploded::{ExplodeDirection, ExplodedViewOptions, ExplodedViewReport};
pub use exact_mesh::part_reference_from_exact_topology;
pub use interference::{
    Interference, InterferenceAnalysisOptions, InterferenceChecker, InterferenceReport,
    InterferenceType,
};
pub use mass_properties::{
    MassPropertiesDiagnostic, MassPropertiesDiagnosticCode, MassPropertiesOptions,
    MassPropertiesReport, analyze_mass_properties,
};
pub use model::{ExplodeStep, ExplodedView, MassProperties};

#[cfg(test)]
mod tests;
