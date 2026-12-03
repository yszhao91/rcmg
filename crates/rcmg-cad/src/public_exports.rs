//! 根级兼容导出。
//!
//! 新代码应从 `crate::api` 进入。本模块不得放置算法实现或新增领域类型。

pub use crate::assembly::{
    AdvancedMate, Alignment, Assembly, AssemblyCut, AssemblyError, AssemblyFeature, AssemblyHole,
    AssemblyId, AssemblyMirror, AssemblyNode, AssemblyPattern, AssemblyResult, AssemblySolver,
    AssemblyTree, BOMItem, BOMStructure, BillOfMaterials, CamType, ClearanceAnalysis,
    ClearanceAnalysisOptions, ClearanceReport, ClearanceResult, ComponentId, ComponentInstance,
    ComponentState, Configuration, ConfigurationId, DOFAnalysis, DOFStatus, DesignTable,
    DisplayMode, DisplayState, DisplayStateConfig, EdgeType, EntityType, ExplodeDirection,
    ExplodeStep, ExplodedView, ExplodedViewOptions, ExplodedViewReport, FaceType, Interference,
    InterferenceAnalysisOptions, InterferenceChecker, InterferenceReport, InterferenceType,
    LimitType, MassProperties, MassPropertiesDiagnostic, MassPropertiesDiagnosticCode,
    MassPropertiesOptions, MassPropertiesReport, MateConstraint, MateEntity, MateId, MateStatus,
    MateType, MechanicalMate, PartFormat, PartId, PartReference, SolverResult, SolverStrategy,
    StandardMate, TreePath, Variant, VariantManager, WeldFeature, analyze_mass_properties,
};
pub use crate::chamfer::{ChamferMode, ChamferParams, chamfer_edge, chamfer_edges};
pub use crate::direct_edit::{
    DirectEditFace, DirectEditResult, delete_mesh_faces, move_mesh_faces, offset_mesh_faces,
};
pub use crate::draft::{DraftDirection, DraftError, DraftParams, DraftType, draft_vertices};
pub use crate::exact::*;
pub use crate::exact_uniform_scale::{ExactUniformScaleError, scale_brep_uniform};
pub use crate::exchange::{
    EmbeddedLengthUnit, ExactExchangeDiagnostic, ExactExchangeError, ExactExchangeFormat,
    ExactExchangeProvenance, ExactExchangeSeverity, ExactExchangeStage, ExactImportOptions,
    ExactImportResult, ExactImportStats, ExactSourceRef, detect_exact_format, import_exact,
};
pub use crate::features::{
    ExtrudeError, ExtrudeResult, Profile, RevolveError, RevolveParams, extrude, extrude_volume,
    profile_area, profile_bounding_box, profile_perimeter, revolve, try_extrude, try_revolve,
};
pub use crate::features_parametric::{ExtrudeFeature, ParametricValue, RevolveFeature};
pub use crate::features_parametric_extended::{
    ChamferFeature, FilletFeature, LoftFeature, SweepFeature,
};
pub use crate::fillet::{FilletError, FilletParams, FilletType, fillet_edge, fillet_polygon};
pub use crate::hole::{
    ExactHoleCutter, HoleCutter, HoleCutterKind, HoleCutterParams, build_exact_hole_cutter,
    build_hole_cutter,
};
pub use crate::iges::{IgesEntity, IgesFile};
pub use crate::loft::{LoftError, LoftParams, LoftResult, loft, skin_surfaces};
pub use crate::mesh_blend::{
    MeshBlendEdge, MeshBlendError, MeshBlendParams, MeshBlendProfile, MeshBlendResult,
    MeshBlendSemanticFace, blend_mesh_edges,
};
pub use crate::mesh_draft::draft_selected_vertices;
pub use crate::mesh_exchange::*;
pub use crate::mesh_instance::{MeshInstanceResult, MeshInstanceTransform, instance_mesh};
pub use crate::mesh_split::{MeshSplitResult, SplitMeshPart, split_mesh_by_plane};
pub use crate::mirror::{mirror_axis, mirror_plane, mirror_point, mirror_xy, mirror_xz, mirror_yz};
pub use crate::obj::{ObjFace, ObjFile};
pub use crate::parametric::{
    Document, DocumentId, Expression, ExpressionError, Feature, FeatureError, FeatureId,
    FeatureNode, FeatureState, FeatureTree, Parameter, ParameterId, ParameterTable, ParameterValue,
};
pub use crate::rib::{RibParams, RibSide, RibSolid, build_rib};
pub use crate::serialization::{
    DocumentSchema, FileFormat, SerializationError, XorFormat, XorReader, XorWriter,
};
pub use crate::shell::{ShellError, ShellParams, ShellResult, shell, shell_solid};
pub use crate::step::{StepEntity, StepFile};
pub use crate::stl::{StlFile, StlTriangle};
pub use crate::sweep::{SweepError, SweepParams, SweepResult, pipe_sweep, sweep};
pub use rcmg_surface::{
    BoundarySurfaceConstraint, BoundarySurfaceDefinition, BoundarySurfaceOptions,
    SurfaceContinuityLevel, build_boundary_surface,
};
