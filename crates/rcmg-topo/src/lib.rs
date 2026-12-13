//! 拓扑结构
//!
//! 提供 B-Rep（边界表示）拓扑：
//! - 拓扑元素（Vertex、Edge、Face、Shell、Solid、Compound）
//! - 拓扑关系（邻接、包含、边界）
//! - 欧拉操作（MEV、MEF、KEV、KEF）
//! - 拓扑验证（流形检查、方向一致性）

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

mod brep;
mod derived_measurement;
pub mod polygon;
mod set_operation;
pub use set_operation::BooleanOp;
mod brep_picking;
mod classify;
mod compound;
mod edge_erase;
mod edge_projection;
mod edge_split;
pub use edge_erase::*;
mod twin_walk;
pub use twin_walk::{TwinWalkError, net_twin_walk};
mod euler_ops;
pub use euler_ops::{BRepEditMap, BRepEditReport, BRepOperationError};
mod exact_brep;
pub use exact_brep::diagnostics;
mod exact_compaction;
#[cfg(test)]
mod exact_compaction_tests;
pub mod exact_edit;
pub mod exact_validation;
mod face_boundary_anchor;
mod face_components;
pub use face_components::{
    BRepFaceComponent, BRepFaceComponentError, partition_brep_face_incidence,
};
mod face_outer_join;
pub use face_outer_join::{
    BRepBoundaryOccurrence, OuterBoundaryJoinError, join_brep_face_outer_boundaries,
    join_brep_outer_edge_uses, splice_brep_selected_face_boundaries,
};
mod face_split;
mod face_split_open;
pub mod pcurve;
pub mod pcurve_domain;
pub mod planar_arrangement;
mod planar_face_patch;
pub mod planar_merge;
mod planar_regions;
pub use planar_face_patch::{PlanarFacePatch, PlanarFacePatchError};
pub use planar_regions::{
    PlanarBRepRegion, PlanarBRepRegionAssembly, PlanarBRepRegionError, PlanarBRepRegionFrame,
    assemble_planar_brep_regions_in_place, assemble_planar_brep_regions_with_frames_in_place,
    plan_planar_brep_regions_with_frames,
};
pub mod radial_edge;
mod rebuild;
mod shell;
mod solid;
pub mod structure;
pub mod tessellation;
mod validation;

