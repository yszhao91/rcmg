//! 数据结构后端统一选择策略。

mod engine;
mod model;

pub use engine::{select_structure_backend, select_structure_plan};
pub use model::{
    StructureBackendAssessment, StructureBackendDelivery, StructureBackendState,
    StructurePlanStage, StructurePolicyDecision, StructureSelectionContext,
    StructureSelectionError, StructureSelectionPlan, StructureSelectionPolicy,
    StructureSelectionResult,
};
