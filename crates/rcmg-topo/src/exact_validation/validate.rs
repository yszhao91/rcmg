use super::types::push;
use super::{
    ExactBRepValidationIssueKind as Kind, ExactBRepValidationOptions as Options,
    ExactBRepValidationReport as Report, ExactTopologyEntity as Entity,
    ExactValidationSeverity as Severity,
};
use crate::BRepTopology;

/// 对精确 B-Rep 执行引用、环、p-curve、壳体和实体完整验证。
pub fn validate_exact_brep(topology: &BRepTopology, options: Options) -> Report {
    let mut report = Report::default();
    if !options.parameter_tolerance.is_finite() || options.parameter_tolerance < 0.0 {
        push(
            &mut report,
            Severity::Error,
            Entity::Model,
            Kind::InvalidOptions,
        );
        return report;
    }
    super::model::validate_model(topology, options, &mut report);
    super::shell::validate_shells(topology, options, &mut report);
    super::solid::validate_solids(topology, options, &mut report);
    report
}
