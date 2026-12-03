//! 精确 `BRepTopology` 的结构化专业验证。

mod model;
mod roots;
mod shell;
mod solid;
mod types;
mod validate;

pub use roots::{
    ExactBRepRootError, ExactBRepRootOwnership, ExactBRepRootPolicy, ExactBRepRootStats,
    infer_exact_brep_roots, infer_exact_brep_roots_with_policy, validate_exact_brep_roots,
    validate_exact_brep_roots_with_policy,
};
pub use types::{
    ExactBRepValidationIssue, ExactBRepValidationIssueKind, ExactBRepValidationOptions,
    ExactBRepValidationReport, ExactShellAnalysis, ExactTopologyEntity, ExactValidationSeverity,
};
pub use validate::validate_exact_brep;

#[cfg(test)]
mod tests;
