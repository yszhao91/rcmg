//! 相切配合的唯一解析几何评估实现。
//!
//! 本模块只负责将两项解析几何转换为残差和位移修正，不读取装配文档，
//! 也不直接修改组件。顺序、全局和后续增量求解器必须复用这里的语义。

use rcmg_core::XYZ;

use super::mate_entity::GeometryData;
use super::{
    Alignment, AssemblyError, AssemblyResult, TangentContactMode, TangentGeometryClass,
    TangentPairSupport, tangent_pair_support,
};

const DIRECTION_EPSILON: f32 = 1.0e-7;

/// 解析相切评估结果。
#[derive(Debug, Clone, Copy)]
pub(super) struct TangentEvaluation {
    /// 非负标量残差，包含距离和必要的方向残差。
    pub residual: f32,
    /// 为第二个实体所属组件建议的世界空间平移修正。
    pub second_translation: XYZ<f32>,
    /// 第一个实体方向需要趋近的世界空间目标；无方向自由度时为空。
    pub first_direction_target: Option<XYZ<f32>>,
    /// 第二个实体方向需要趋近的世界空间目标；无方向自由度时为空。
    pub second_direction_target: Option<XYZ<f32>>,
}

/// 统一评估两个解析实体之间的相切关系。
pub(super) fn evaluate_tangent(
    first: &GeometryData,
    second: &GeometryData,
    alignment: Alignment,
    contact_mode: TangentContactMode,
) -> AssemblyResult<TangentEvaluation> {
    let support = tangent_pair_support(geometry_class(first), geometry_class(second), contact_mode);
    if support != TangentPairSupport::Analytic {
        return Err(unsupported(support.diagnostic()));
    }
    match (first, second) {
        (GeometryData::SurfaceSample { .. }, GeometryData::SurfaceSample { .. }) => {
            sampled_pair(first, second, alignment)
        }
        (GeometryData::Sphere { .. }, GeometryData::Sphere { .. }) => {
            radial_pair(first, second, contact_mode)
        }
        (GeometryData::Cylinder { .. }, GeometryData::Cylinder { .. }) => {
            axis_pair(first, second, alignment, contact_mode, true)
        }
        (GeometryData::Circle { .. }, GeometryData::Circle { .. }) => {
            axis_pair(first, second, alignment, contact_mode, false)
        }
        (GeometryData::Sphere { .. }, GeometryData::Cylinder { .. }) => {
            sphere_axis(first, second, contact_mode, false)
        }
        (GeometryData::Cylinder { .. }, GeometryData::Sphere { .. }) => {
            sphere_axis(second, first, contact_mode, true)
        }
        (GeometryData::Plane { .. }, GeometryData::Sphere { .. }) => {
            plane_radial(first, second, false)
        }
        (GeometryData::Sphere { .. }, GeometryData::Plane { .. }) => {
            plane_radial(second, first, true)
        }
        (GeometryData::Plane { .. }, GeometryData::Cylinder { .. }) => {
            plane_axis(first, second, false)
        }
        (GeometryData::Cylinder { .. }, GeometryData::Plane { .. }) => {
            plane_axis(second, first, true)
        }
        (GeometryData::Plane { .. }, GeometryData::Plane { .. }) => {
            plane_pair(first, second, alignment)
        }
        _ => Err(unsupported(TangentPairSupport::Unsupported.diagnostic())),
    }
}

fn geometry_class(geometry: &GeometryData) -> TangentGeometryClass {
    match geometry {
        GeometryData::Plane { .. } => TangentGeometryClass::Plane,
        GeometryData::Cylinder { .. } => TangentGeometryClass::Cylinder,
        GeometryData::Sphere { .. } => TangentGeometryClass::Sphere,
        GeometryData::Circle { .. } => TangentGeometryClass::Circle,
        GeometryData::Cone { .. } => TangentGeometryClass::Cone,
        GeometryData::Torus { .. } => TangentGeometryClass::Torus,
        GeometryData::SurfaceSample { .. } => TangentGeometryClass::SampledSurface,
        _ => TangentGeometryClass::Other,
    }
}

