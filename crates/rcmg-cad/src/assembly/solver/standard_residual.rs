//! 标准装配配合的统一解析几何残差。
//!
//! 数值 Jacobian、多体求解和扰动评估必须复用本模块。配合实体几何先按组件
//! 刚体变换进入世界空间，禁止退化为组件原点和默认 Z 轴。

use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

use super::mate_entity::{EntityType, FaceType, GeometryData};
use super::{
    Alignment, Assembly, AssemblyError, AssemblyResult, ComponentId, MateConstraint, MateEntity,
    StandardMate, evaluate_tangent,
};

const DIRECTION_EPSILON: f32 = 1.0e-7;

/// 评估一个标准配合的非负标量残差。
///
/// `transform_override` 用于中心差分，不修改装配文档，也不会污染其它配合。
pub(super) fn evaluate_standard_residual(
    assembly: &Assembly,
    mate: &MateConstraint,
    standard: &StandardMate,
    transform_override: Option<(ComponentId, CoordinateSystem)>,
) -> AssemblyResult<f32> {
    let [first_entity, second_entity, ..] = mate.entities.as_slice() else {
        return Err(AssemblyError::InvalidMateEntity(
            "标准配合至少需要两个实体".into(),
        ));
    };
    let first = world_geometry(assembly, first_entity, transform_override)?;
    let second = world_geometry(assembly, second_entity, transform_override)?;
    match standard {
        StandardMate::Coincident { alignment } => coincident(&first, &second, *alignment),
        StandardMate::Concentric { alignment } | StandardMate::CoaxialConcentric { alignment } => {
            concentric(&first, &second, *alignment)
        }
        StandardMate::Distance {
            distance,
            alignment,
            flip_dimension,
        } => distance_residual(&first, &second, *distance, *alignment, *flip_dimension),
        StandardMate::Parallel { alignment } => Ok(orientation_residual(
            direction(&first)?,
            direction(&second)?,
            *alignment,
        )),
        StandardMate::Perpendicular => Ok(direction(&first)?.dot(direction(&second)?).abs()),
        StandardMate::Tangent {
            alignment,
            contact_mode,
        } => Ok(evaluate_tangent(&first, &second, *alignment, *contact_mode)?.residual),
        StandardMate::Angle {
            angle,
            alignment,
            flip_dimension,
        } => angle_residual(&first, &second, *angle, *alignment, *flip_dimension),
        // 锁定配合的目标相对位姿由状态求解器维护，不可从两项瞬时几何反推。
        StandardMate::Lock | StandardMate::Fixed => Ok(0.0),
    }
}

fn coincident(
    first: &GeometryData,
    second: &GeometryData,
    alignment: Alignment,
) -> AssemblyResult<f32> {
    let first_position = position(first)?;
    let second_position = position(second)?;
    let positional = match (plane_normal(first), plane_normal(second)) {
        (Some(normal), _) => (second_position - first_position).dot(normal).abs(),
        (None, Some(normal)) => (first_position - second_position).dot(normal).abs(),
        _ => (second_position - first_position).length(),
    };
    let angular = match (optional_direction(first), optional_direction(second)) {
        (Some(first), Some(second)) => orientation_residual(first, second, alignment),
        _ => 0.0,
    };
    Ok(positional + angular)
}

fn concentric(
    first: &GeometryData,
    second: &GeometryData,
    alignment: Alignment,
) -> AssemblyResult<f32> {
    let (first_origin, first_direction) = axis(first)?;
    let (second_origin, second_direction) = axis(second)?;
    let delta = second_origin - first_origin;
    let cross = first_direction.cross(second_direction);
    let line_distance = if cross.length() > DIRECTION_EPSILON {
        delta.dot(cross.normalize()).abs()
    } else {
        (delta - first_direction * delta.dot(first_direction)).length()
    };
    Ok(line_distance + orientation_residual(first_direction, second_direction, alignment))
}

fn distance_residual(
    first: &GeometryData,
    second: &GeometryData,
    distance: f32,
    alignment: Alignment,
    flip: bool,
) -> AssemblyResult<f32> {
    if !distance.is_finite() {
        return Err(invalid("距离目标必须为有限数值"));
    }
    let first_position = position(first)?;
    let second_position = position(second)?;
    let sign = if flip { -1.0 } else { 1.0 } * alignment_sign(alignment);
    let positional = if let Some(normal) = plane_normal(first) {
        ((second_position - first_position).dot(normal) - distance * sign).abs()
    } else if let Some(normal) = plane_normal(second) {
        ((first_position - second_position).dot(normal) - distance * sign).abs()
    } else {
        ((second_position - first_position).length() - distance.abs()).abs()
    };
    let angular = match (optional_direction(first), optional_direction(second)) {
        (Some(first), Some(second)) => orientation_residual(first, second, alignment),
        _ => 0.0,
    };
    Ok(positional + angular)
}

