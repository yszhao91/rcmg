//! 配合残差块的统一分派与共享几何辅助。

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

use super::{
    Assembly, AssemblyError, AssemblyResult, ComponentId, MateConstraint, MateType,
    advanced_residual_block::evaluate_advanced_residual_block, evaluate_mate_scalar_relation,
    evaluate_standard_residual_block,
    mechanical_residual_block::evaluate_mechanical_residual_block,
};
use crate::assembly::{
    AdvancedMate, AdvancedRelationKind, EdgeType, EntityType, FaceType, GeometryData,
    MechanicalGeometryClass, MechanicalMate, MechanicalMateSupport, MechanicalRelationKind,
    advanced_mate_support, mechanical_mate_support,
};

pub(super) type TransformOverride = Option<(ComponentId, CoordinateSystem)>;

pub(super) fn evaluate_mate_residual_block(
    assembly: &Assembly,
    mate: &MateConstraint,
    transform_override: TransformOverride,
) -> AssemblyResult<Vec<f32>> {
    if !mate.mate_type.validate_entities(&mate.entities) {
        return Err(AssemblyError::InvalidMateEntity(
            "配合实体数量与配合类型不匹配".into(),
        ));
    }
    validate_relation_geometry(assembly, mate)?;
    match &mate.mate_type {
        MateType::Standard(value) => {
            evaluate_standard_residual_block(assembly, mate, value, transform_override)
        }
        MateType::Advanced(value) => {
            evaluate_advanced_residual_block(assembly, mate, value, transform_override)
        }
        MateType::Mechanical(value) => {
            evaluate_mechanical_residual_block(assembly, mate, value, transform_override)
        }
    }
}

fn validate_relation_geometry(assembly: &Assembly, mate: &MateConstraint) -> AssemblyResult<()> {
    let geometries = mate
        .entities
        .iter()
        .map(|entity| {
            classify_geometry(
                entity.entity_type(),
                assembly.get_mate_entity_geometry(entity.component_id(), entity.entity_id()),
            )
        })
        .collect::<Vec<_>>();
    let support = match &mate.mate_type {
        MateType::Advanced(value) => advanced_support(value, &geometries),
        MateType::Mechanical(value) => {
            Some(mechanical_mate_support(mechanical_kind(value), &geometries))
        }
        MateType::Standard(_) => None,
    };
    match support {
        None | Some(MechanicalMateSupport::Supported) => Ok(()),
        Some(value) => Err(AssemblyError::InvalidMateEntity(value.diagnostic())),
    }
}

fn advanced_support(
    value: &AdvancedMate,
    geometries: &[MechanicalGeometryClass],
) -> Option<MechanicalMateSupport> {
    let direct = match value {
        AdvancedMate::Symmetric => Some(AdvancedRelationKind::Symmetric),
        AdvancedMate::Width { .. } => Some(AdvancedRelationKind::Width),
        AdvancedMate::Path { .. } => Some(AdvancedRelationKind::Path),
        AdvancedMate::Limit { .. } => Some(AdvancedRelationKind::Limit),
        AdvancedMate::ProfileCenter => Some(AdvancedRelationKind::ProfileCenter),
        _ => None,
    };
    if let Some(kind) = direct {
        return Some(advanced_mate_support(kind, geometries));
    }
    let mechanical = match value {
        AdvancedMate::LinearCoupler { .. } => MechanicalRelationKind::LinearCoupler,
        AdvancedMate::BeltChain { .. } => MechanicalRelationKind::BeltChain,
        AdvancedMate::CamFollower => MechanicalRelationKind::CamFollower,
        _ => return None,
    };
    Some(mechanical_mate_support(mechanical, geometries))
}

fn mechanical_kind(value: &MechanicalMate) -> MechanicalRelationKind {
    match value {
        MechanicalMate::Gear { .. } => MechanicalRelationKind::Gear,
        MechanicalMate::Cam { .. } => MechanicalRelationKind::Cam,
        MechanicalMate::Hinge { .. } => MechanicalRelationKind::Hinge,
        MechanicalMate::Slider { .. } => MechanicalRelationKind::Slider,
        MechanicalMate::Screw { .. } => MechanicalRelationKind::Screw,
        MechanicalMate::UniversalJoint => MechanicalRelationKind::UniversalJoint,
        MechanicalMate::RackPinion { .. } => MechanicalRelationKind::RackPinion,
    }
}