fn sampled_pair(
    first: &GeometryData,
    second: &GeometryData,
    alignment: Alignment,
) -> AssemblyResult<TangentEvaluation> {
    let first_point = position(first)?;
    let second_point = position(second)?;
    let first_normal = direction(first)?;
    let second_normal = direction(second)?;
    let orientation = alignment_sign(alignment);
    let delta = second_point - first_point;
    let mut evaluation = TangentEvaluation {
        residual: delta.length() + (1.0 - first_normal.dot(second_normal) * orientation).abs(),
        second_translation: -delta,
        first_direction_target: Some(second_normal * orientation),
        second_direction_target: Some(first_normal * orientation),
    };
    if !evaluation.residual.is_finite() {
        return Err(unsupported("曲面接触采样产生了非有限相切残差"));
    }
    if delta.length() <= DIRECTION_EPSILON {
        evaluation.second_translation = XYZ::new(0.0, 0.0, 0.0);
    }
    Ok(evaluation)
}

fn radial_pair(
    first: &GeometryData,
    second: &GeometryData,
    mode: TangentContactMode,
) -> AssemblyResult<TangentEvaluation> {
    let first_position = position(first)?;
    let second_position = position(second)?;
    let delta = second_position - first_position;
    let distance = delta.length();
    Ok(distance_evaluation(
        distance,
        target_distance(radius(first)?, radius(second)?, mode),
        normalized_or(delta, XYZ::new(1.0, 0.0, 0.0)),
        0.0,
    ))
}

fn axis_pair(
    first: &GeometryData,
    second: &GeometryData,
    alignment: Alignment,
    mode: TangentContactMode,
    infinite_axes: bool,
) -> AssemblyResult<TangentEvaluation> {
    let first_position = position(first)?;
    let second_position = position(second)?;
    let first_direction = direction(first)?;
    let second_direction = direction(second)?;
    let direction_dot = first_direction.dot(second_direction);
    let parallel_residual = 1.0 - direction_dot.abs();
    let delta = second_position - first_position;
    let axial_offset = delta.dot(first_direction);
    let radial = delta - first_direction * axial_offset;
    let axial_residual = if infinite_axes {
        0.0
    } else {
        axial_offset.abs()
    };
    let mut evaluation = distance_evaluation(
        radial.length(),
        target_distance(radius(first)?, radius(second)?, mode),
        normalized_or(radial, perpendicular(first_direction)),
        parallel_residual + axial_residual,
    );
    if !infinite_axes {
        evaluation.second_translation -= first_direction * axial_offset;
    }
    let orientation = alignment_sign(alignment);
    evaluation.first_direction_target = Some(second_direction * orientation);
    evaluation.second_direction_target = Some(first_direction * orientation);
    Ok(evaluation)
}

fn sphere_axis(
    sphere: &GeometryData,
    axis_geometry: &GeometryData,
    mode: TangentContactMode,
    sphere_is_second: bool,
) -> AssemblyResult<TangentEvaluation> {
    let axis_direction = direction(axis_geometry)?;
    let delta = position(sphere)? - position(axis_geometry)?;
    let radial = delta - axis_direction * delta.dot(axis_direction);
    let axis_to_sphere = normalized_or(radial, perpendicular(axis_direction));
    let movement_axis = if sphere_is_second {
        axis_to_sphere
    } else {
        -axis_to_sphere
    };
    Ok(distance_evaluation(
        radial.length(),
        target_distance(radius(sphere)?, radius(axis_geometry)?, mode),
        movement_axis,
        0.0,
    ))
}

fn plane_radial(
    plane: &GeometryData,
    radial: &GeometryData,
    plane_is_second: bool,
) -> AssemblyResult<TangentEvaluation> {
    let normal = direction(plane)?;
    let signed_distance = (position(radial)? - position(plane)?).dot(normal);
    let plane_to_radial = normal * nonzero_sign(signed_distance);
    let movement_axis = if plane_is_second {
        -plane_to_radial
    } else {
        plane_to_radial
    };
    Ok(distance_evaluation(
        signed_distance.abs(),
        radius(radial)?,
        movement_axis,
        0.0,
    ))
}

