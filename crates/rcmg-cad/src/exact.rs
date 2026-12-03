//! 精确 B-Rep 建模、求交、布尔和拓扑 API 统一出口。

pub use crate::exact_analytic_boolean_pipeline::{
    ExactAnalyticBooleanExecution, ExactAnalyticBooleanPipelineError,
    ExactAnalyticBooleanPipelineOptions, ExactAnalyticBooleanPipelineResult,
    execute_analytic_boolean, execute_analytic_boolean_pipeline,
    execute_analytic_boolean_pipeline_with_cache, execute_analytic_boolean_with_cache,
};
pub use crate::exact_analytic_recognition::{
    AnalyticFaceRole, AnalyticRecognitionError, RecognizedAnalyticFace, RecognizedAnalyticSolid,
    recognize_analytic_solid,
};
pub use crate::exact_analytic_solid::{
    AnalyticPointLocation, AnalyticSolidError, ExactAnalyticSolid,
};
pub use crate::exact_boolean::{
    ExactBooleanBody, ExactBooleanEngine, ExactBooleanError, ExactBooleanOperand,
    ExactBooleanOperation, ExactBooleanRelation, ExactBooleanResult, ExactBounds,
    ExactBoundsRelation,
};
pub use crate::exact_boolean_classification::{
    BooleanFragmentDecision, BooleanNeighborhoodClassifier, BooleanOperandSide,
    OtherSolidNeighborhood, classify_analytic_boolean_fragment, classify_boolean_fragment,
    classify_boolean_fragment_with,
};
pub use crate::exact_boolean_sequence::{
    ExactBooleanSequenceError, ExactBooleanSequenceResult, execute_single_solid_boolean_sequence,
};
pub use crate::exact_brep_merge::{BRepAppendMap, append_brep};
pub use crate::exact_brep_plane_split::{
    ExactBRepPlaneSplitError, ExactBRepPlaneSplitOptions, ExactBRepPlaneSplitResult,
    split_exact_brep_solid_by_plane,
};
pub use crate::exact_conic_intersection::{
    ExactConicIntersectionError, ExactConicKind, ExactPlaneConic, intersect_plane_cone,
};
pub use crate::exact_conic_parameterization::{
    ExactConicParameterError, parameterize_elliptic_conic,
};
pub use crate::exact_convex::{
    ConvexPointLocation, ExactConvexError, ExactConvexFace, ExactConvexHalfspace,
    ExactConvexIntersection, ExactConvexSolid, intersect_convex_solids,
    rebuild_convex_solid_from_halfspaces,
};
pub use crate::exact_convex_boolean::{
    ExactConvexBooleanError, ExactConvexBooleanResult, boolean_convex_sets,
};
pub use crate::exact_convex_brep::{
    ConvexBRepError, ConvexBRepResult, brep_from_convex_solid, convex_solids_from_brep,
};
pub use crate::exact_convex_chamfer_feature::{
    ExactConvexChamferKernel, register_exact_convex_chamfer_kernel,
};
pub use crate::exact_convex_draft_feature::{
    ExactConvexDraftKernel, register_exact_convex_draft_kernel,
};
pub use crate::exact_convex_shell_feature::{
    ExactConvexShellKernel, register_exact_convex_shell_kernel,
};
pub use crate::exact_convex_split::{ExactConvexSplit, ExactConvexSplitError, split_convex_solid};
pub use crate::exact_extrude::{
    ExactExtrudeResult, ExactProfileEdge, ExactProfileLoop, ExactProfileRegion,
    ExtrudedEdgeProvenance, ExtrudedLoopProvenance, ExtrudedRegionProvenance,
    extrude_exact_regions,
};
pub use crate::exact_face_fragment_lineage::{
    BoundaryCutDiagnostics, CertifiedBoundaryReuse, FaceFragmentLineage,
    FaceFragmentLineageError, RoutedFaceIntersectionChain,
};
pub use crate::exact_face_intersection_chain::{
    FaceIntersectionChain, FaceIntersectionChainError, OrientedIntersectionEdge,
    build_face_intersection_chain, extract_operand_face_chains,
};
pub use crate::exact_face_pair_intersection::{
    ExactFacePairIntersection, ExactFacePairIntersectionError, ExactFacePairIntersectionOptions,
    ExactFacePairRelation, ExactTrimmedFaceIntersection, intersect_analytic_face_pair,
};
pub use crate::exact_face_preparation::{
    AnalyticFacePreparationCache, AnalyticFacePreparationStats,
};
pub use crate::exact_face_probe::{
    ExactFaceProbe, FaceProbeError, probe_analytic_face, probe_analytic_face_with_cache,
};
pub use crate::exact_feature_protocol::{
    ExactBlendContinuity, ExactChamferDefinition, ExactChamferMode, ExactDraftDefinition,
    ExactDraftNeutral, ExactFeatureCapabilities, ExactFeatureDefinition, ExactFeatureError,
    ExactFeatureKernel, ExactFeatureKernelResult, ExactFeatureKind, ExactFeatureRegistry,
    ExactFilletCornerMode, ExactFilletDefinition, ExactOffsetJoin, ExactRadiusLaw,
    ExactRadiusStation, ExactShellDefinition, ExactShellPlacement, ExactSubshapeEvolution,
};
pub use crate::exact_fragment_rebuild::{
    FragmentRebuildError, RebuiltBooleanShells, rebuild_boolean_fragment_shells,
};
pub use crate::exact_fragment_selection::{
    ClassifiedBooleanFragment, FragmentClassifierError, FragmentSelectionError,
    classify_analytic_fragments, classify_analytic_solid_fragments, classify_fragments_with,
    classify_fragments_with_cache,
};
pub use crate::exact_intersection::{
    ExactIntersectionError, ExactLine, ExactPlane, LinePlaneIntersection, PlanePlaneIntersection,
    PointPlaneRelation, SegmentPlaneIntersection, intersect_line_plane, intersect_planes,
    intersect_segment_plane,
};
pub use crate::exact_intersection_builder::{
    CoincidentFaceImprintError, ExactAnalyticIntersectionSet, ExactCoincidentFacePair,
    ExactFaceContact, ExactIntersectionBuildError, build_analytic_intersection_set,
};
pub use crate::exact_intersection_arrangement::{
    ExactIntersectionArrangementError, arrange_intersection_graph,
};
pub use crate::exact_intersection_graph::{
    ExactIntersectionEdge, ExactIntersectionGraph, ExactIntersectionNode, IntersectionComponent,
    IntersectionComponentKind, IntersectionEdgeId, IntersectionFaceRef, IntersectionGraphError,
    IntersectionNodeId, IntersectionOperand,
};
pub use crate::exact_intersection_lineage::{
    IntersectionParentEdgeId, IntersectionStrandId,
};
pub use crate::exact_intersection_mapping::MaterializedIntersectionEdge;
pub use crate::exact_intersection_materialize::{
    BoundaryResidualDiagnostic, IntersectionMaterializeError, IntersectionMaterializeOptions,
    MaterializedFaceSplit, OpenChainEndpoint,
    materialize_closed_component_on_face,
    materialize_closed_face_chain, materialize_closed_face_chain_auto,
    materialize_closed_face_chain_on_face, materialize_closed_face_chain_on_face_auto,
};
pub use crate::exact_intersection_open_materialize::{
    MaterializedOpenFaceSplit, materialize_open_chain_on_face, materialize_open_chain_on_face_auto,
    materialize_open_face_chain_on_face, materialize_open_face_chain_on_face_auto,
};
pub use crate::exact_intersection_spline::{
    ExactIntersectionSpline3, ExactIntersectionSplineError,
};
pub use crate::exact_intersection_trim::{
    ExactIntersectionCurve3, ExactIntersectionInterval, ExactIntersectionTrimError,
    ExactIntersectionTrimOptions, trim_intersection_curve,
};
pub use crate::exact_intersection_weld::{
    ExactIntersectionWeldError, WeldedIntersectionEdge, weld_materialized_intersections,
};
pub use crate::exact_loft::{
    ExactLoftConnector, ExactLoftResult, ExactLoftSection, LoftedElement, LoftedProvenance,
    loft_exact_sections,
};
pub use crate::exact_loop_assignment::{
    ExactLoopAssignmentError, plan_closed_chain_inner_loops, plan_closed_chain_inner_loops_on_face,
};
pub use crate::exact_mesh_exchange::{
    ExactMeshExport, ExactMeshExportError, ExactMeshExportFormat, ExactMeshExportOptions,
    export_exact_mesh,
};
pub use crate::exact_open_loop_assignment::{
    plan_open_chain_second_inner_loops, plan_open_chain_second_inner_loops_on_face,
};
pub use crate::exact_operand_intersection_materialize::{
    ExcludedOperandIntersectionEdge, MaterializedOperandFaceChain,
    MaterializedOperandIntersections, OperandIntersectionExclusionReason,
    OperandIntersectionMaterializeError, materialize_operand_intersections,
    materialize_operand_intersections_with_boundary_reuse,
};
pub use crate::exact_orthogonal_transform::{
    ExactOrthogonalTransform, ExactOrthogonalTransformError, transform_brep_orthogonal,
};
pub use crate::exact_planar_brep_builder::{
    ExactPlanarBRepError, ExactPlanarBRepResult, brep_from_planar_faces,
};
pub use crate::exact_planar_curve_trim::{
    ExactPlanarTrimError, ExactTrimInterval, trim_circle_to_convex_loop,
    trim_ellipse_to_convex_loop, trim_line_to_convex_loop,
};
pub use crate::exact_planar_pcurve::{PlanarPCurveError, populate_planar_face_pcurves};
pub use crate::exact_planar_split::{
    ConvexPlanarLoop, PlanarSplitError, PlanarSplitResult, split_convex_planar_loop,
};
pub use crate::exact_plane_reflection::{
    ExactPlaneReflection, ExactPlaneReflectionCapabilities, ExactPlaneReflectionError,
    exact_plane_reflection_capabilities, reflect_brep_exact,
};
pub use crate::exact_prismatic_fillet_feature::{
    ExactPrismaticFilletKernel, register_exact_prismatic_fillet_kernel,
};
pub use crate::exact_quadric_intersection::{
    ExactCircle3, ExactEllipse3, ExactQuadricIntersectionError, PlaneCylinderIntersection,
    PlaneSphereIntersection, SphereSphereIntersection, intersect_plane_cylinder,
    intersect_plane_sphere, intersect_spheres,
};
pub use crate::exact_ray_surface::{
    ExactRay3, ExactRaySurfaceError, ExactRaySurfaceHit, ExactRaySurfaceOptions,
    intersect_ray_analytic_surface,
};
pub use crate::exact_rectangular_pcurve::{
    RectangularPCurveError, populate_rectangular_face_pcurves,
};
pub use crate::exact_revolve::{
    ExactRevolveResult, RevolvedElement, RevolvedProvenance, revolve_exact_regions,
};
pub use crate::exact_rib::{ExactRibError, ExactRibSegment, build_exact_rib_segments};
pub use crate::exact_rigid_transform::{
    ExactRigidTransform, ExactRigidTransformError, transform_brep_rigid, try_transform_brep_rigid,
};
pub use crate::exact_sewing::{
    ExactSewingError, ExactSewingFace, ExactSewnEdge, ExactSewnTopology, sew_exact_faces,
};
pub use crate::exact_shell_classifier::{
    ExactShellClassifierError, ExactShellClassifierOptions, ExactShellPointLocation,
    PreparedAnalyticShell, classify_shell_containment, classify_shell_containment_with_cache,
};
pub use crate::exact_shell_nesting::{
    ExactShellContainment, ExactShellNestingError, ExactSolidAssembly, assemble_nested_shells,
};
pub use crate::exact_shell_region::PreparedAnalyticRegion;
pub use crate::exact_solid_audit::{
    ExactSolidAuditIssue, ExactSolidAuditOptions, ExactSolidAuditReport, audit_exact_solid,
};
pub use crate::exact_similarity_transform::{
    ExactSimilarityTransform, ExactSimilarityTransformError, transform_brep_similarity,
};
pub use crate::exact_standard_feature_kernels::{
    register_standard_exact_feature_kernels, standard_exact_feature_registry,
};
pub use crate::exact_subshape_reference::{
    ExactResolvedSubshape, ExactSubshapeCandidate, ExactSubshapeKind, ExactSubshapeReference,
    ExactSubshapeReferenceError, ExactSubshapeResolution, ExactSubshapeResolveOptions,
    ExactSubshapeSignature, recommended_exact_subshape_tolerance,
};
pub use crate::exact_surface_contact::{
    ExactSurfaceContactError, ExactSurfaceContactOptions, find_analytic_face_contacts,
};
pub use crate::exact_surface_implicit::{
    ExactSurfaceImplicitError, ExactSurfaceImplicitSample, sample_analytic_surface_implicit,
};
pub use crate::exact_surface_intersection_seed::{
    ExactSurfaceIntersectionSeedError, ExactSurfaceIntersectionSeedOptions,
    find_analytic_face_intersection_seeds, trace_all_analytic_face_intersections,
};
pub use crate::exact_surface_intersection_trace::{
    ExactSurfaceIntersectionTraceError, ExactSurfaceIntersectionTraceOptions,
    refine_analytic_surface_intersection_seed, trace_analytic_face_intersection,
};
pub use crate::exact_surface_parameter::{
    ExactAnalyticSurface, ExactSurfaceParameterError, ExactSurfaceParameterFace,
    supports_surface_parameterization, surface_parameter_periods, unwrap_surface_parameters,
};
pub use crate::exact_sweep::{
    ExactSweepResult, SweptElement, SweptProvenance, sweep_exact_regions,
};
pub use crate::exact_topology_document::{
    ExactTopologyCommitReport, ExactTopologyDocument, ExactTopologyDocumentEdit,
    ExactTopologyDocumentError, ExactTopologySnapshot,
};
pub use crate::exact_topology_naming::{
    ExactFeatureMigrationError, ExactLineageRelation, ExactMigrationCompositionError,
    ExactMigrationResolution, ExactNamedSubshape, ExactPersistentSubshapeId, ExactSubshapeLineage,
    ExactSubshapeLocator, ExactTopologyMigration, ExactTopologyMigrationIssue,
    ExactTopologyMigrationIssueKind, ExactTopologyMigrationValidationReport,
    ExactTopologyNameError, ExactTopologyNameTable, ExactTopologySlot,
    migration_from_feature_result,
};
