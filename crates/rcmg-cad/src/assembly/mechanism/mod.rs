//! 装配机构学内核。
//!
//! 本模块把运动副、传动、驱动、接触和动力载荷从几何配合中分离。

mod model;
mod control;
mod control_analysis;
mod constraint_manifold;
mod kinematics;
mod motion_api;
mod spatial_math;
mod spatial_load;
mod differential;
mod dynamics;
mod nonlinear;
mod scalar_equations;
mod solver;
mod time_law;
mod reference_support;
mod transmission_reference;
mod joint_reference;
mod event_schedule;
mod residual_report;

pub use model::{
    CamProfile, ComponentMassProperties, ContactCondition, ContactKind, CoordinateKind,
    DynamicLoad, Driver, ComponentPose, GeneralizedCoordinate, GearMesh, Joint, JointFrame,
    JointKind, MechanismSystem,
    MotionLaw, ProfilePoint, TableExtrapolation, TableInterpolation, TimeSample, Transmission, TransmissionKind,
    RigidPose,
};
pub use kinematics::ComponentMotionJacobian;
pub use control::{
    EffortLimits, ServoEvaluation, ServoGains, evaluate_generalized_servo,
};
pub use control_analysis::{
    ServoStateSample, ServoTelemetryReport, ServoTelemetrySample, analyze_generalized_servo,
};
pub use spatial_load::{
    GeneralizedForceProjection, GeneralizedForceTerm, SpatialWrench, project_spatial_wrench,
};
pub use dynamics::{
    DynamicContactDiagnostics, DynamicContactHistory, DynamicContactHistorySample,
    DynamicContactImpulse, DynamicContactReaction, DynamicFrame, DynamicIntegrationOptions,
    DynamicMassModel, DynamicSimulation, DynamicSimulator,
};
pub use solver::{JointClosureResidual, MechanismError, MechanismEvaluation, MechanismSolver, TransmissionResidual};
pub use residual_report::{
    MechanismConstraintReport, MechanismResidualBlock, MechanismResidualClass,
    MechanismResidualUnit,
};
pub use time_law::{MotionState, evaluate_motion_law, motion_law_boundaries};
pub use event_schedule::{
    MechanismEventEffect, MechanismEventId, MechanismEventSchedule,
    MechanismEventScheduleError, MechanismEventSourceKind, MechanismScheduledEvent,
    build_mechanism_event_schedule, mechanism_integration_boundaries,
};
pub use reference_support::{
    NativeJointRelationKind, native_joint_reference_roles, native_joint_reference_support,
};
pub use transmission_reference::{
    TransmissionReferenceCapture, TransmissionReferenceParameter,
    capture_transmission_reference,
};
pub use joint_reference::{JointCoordinateCapture, capture_joint_coordinates};
