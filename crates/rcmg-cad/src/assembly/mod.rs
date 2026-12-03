//! 装配建模系统
//!
//! 提供专业级装配建模能力，对标 SolidWorks/CATIA/NX：
//! - 装配体数据结构（层级结构、零件实例）
//! - 配合约束（标准配合、高级配合、机械配合）
//! - 装配求解器（刚体变换求解、配合约束满足）
//! - 装配特征（装配孔、装配阵列、装配切除）
//! - 装配工具（干涉检查、间隙分析、爆炸图、BOM）
//! - 装配配置（多配置管理、设计表、变体）
//!
//! # 架构设计
//!
//! ```text
//! Assembly System
//! ├── Core Data Structures (核心数据结构)
//! │   ├── Assembly (装配体)
//! │   ├── ComponentInstance (零件实例)
//! │   ├── AssemblyTree (装配树)
//! │   └── PartReference (零件引用)
//! │
//! ├── Mate Constraints (配合约束)
//! │   ├── Standard Mates (标准配合)
//! │   │   ├── Coincident (重合)
//! │   │   ├── Concentric (同轴)
//! │   │   ├── Distance (距离)
//! │   │   ├── Parallel (平行)
//! │   │   ├── Perpendicular (垂直)
//! │   │   ├── Tangent (相切)
//! │   │   ├── Angle (角度)
//! │   │   └── Lock (锁定)
//! │   │
//! │   ├── Advanced Mates (高级配合)
//! │   │   ├── Symmetric (对称)
//! │   │   ├── Width (宽度)
//! │   │   ├── Path (路径)
//! │   │   ├── LinearCoupler (线性耦合)
//! │   │   ├── Limit (限制)
//! │   │   ├── Profile Center (轮廓中心)
//! │   │   └── Belt/Chain (皮带/链条)
//! │   │
//! │   └── Mechanical Mates (机械配合)
//! │       ├── Gear (齿轮)
//! │       ├── Cam (凸轮)
//! │       ├── Hinge (铰链)
//! │       ├── Slider (滑块)
//! │       ├── Screw (螺旋)
//! │       ├── Universal Joint (万向节)
//! │       └── Rack Pinion (齿条齿轮)
//! │
//! ├── Assembly Solver (装配求解器)
//! │   ├── Rigid Body Solver (刚体求解器)
//! │   ├── Mate Jacobian (配合雅可比)
//! │   ├── DOF Analysis (自由度分析)
//! │   ├── Solve Strategy (求解策略)
//! │   └── Drag Solver (拖拽求解)
//! │
//! ├── Assembly Features (装配特征)
//! │   ├── Assembly Hole (装配孔)
//! │   ├── Assembly Pattern (装配阵列)
//! │   ├── Assembly Cut (装配切除)
//! │   ├── Weld (焊接)
//! │   └── Assembly Mirror (装配镜像)
//! │
//! ├── Assembly Tools (装配工具)
//! │   ├── Interference Checker (干涉检查)
//! │   ├── Clearance Analysis (间隙分析)
//! │   ├── Exploded View (爆炸图)
//! │   ├── Bill of Materials (物料清单)
//! │   ├── Mass Properties (质量属性)
//! │   └── Motion Study (运动研究)
//! │
//! └── Configuration System (配置系统)
//!     ├── Configuration (配置)
//!     ├── Design Table (设计表)
//!     ├── Display State (显示状态)
//!     └── Variant Management (变体管理)
//! ```
//!
//! # 使用示例
//!
//! 以下代码用于说明由宿主零件库提供标识后的装配流程：
//!
//! ```text
//! use rcmg_cad::assembly::*;
//!
//! // 创建装配体
//! let mut assembly = Assembly::new("机械臂装配体");
//!
//! // 添加零件实例
//! let base = assembly.add_component("底座", base_part)?;
//! let arm1 = assembly.add_component("臂1", arm_part)?;
//! let arm2 = assembly.add_component("臂2", arm_part)?;
//!
//! // 固定底座
//! assembly.fix_component(base)?;
//!
//! // 添加配合约束
//! assembly.add_mate(MateConstraint::concentric(
//!     MateEntity::cylindrical_face(arm1, face_id_1),
//!     MateEntity::cylindrical_face(base, face_id_2),
//!     Alignment::Aligned,
//! ))?;
//!
//! assembly.add_mate(MateConstraint::distance(
//!     MateEntity::planar_face(arm2, face_id_3),
//!     MateEntity::planar_face(arm1, face_id_4),
//!     100.0, // 距离 100mm
//!     Alignment::Aligned,
//! ))?;
//!
//! // 求解装配体
//! let result = assembly.solve()?;
//!
//! // 获取零件位姿
//! let arm1_transform = assembly.get_component_transform(arm1)?;
//!
//! // 干涉检查
//! let interferences = assembly.check_interference()?;
//!
//! // 保存装配体
//! assembly.save("机械臂.rcmg")?;
//! ```

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod component;
pub mod configuration;
pub mod document;
pub mod features;
pub mod geometry_transform;
pub mod mate;
pub mod occurrence;
pub mod analysis;
pub mod bom;
pub mod mate_entity;
pub mod mechanism;
pub mod reference_support;
pub mod serialization;
pub mod sequence;
pub mod solver;
pub mod tools;
pub mod tree;