fn classify_geometry(
    entity_type: &EntityType,
    geometry: Option<&GeometryData>,
) -> MechanicalGeometryClass {
    if let Some(geometry) = geometry {
        return match geometry {
            GeometryData::Cylinder { .. } | GeometryData::Circle { .. } => {
                MechanicalGeometryClass::RotationalProfile
            }
            GeometryData::Cone { .. } | GeometryData::Axis { .. } => MechanicalGeometryClass::Axial,
            GeometryData::Line { .. } => MechanicalGeometryClass::Linear,
            GeometryData::Plane { .. } => MechanicalGeometryClass::Planar,
            GeometryData::Point { .. } => MechanicalGeometryClass::Point,
            GeometryData::Sphere { .. }
            | GeometryData::Torus { .. }
            | GeometryData::SurfaceSample { .. } => MechanicalGeometryClass::Surface,
        };
    }
    match entity_type {
        EntityType::Face(FaceType::Cylindrical) | EntityType::Edge(EdgeType::Circular) => {
            MechanicalGeometryClass::RotationalProfile
        }
        EntityType::Axis | EntityType::Face(FaceType::Conical) => MechanicalGeometryClass::Axial,
        EntityType::Edge(EdgeType::Linear) | EntityType::Direction(_) => {
            MechanicalGeometryClass::Linear
        }
        EntityType::Plane | EntityType::Face(FaceType::Planar) => MechanicalGeometryClass::Planar,
        EntityType::Vertex | EntityType::Point(_) => MechanicalGeometryClass::Point,
        EntityType::CoordinateSystem => MechanicalGeometryClass::Frame,
        EntityType::Face(
            FaceType::Spherical | FaceType::Toroidal | FaceType::BSpline | FaceType::NURBS,
        ) => MechanicalGeometryClass::Surface,
        _ => MechanicalGeometryClass::Other,
    }
}

pub(super) fn component_transform(
    assembly: &Assembly,
    component_id: ComponentId,
    transform_override: TransformOverride,
) -> AssemblyResult<CoordinateSystem> {
    match transform_override {
        Some((id, transform)) if id == component_id => Ok(transform),
        _ => assembly
            .get_component(component_id)
            .map(|component| component.transform)
            .ok_or(AssemblyError::ComponentNotFound(component_id)),
    }
}

pub(super) fn scalar_reference_residual(
    assembly: &Assembly,
    mate: &MateConstraint,
    transform_override: TransformOverride,
) -> AssemblyResult<Option<f32>> {
    let frames = mate
        .entities
        .iter()
        .map(|entity| component_transform(assembly, entity.component_id(), transform_override))
        .collect::<AssemblyResult<Vec<_>>>()?;
    let value = evaluate_mate_scalar_relation(&mate.mate_type, &frames)
        .map_err(|error| AssemblyError::InvalidMateEntity(error.to_string()))?;
    let reference = assembly
        .get_mate_reference_state(mate.id)
        .and_then(|state| state.scalar_offset);
    Ok(value.map(|value| value - reference.unwrap_or(0.0)))
}

pub(super) fn perpendicular_basis(direction: XYZ<f32>) -> AssemblyResult<(XYZ<f32>, XYZ<f32>)> {
    let direction = normalized(direction)?;
    let seed = if direction.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let first = normalized(direction.cross(seed))?;
    Ok((first, normalized(direction.cross(first))?))
}

pub(super) fn alignment_rows(first: XYZ<f32>, second: XYZ<f32>) -> AssemblyResult<[f32; 2]> {
    let first = normalized(first)?;
    let second = normalized(second)?;
    let cross = first.cross(second);
    let (u, v) = perpendicular_basis(first)?;
    Ok([cross.dot(u), cross.dot(v)])
}

pub(super) fn signed_axis_angle(frame: CoordinateSystem, axis: XYZ<f32>) -> AssemblyResult<f32> {
    let axis = normalized(axis)?;
    let (u, v) = perpendicular_basis(axis)?;
    let projected = frame.x_axis - axis * frame.x_axis.dot(axis);
    let projected = normalized(projected)?;
    Ok(projected.dot(v).atan2(projected.dot(u)))
}

pub(super) fn signed_limit(value: f32, minimum: f32, maximum: f32) -> AssemblyResult<f32> {
    if !value.is_finite() || !minimum.is_finite() || !maximum.is_finite() || minimum > maximum {
        return Err(AssemblyError::InvalidMateEntity(
            "范围配合参数必须为有限数值且最小值不大于最大值".into(),
        ));
    }
    Ok(if value < minimum {
        value - minimum
    } else if value > maximum {
        value - maximum
    } else {
        0.0
    })
}

pub(super) fn normalized(value: XYZ<f32>) -> AssemblyResult<XYZ<f32>> {
    if !value.x.is_finite()
        || !value.y.is_finite()
        || !value.z.is_finite()
        || value.length() <= 1.0e-7
    {
        return Err(AssemblyError::InvalidMateEntity(
            "配合方向退化或包含非有限数值".into(),
        ));
    }
    Ok(value.normalize())
}
