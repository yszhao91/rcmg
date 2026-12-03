//! 专业装配配合领域门面。

mod advanced;
mod advanced_support;
mod common;
mod mechanical;
mod mechanical_support;
mod model;
mod reference;
mod standard;
mod tangent;
mod types;

pub use advanced::AdvancedMate;
pub use advanced_support::{
    AdvancedRelationKind, advanced_mate_support, advanced_reference_roles,
};
pub use common::{Alignment, CamType, LimitType, MateStatus};
pub use mechanical::MechanicalMate;
pub use mechanical_support::{
    MechanicalGeometryClass, MechanicalMateSupport, MechanicalReferenceRole,
    MechanicalRelationKind, mechanical_mate_support, mechanical_reference_roles,
    mate_reference_support,
};
pub use model::{MateConstraint, MateId, MateLockTarget, MateReferenceState};
pub use reference::{MateReferenceError, evaluate_mate_scalar_relation};
pub use standard::StandardMate;
pub use tangent::{
    TangentContactMode, TangentGeometryClass, TangentPairSupport, tangent_pair_support,
};
pub use types::MateType;

use super::MateEntity;

#[cfg(test)]
#[path = "mate/tests.rs"]
mod tests;