fn angle_residual(
    first: &GeometryData,
    second: &GeometryData,
    angle: f32,
    alignment: Alignment,
    flip: bool,
) -> AssemblyResult<f32> {
    if !angle.is_finite() {
        return Err(invalid("角度目标必须为有限弧度"));
    }
    let dot = direction(first)?.dot(direction(second)?).clamp(-1.0, 1.0);
    let actual = dot.acos();
    let mut target = angle.abs().clamp(0.0, core::f32::consts::PI);
    if flip {
        target = core::f32::consts::PI - target;
    }
    if matches!(alignment, Alignment::AntiAligned) {
        target = core::f32::consts::PI - target;
    }
    Ok((actual - target).abs())
}

pub(super) fn world_geometry(
    assembly: &Assembly,
    entity: &MateEntity,
    transform_override: Option<(ComponentId, CoordinateSystem)>,
) -> AssemblyResult<GeometryData> {
    let component_id = entity.component_id();
    let transform = match transform_override {
        Some((id, transform)) if id == component_id => transform,
        _ => {
            assembly
                .get_component(component_id)
                .ok_or(AssemblyError::ComponentNotFound(component_id))?
                .transform
        }
    };
    let local = assembly
        .get_mate_entity_geometry(component_id, entity.entity_id())
        .cloned()
        .unwrap_or_else(|| fallback_geometry(entity));
    Ok(super::super::transform_geometry_data(&local, &transform))
}

/// 保留 RCMG 独立调用兼容性；Modeler 生产路径必须预先注册解析几何。
fn fallback_geometry(entity: &MateEntity) -> GeometryData {
    let origin = XYZ::new(0.0, 0.0, 0.0);
    let z = XYZ::new(0.0, 0.0, 1.0);
    match entity.entity_type() {
        EntityType::Face(FaceType::Cylindrical) => GeometryData::Cylinder {
            axis_origin: origin,
            axis_direction: z,
            radius: 1.0,
        },
        EntityType::Face(FaceType::Spherical) => GeometryData::Sphere {
            center: origin,
            radius: 1.0,
        },
        EntityType::Face(_) | EntityType::Plane => GeometryData::Plane { origin, normal: z },
        EntityType::Edge(_) => GeometryData::Line {
            origin,
            direction: z,
        },
        EntityType::Vertex => GeometryData::Point { position: origin },
        EntityType::Point(position) => GeometryData::Point {
            position: *position,
        },
        EntityType::Direction(direction) => GeometryData::Axis {
            origin,
            direction: *direction,
        },
        EntityType::Axis | EntityType::CoordinateSystem => GeometryData::Axis {
            origin,
            direction: z,
        },
    }
}

pub(super) fn axis(geometry: &GeometryData) -> AssemblyResult<(XYZ<f32>, XYZ<f32>)> {
    match geometry {
        GeometryData::Cylinder {
            axis_origin,
            axis_direction,
            ..
        } => Ok((*axis_origin, normalized(*axis_direction)?)),
        GeometryData::Cone {
            apex,
            axis_direction,
            ..
        } => Ok((*apex, normalized(*axis_direction)?)),
        GeometryData::Torus {
            center,
            axis_direction,
            ..
        } => Ok((*center, normalized(*axis_direction)?)),
        GeometryData::Line { origin, direction } | GeometryData::Axis { origin, direction } => {
            Ok((*origin, normalized(*direction)?))
        }
        GeometryData::Circle { center, normal, .. } => Ok((*center, normalized(*normal)?)),
        _ => Err(invalid("同轴配合要求轴线、圆柱、圆锥、环面或圆边几何")),
    }
}

pub(super) fn position(geometry: &GeometryData) -> AssemblyResult<XYZ<f32>> {
    geometry
        .position()
        .ok_or_else(|| invalid("配合实体缺少位置参数"))
}

pub(super) fn direction(geometry: &GeometryData) -> AssemblyResult<XYZ<f32>> {
    optional_direction(geometry).ok_or_else(|| invalid("配合实体缺少方向参数"))
}

pub(super) fn optional_direction(geometry: &GeometryData) -> Option<XYZ<f32>> {
    geometry
        .direction()
        .and_then(|value| (value.length() > DIRECTION_EPSILON).then(|| value.normalize()))
}

pub(super) fn plane_normal(geometry: &GeometryData) -> Option<XYZ<f32>> {
    match geometry {
        GeometryData::Plane { normal, .. } | GeometryData::SurfaceSample { normal, .. } => {
            (normal.length() > DIRECTION_EPSILON).then(|| normal.normalize())
        }
        _ => None,
    }
}

fn normalized(value: XYZ<f32>) -> AssemblyResult<XYZ<f32>> {
    if value.length() <= DIRECTION_EPSILON {
        Err(invalid("配合实体方向退化为零向量"))
    } else {
        Ok(value.normalize())
    }
}

pub(super) fn orientation_residual(first: XYZ<f32>, second: XYZ<f32>, alignment: Alignment) -> f32 {
    (1.0 - first.dot(second).clamp(-1.0, 1.0) * alignment_sign(alignment)).abs()
}

pub(super) fn alignment_sign(alignment: Alignment) -> f32 {
    match alignment {
        Alignment::Aligned => 1.0,
        Alignment::AntiAligned => -1.0,
    }
}

fn invalid(message: &str) -> AssemblyError {
    AssemblyError::InvalidMateEntity(message.into())
}