fn plane_axis(
    plane: &GeometryData,
    axis_geometry: &GeometryData,
    plane_is_second: bool,
) -> AssemblyResult<TangentEvaluation> {
    let normal = direction(plane)?;
    let axis_direction = direction(axis_geometry)?;
    let signed_distance = (position(axis_geometry)? - position(plane)?).dot(normal);
    let plane_to_axis = normal * nonzero_sign(signed_distance);
    let movement_axis = if plane_is_second {
        -plane_to_axis
    } else {
        plane_to_axis
    };
    let mut evaluation = distance_evaluation(
        signed_distance.abs(),
        radius(axis_geometry)?,
        movement_axis,
        normal.dot(axis_direction).abs(),
    );
    let plane_target = normalized_or(
        normal - axis_direction * normal.dot(axis_direction),
        perpendicular(axis_direction),
    );
    let axis_target = normalized_or(
        axis_direction - normal * axis_direction.dot(normal),
        perpendicular(normal),
    );
    if plane_is_second {
        evaluation.first_direction_target = Some(axis_target);
        evaluation.second_direction_target = Some(plane_target);
    } else {
        evaluation.first_direction_target = Some(plane_target);
        evaluation.second_direction_target = Some(axis_target);
    }
    Ok(evaluation)
}

fn plane_pair(
    first: &GeometryData,
    second: &GeometryData,
    alignment: Alignment,
) -> AssemblyResult<TangentEvaluation> {
    let first_normal = direction(first)?;
    let signed_distance = (position(second)? - position(first)?).dot(first_normal);
    let second_normal = direction(second)?;
    let orientation = alignment_sign(alignment);
    let mut evaluation = distance_evaluation(
        signed_distance.abs(),
        0.0,
        first_normal * nonzero_sign(signed_distance),
        1.0 - first_normal.dot(second_normal).abs(),
    );
    evaluation.first_direction_target = Some(second_normal * orientation);
    evaluation.second_direction_target = Some(first_normal * orientation);
    Ok(evaluation)
}

fn distance_evaluation(
    distance: f32,
    target: f32,
    movement_axis: XYZ<f32>,
    orientation_residual: f32,
) -> TangentEvaluation {
    let error = distance - target;
    TangentEvaluation {
        residual: error.abs() + orientation_residual.abs(),
        second_translation: movement_axis * -error,
        first_direction_target: None,
        second_direction_target: None,
    }
}

fn target_distance(first: f32, second: f32, mode: TangentContactMode) -> f32 {
    match mode {
        TangentContactMode::External => first + second,
        TangentContactMode::Internal => (first - second).abs(),
    }
}

fn position(geometry: &GeometryData) -> AssemblyResult<XYZ<f32>> {
    geometry
        .position()
        .ok_or_else(|| unsupported("相切实体缺少位置参数"))
}

fn direction(geometry: &GeometryData) -> AssemblyResult<XYZ<f32>> {
    let value = geometry
        .direction()
        .ok_or_else(|| unsupported("相切实体缺少方向参数"))?;
    if value.length() <= DIRECTION_EPSILON {
        return Err(unsupported("相切实体方向退化为零向量"));
    }
    Ok(value.normalize())
}

fn radius(geometry: &GeometryData) -> AssemblyResult<f32> {
    let value = geometry
        .radius()
        .ok_or_else(|| unsupported("相切实体缺少半径参数"))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(unsupported("相切实体半径必须为有限正数"));
    }
    Ok(value)
}

fn normalized_or(value: XYZ<f32>, fallback: XYZ<f32>) -> XYZ<f32> {
    if value.length() > DIRECTION_EPSILON {
        value.normalize()
    } else {
        fallback
    }
}

fn perpendicular(direction: XYZ<f32>) -> XYZ<f32> {
    let seed = if direction.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    direction.cross(seed).normalize()
}

fn nonzero_sign(value: f32) -> f32 {
    if value < 0.0 { -1.0 } else { 1.0 }
}

fn alignment_sign(alignment: Alignment) -> f32 {
    match alignment {
        Alignment::Aligned => 1.0,
        Alignment::AntiAligned => -1.0,
    }
}

fn unsupported(message: &str) -> AssemblyError {
    AssemblyError::InvalidMateEntity(message.into())
}