pub use component::{ComponentId, ComponentInstance, ComponentState, DisplayMode, DisplayState};
pub use bom::{
    BOMDelimitedFormat, BOMDiagnostic, BOMDiagnosticCode, BOMExportOptions, BOMItem,
    BOMOccurrence, BOMOccurrenceSet, BOMOptions, BOMPartSource, BOMPropertyRollup, BOMStructure,
    BillOfMaterials,
};
pub use configuration::{
    Configuration, ConfigurationId, DesignTable, DisplayStateConfig, ParameterValue, Variant,
    VariantManager,
};
pub use document::{
    Assembly, AssemblyId, AssemblySequenceDocumentError, PartFormat, PartId, PartReference,
};
pub use features::{
    AssemblyCut, AssemblyFeature, AssemblyHole, AssemblyMirror, AssemblyPattern, WeldFeature,
};
pub use mate::{
    AdvancedMate, AdvancedRelationKind, Alignment, CamType, LimitType, MateConstraint, MateId,
    MateLockTarget, MateReferenceError, MateReferenceState, MateStatus, MateType,
    TangentContactMode, TangentGeometryClass, TangentPairSupport, advanced_mate_support,
    advanced_reference_roles, evaluate_mate_scalar_relation,
    MechanicalGeometryClass, MechanicalMate, MechanicalMateSupport, MechanicalReferenceRole,
    MechanicalRelationKind, StandardMate, mate_reference_support, mechanical_mate_support,
    mechanical_reference_roles, tangent_pair_support,
};
pub use mate_entity::{EdgeType, EntityType, FaceType, GeometryData, MateEntity, MateEntityGeometry};
pub use occurrence::{
    AssemblyOccurrence, AssemblyOccurrenceDag, OccurrenceDagCommitError,
    OccurrenceDagCommand, OccurrenceDagCommandBatchError,
    OccurrenceDagCommandBatchReport, OccurrenceDagCommitReport, OccurrenceDagError, OccurrenceDagStatistics,
    OccurrenceDagTransaction, OccurrencePath, OccurrenceTarget,
    OccurrenceTreeProjectionError,
    OccurrenceValidationEntity, OccurrenceValidationIssue,
    OccurrenceValidationIssueKind, OccurrenceValidationReport,
    apply_occurrence_dag_commands,
};
pub use reference_support::{
    ReferenceGeometryClass, ReferenceRole, ReferenceSupport, reference_support,
};
pub use sequence::{
    AssemblyScheduleEntry, AssemblySequence, AssemblySequenceDiagnostic,
    AssemblySequenceDiagnosticCode, AssemblySequenceDirection, AssemblySequenceId,
    AssemblySequenceSchedule, AssemblySequenceScheduleError, AssemblySequenceSeverity,
    AssemblySequenceValidation, AssemblyStep, AssemblyStepId, AssemblyStepKind,
};
pub use mechanism::{
    CamProfile, ComponentPose, ContactCondition, ContactKind, CoordinateKind, DynamicFrame,
    DynamicLoad, DynamicSimulation, DynamicSimulator, Driver,
    EffortLimits, GeneralizedCoordinate, GeneralizedForceProjection, GeneralizedForceTerm,
    GearMesh, Joint,
    JointFrame, JointKind, MechanismError,
    JointClosureResidual, MechanismEvaluation, MechanismSolver, MechanismSystem, MotionLaw, MotionState,
    ProfilePoint, TableExtrapolation, TableInterpolation, TimeSample, Transmission,
    TransmissionKind, evaluate_motion_law,
    RigidPose, ServoEvaluation, ServoGains, ServoStateSample, ServoTelemetryReport,
    ServoTelemetrySample, SpatialWrench, TransmissionResidual, analyze_generalized_servo,
    evaluate_generalized_servo, motion_law_boundaries, project_spatial_wrench,
    NativeJointRelationKind, native_joint_reference_roles, native_joint_reference_support,
    MechanismEventEffect, MechanismEventId, MechanismEventSchedule,
    MechanismEventScheduleError, MechanismEventSourceKind, MechanismScheduledEvent,
    build_mechanism_event_schedule, mechanism_integration_boundaries,
};
pub use geometry_transform::transform_geometry_data;
pub use solver::{
    AssemblySolver, DOFAnalysis, DOFStatus, MateJacobian, RigidBodySolver, SolverResult,
    SolverParams, SolverStrategy, SolverToleranceReport,
};
pub use analysis::{
    ClearanceAnalysis, ClearanceAnalysisOptions, ClearanceReport, ClearanceResult,
    ExplodeDirection, ExplodeStep, ExplodedView, ExplodedViewOptions, ExplodedViewReport,
    AssemblyAnalysisMeshOptions, Interference, InterferenceAnalysisOptions, InterferenceChecker,
    InterferenceReport, InterferenceType, MassProperties, MassPropertiesDiagnostic,
    MassPropertiesDiagnosticCode, MassPropertiesOptions, MassPropertiesReport,
    analyze_mass_properties, part_reference_from_exact_topology,
};
pub use tree::{AssemblyNode, AssemblyTree, TreePath};

