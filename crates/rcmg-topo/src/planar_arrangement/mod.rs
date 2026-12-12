//! 通用参数曲线 DCEL 平面排列。
//!
//! 本模块只依赖曲线能力和稳定来源 ID，不包含草图、CAD 特征或 UI 语义。

mod build;
mod chains;
mod components;
mod connections;
pub use connections::{
    PlanarConnectionError, PlanarConnectionPolicy, PlanarLineInput, ToleranceConnections,
};
mod diagnostic;
mod faces;
mod geometry;
#[cfg(test)]
mod hit_admission_tests;
mod incremental;
#[cfg(test)]
mod incremental_endpoint_tests;
mod intersections;
mod location;
#[cfg(test)]
mod query_fixture;
mod query_receipt;
#[cfg(test)]
use query_fixture::query_fixture_report;
pub use query_receipt::{PlanarPairRelation, PlanarQueryError, PlanarQueryReceipt};
mod owners;
mod parametric;
pub use owners::{PlanarFaceOwnerError, label_planar_face_owners};
mod sources;
mod types;
pub use sources::{PlanarAtomSources, PlanarSourceSpan, PlanarSourceSpanRef};
mod validation;

pub use build::{
    PlanarRegionBoundary, PlanarRegionBoundaryError, build_planar_arrangement,
    planar_region_boundaries,
};
pub use chains::{
    PlanarOpenChainError, PlanarRegionChains, order_planar_open_chains,
    planar_region_separator_chains,
};
pub use diagnostic::{PlanarDiagnostic, PlanarDiagnosticCode, PlanarDiagnosticSeverity};
pub use incremental::{PlanarArrangementCache, PlanarCurveChange, PlanarIncrementalReport};
pub use location::{PlanarPointLocation, locate_planar_point};
pub use types::{
    PlanarArrangement, PlanarArrangementCurve, PlanarArrangementOptions, PlanarBounds2D,
    PlanarCurveInput, PlanarCurveIntersection, PlanarCurveProjection, PlanarCycle, PlanarFace,
    PlanarHalfEdge, PlanarNode,
};
pub use validation::{
    PlanarValidationIssue, PlanarValidationIssueKind, PlanarValidationReport,
    validate_planar_arrangement,
};

#[cfg(test)]
mod overlap_tests;