pub use brep::{BRep, Edge, EdgeIndex, Face, FaceIndex, Vertex, VertexIndex};
pub use brep_picking::{
    BRepPickElement, BRepPickError, BRepPickGeometry, BRepPickHit, BRepPickIndex, BRepPickOptions,
    BRepPickSceneIndex, BRepRayPickQuery, BRepVolumePickHit, BRepVolumePickQuery,
    SpatialQueryBudget, SpatialQueryWorkError, SpatialQueryWorkKind,
};
pub use classify::{PointLocation, classify_point};
pub use compound::Compound;
pub use edge_projection::{
    EdgeProjection, EdgeProjectionError, EdgeProjectionLocation, EdgeProjectionOptions,
    project_point_to_brep_edge,
};
pub use edge_split::{
    CertifiedLineSpacing, EdgeSplitBatchError, EdgeSplitBatchResult, EdgeSplitBudget,
    EdgeSplitError, EdgeSplitMapping, EdgeSplitPoint, EdgeSplitRequest, EdgeSplitResult,
    EdgeSplitSpacingPolicy, EdgeSplitVertex, EdgeSplitVertexPoint, ToleranceSpacing,
    split_brep_edge, split_brep_edge_in_place, split_brep_edges, split_brep_edges_with_spacing,
};
pub use exact_brep::{
    BRepEdge, BRepFace, BRepLoop, BRepPCurve, BRepShell, BRepSolid, BRepStatistics, BRepTopology,
    BRepVertex, CurveGeometry, EdgeId, EdgeOrientation, FaceId, FaceOrientation, LoftContinuity,
    LoftEndCondition, LoopId, OrientedEdge, ParametricCurve2D, ShellId, SurfaceGeometry,
    SweepFrame, SweepLaw, VertexId,
};
pub use exact_compaction::{
    ExactBRepEntryView, ExactBRepExtraction, ExactBRepTableCounts, ExactCompactionError,
    ExactCompactionMap, ExactCompactionReport, ExactSolidCompactionError, ExactSolidCompactionMap,
    ExactSolidCompactionReport, compact_exact_brep_from_roots, compact_exact_brep_from_seeds,
    compact_exact_solid_brep, exact_brep_entry_count, exact_brep_seed_closure,
    extract_exact_brep_from_roots, extract_exact_brep_from_seeds,
};
pub use exact_edit::{
    ExactBRepCommand, ExactBRepCommandBatchError, ExactBRepCommandBatchReport,
    ExactBRepCommandError, ExactBRepCommitError, ExactBRepCommitReport, ExactBRepCounts,
    ExactBRepTransaction, apply_exact_brep_commands,
};
pub use exact_validation::{
    ExactBRepValidationIssue, ExactBRepValidationIssueKind, ExactBRepValidationOptions,
    ExactBRepValidationReport, ExactShellAnalysis, ExactTopologyEntity, ExactValidationSeverity,
    validate_exact_brep,
};
pub use face_boundary_anchor::{
    AnchoredBoundaryPoint, FaceBoundaryAnchorError, FaceBoundaryLocation,
    anchor_face_boundary_point, anchor_face_boundary_point_in_place, locate_face_boundary_point,
};
pub use face_split::{
    FaceSplitError, FaceSplitOccurrence, FaceSplitResult, split_brep_face_by_closed_loop,
};
pub use face_split_open::{
    FaceBoundaryJoinError, FaceBoundaryJoinResult, OpenFaceSplitError, OpenFaceSplitResult,
    join_brep_face_boundary_loops_in_place, split_brep_face_by_open_chain,
    split_brep_face_by_open_chain_in_place, split_brep_face_by_periodic_chain,
    split_brep_face_by_periodic_chain_in_place,
};
pub use pcurve::PCurveError;
pub use pcurve_domain::{
    ExactParameterFaceDomain, ExactParameterLoop, OrientedPCurveSegment, PCurveContinuityBudget,
    PCurveDomainError, PCurveDomainOptions, ParameterFaceLocation, ParameterInteriorOverlapError,
    PreparedParameterLoop, TessellatedParameterFace, classify_parameter_loop, surface_u_period,
};
pub use radial_edge::{
    RadialEdge, RadialEdgeClass, RadialEdgeClosure, RadialEdgeId, RadialEdgeTopology,
    RadialEdgeUse, RadialFace, RadialFaceId, RadialLoop, RadialLoopId, RadialLoopRole,
    RadialOrientation, RadialTopologyCommand, RadialTopologyCommandBatchError,
    RadialTopologyCommandBatchReport, RadialTopologyCommitError, RadialTopologyCommitReport,
    RadialTopologyEntity, RadialTopologyError, RadialTopologyStatistics, RadialTopologyTransaction,
    RadialUseId, RadialValidationIssue, RadialValidationIssueKind, RadialValidationReport,
    RadialVertex, RadialVertexId, apply_radial_topology_commands,
};
pub use rebuild::{TopologyBuilder, TopologyMesh, TopologyRebuildError, TopologyValidation};
pub use shell::{Shell, ShellIndex};
pub use solid::{Solid, SolidIndex};
pub use structure::{
    TOPOLOGY_LEAF_STRUCTURE_CATALOG, TOPOLOGY_STRUCTURE_CATALOG, TopologyStructureDescriptor,
};
pub use tessellation::{
    TessellatedBRep, TessellationError, TessellationOptions, TessellationUvPoint,
    analytic_curve_bounds, evaluate_curve, evaluate_sweep_frame, evaluate_sweep_point,
    tessellate_brep, tessellate_brep_with_boundary, tessellate_curve, tessellate_edge,
    tessellate_edge_with_boundary,
};
pub use validation::{RepairSuggestion, TopologyRepairer, TopologyValidator, ValidationError};