/// 装配系统错误类型
#[derive(Debug, Clone)]
pub enum AssemblyError {
    /// 组件不存在
    ComponentNotFound(ComponentId),
    /// 配合约束不存在
    MateNotFound(MateId),
    /// 零件引用无效
    InvalidPartReference(PartId),
    /// 配合实体无效
    InvalidMateEntity(alloc::string::String),
    /// 求解失败
    SolveFailed(alloc::string::String),
    /// 过约束
    OverConstrained(alloc::string::String),
    /// 欠约束
    UnderConstrained(alloc::string::String),
    /// 循环依赖
    CircularDependency(alloc::string::String),
    /// 干涉冲突
    InterferenceDetected(alloc::vec::Vec<Interference>),
    /// 配置错误
    ConfigurationError(alloc::string::String),
    /// 序列化错误
    SerializationError(alloc::string::String),
    /// 不支持的操作
    UnsupportedOperation(alloc::string::String),
    /// IO 错误
    IoError(alloc::string::String),
    /// 其他错误
    Other(alloc::string::String),
}

impl core::fmt::Display for AssemblyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AssemblyError::ComponentNotFound(id) => write!(f, "组件不存在: {:?}", id),
            AssemblyError::MateNotFound(id) => write!(f, "配合约束不存在: {:?}", id),
            AssemblyError::InvalidPartReference(id) => write!(f, "零件引用无效: {:?}", id),
            AssemblyError::InvalidMateEntity(msg) => write!(f, "配合实体无效: {}", msg),
            AssemblyError::SolveFailed(msg) => write!(f, "求解失败: {}", msg),
            AssemblyError::OverConstrained(msg) => write!(f, "过约束: {}", msg),
            AssemblyError::UnderConstrained(msg) => write!(f, "欠约束: {}", msg),
            AssemblyError::CircularDependency(msg) => write!(f, "循环依赖: {}", msg),
            AssemblyError::InterferenceDetected(interferences) => {
                write!(f, "检测到 {} 处干涉", interferences.len())
            }
            AssemblyError::ConfigurationError(msg) => write!(f, "配置错误: {}", msg),
            AssemblyError::SerializationError(msg) => write!(f, "序列化错误: {}", msg),
            AssemblyError::UnsupportedOperation(msg) => write!(f, "不支持的操作: {}", msg),
            AssemblyError::IoError(msg) => write!(f, "IO 错误: {}", msg),
            AssemblyError::Other(msg) => write!(f, "其他错误: {}", msg),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for AssemblyError {}

/// 装配系统结果类型
pub type AssemblyResult<T> = Result<T, AssemblyError>;
