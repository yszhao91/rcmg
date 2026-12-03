//! B-Rep 公共边的位置与单位法向连续性证书。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_surface::TriangularBezierBoundary;
use rcmg_topo::tessellation::evaluate_curve;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, FaceId, FaceOrientation, SurfaceGeometry};

use crate::ExactFeatureError;
use crate::exact_surface_differential::{
    ExactSurfaceDifferentialOptions, evaluate_surface_differential, evaluate_surface_point,
};

use super::super::kernel;

/// 一条拓扑公共边及其两张关联面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FaceSeam {
    pub(crate) edge: EdgeId,
    pub(crate) faces: [FaceId; 2],
}

/// 公共边单个参数位置的连续性测量。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SeamContinuitySample {
    pub(crate) parameter: f32,
    pub(crate) first_position_residual: f32,
    pub(crate) second_position_residual: f32,
    /// 两张定向曲面的单位法向夹角，范围为 0..π。
    pub(crate) normal_angle: f32,
}

/// 固定在端点、中点、端点三个参数位置的公共边证书。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SeamContinuityReport {
    pub(crate) seam: FaceSeam,
    pub(crate) samples: [SeamContinuitySample; 3],
}

/// 三角曲面 canonical 边界相对三维边控制网的方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BoundaryDirection {
    Forward,
    Reverse,
}

/// 一条待结构认证的三角曲面边界。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TriangularBoundarySeam {
    pub(crate) edge: EdgeId,
    pub(crate) boundary: TriangularBezierBoundary,
    pub(crate) direction: BoundaryDirection,
}

/// 控制点与齐次权重的结构化边界位置证书。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TriangularBoundaryPositionReport {
    pub(crate) maximum_control_residual: f32,
    pub(crate) maximum_weight_residual: f32,
}

impl SeamContinuityReport {
    pub(crate) fn max_position_residual(self) -> f32 {
        self.samples.iter().fold(0.0_f32, |maximum, sample| {
            maximum
                .max(sample.first_position_residual)
                .max(sample.second_position_residual)
        })
    }

    pub(crate) fn max_normal_angle(self) -> f32 {
        self.samples
            .iter()
            .fold(0.0_f32, |maximum, sample| maximum.max(sample.normal_angle))
    }

    pub(crate) fn max_tangent_plane_angle(self) -> f32 {
        self.samples.iter().fold(0.0_f32, |maximum, sample| {
            maximum.max(sample.normal_angle.min(
                (core::f32::consts::PI - sample.normal_angle).abs(),
            ))
        })
    }

    pub(crate) fn is_g0(self, position_tolerance: f32) -> bool {
        self.max_position_residual() <= position_tolerance
    }

    pub(crate) fn is_g1(self, position_tolerance: f32, angular_tolerance: f32) -> bool {
        self.is_g0(position_tolerance) && self.max_normal_angle() <= angular_tolerance
    }

}

/// 以同一条三维边参数在两侧 PCurve 上测量端点、中点和端点。
pub(crate) fn evaluate_common_edge_continuity(
    topology: &BRepTopology,
    seam: FaceSeam,
) -> Result<SeamContinuityReport, ExactFeatureError> {
    let edge = topology
        .edges
        .get(seam.edge.0)
        .ok_or(ExactFeatureError::InvalidInput)?;
    evaluate_common_edge_continuity_at(
        topology,
        seam,
        [
            edge.parameter_range.0,
            (edge.parameter_range.0 + edge.parameter_range.1) * 0.5,
            edge.parameter_range.1,
        ],
    )
}

/// 避开有理三角补片孤立退化角点，对开放公共边进行定向 G1 数值复核。
pub(crate) fn evaluate_common_edge_continuity_interior(
    topology: &BRepTopology,
    seam: FaceSeam,
) -> Result<SeamContinuityReport, ExactFeatureError> {
    let edge = topology
        .edges
        .get(seam.edge.0)
        .ok_or(ExactFeatureError::InvalidInput)?;
    let (start, end) = edge.parameter_range;
    evaluate_common_edge_continuity_at(
        topology,
        seam,
        [
            start + (end - start) * 0.25,
            start + (end - start) * 0.5,
            start + (end - start) * 0.75,
        ],
    )
}

fn evaluate_common_edge_continuity_at(
    topology: &BRepTopology,
    seam: FaceSeam,
    parameters: [f32; 3],
) -> Result<SeamContinuityReport, ExactFeatureError> {
    let edge = topology
        .edges
        .get(seam.edge.0)
        .ok_or(ExactFeatureError::InvalidInput)?;
    let first_pcurve = unique_pcurve(topology, seam.edge, seam.faces[0])?;
    let second_pcurve = unique_pcurve(topology, seam.edge, seam.faces[1])?;
    let mut samples = Vec::with_capacity(3);
    for parameter in parameters {
        let edge_point = evaluate_curve(&edge.curve, parameter);
        let first_uv = first_pcurve
            .curve
            .evaluate(parameter)
            .map_err(|_| kernel("FILLET_CONTINUITY_PCURVE", "第一张面 PCurve 无法求值"))?;
        let second_uv = second_pcurve
            .curve
            .evaluate(parameter)
            .map_err(|_| kernel("FILLET_CONTINUITY_PCURVE", "第二张面 PCurve 无法求值"))?;
        let first_face = &topology.faces[seam.faces[0].0];
        let second_face = &topology.faces[seam.faces[1].0];
        let first_point = evaluate_surface_point(&first_face.surface, first_uv)
            .map_err(|_| kernel("FILLET_CONTINUITY_SURFACE", "第一张公共边曲面无法求值"))?;
        let second_point = evaluate_surface_point(&second_face.surface, second_uv)
            .map_err(|_| kernel("FILLET_CONTINUITY_SURFACE", "第二张公共边曲面无法求值"))?;
        let first_normal = oriented_normal(first_face.orientation, &first_face.surface, first_uv)?;
        let second_normal =
            oriented_normal(second_face.orientation, &second_face.surface, second_uv)?;
        samples.push(SeamContinuitySample {
            parameter,
            first_position_residual: (first_point - edge_point).length(),
            second_position_residual: (second_point - edge_point).length(),
            normal_angle: first_normal.dot(second_normal).clamp(-1.0, 1.0).acos(),
        });
    }
    Ok(SeamContinuityReport {
        seam,
        samples: samples.try_into().expect("连续性证书固定采样三个参数"),
    })
}

/// 不依赖离散采样，认证 clamped Bezier 边与三角曲面边界控制网完全对应。
pub(crate) fn certify_triangular_boundary_positions(
    topology: &BRepTopology,
    face: FaceId,
    seams: [TriangularBoundarySeam; 3],
    tolerance: f32,
) -> Result<TriangularBoundaryPositionReport, ExactFeatureError> {
    let SurfaceGeometry::RationalTriangularBezier(surface) = &topology.faces[face.0].surface else {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_G1_SURFACE",
            "结构边界认证要求有理三角 Bezier 曲面",
        ));
    };
    let mut maximum_control_residual = 0.0_f32;
    let mut maximum_weight_residual = 0.0_f32;
    for seam in seams {
        let edge = &topology.edges[seam.edge.0];
        let CurveGeometry::Nurbs(curve) = &edge.curve else {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_BOUNDARY",
                "三角补片边界必须是单段 clamped Bezier NURBS",
            ));
        };
        let authority = surface.boundary_control_net(seam.boundary);
        if curve.degree() != authority.degree()
            || curve.control_points().len() != authority.degree() + 1
            || curve.knots().len() != 2 * (authority.degree() + 1)
            || curve.knots()[..=authority.degree()]
                .iter()
                .any(|value| (*value - edge.parameter_range.0).abs() > f32::EPSILON)
            || curve.knots()[authority.degree() + 1..]
                .iter()
                .any(|value| (*value - edge.parameter_range.1).abs() > f32::EPSILON)
        {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_BOUNDARY",
                "三角补片边界不是可证明的单段 clamped Bezier",
            ));
        }
        let mut authority_controls = authority.control_points().to_vec();
        let mut authority_weights = authority.weights().to_vec();
        if seam.direction == BoundaryDirection::Reverse {
            authority_controls.reverse();
            authority_weights.reverse();
        }
        let scale = curve.weights()[0] / authority_weights[0];
        if !scale.is_finite() || scale <= 0.0 {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_BOUNDARY",
                "三角补片边界齐次权重比例无效",
            ));
        }
        for index in 0..curve.control_points().len() {
            maximum_control_residual = maximum_control_residual
                .max((curve.control_points()[index] - authority_controls[index]).length());
            maximum_weight_residual = maximum_weight_residual
                .max((curve.weights()[index] - authority_weights[index] * scale).abs());
        }
        let pcurve = unique_pcurve(topology, seam.edge, face)?;
        if !matches!(pcurve.curve, rcmg_topo::ParametricCurve2D::Line { .. }) {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_PCURVE",
                "三角补片 canonical 边界必须使用仿射直线 PCurve",
            ));
        }
    }
    if maximum_control_residual > tolerance || maximum_weight_residual > tolerance {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_G1_BOUNDARY",
            "三角补片边界控制网或权重与拓扑边不一致",
        ));
    }
    Ok(TriangularBoundaryPositionReport {
        maximum_control_residual,
        maximum_weight_residual,
    })
}

fn unique_pcurve(
    topology: &BRepTopology,
    edge: EdgeId,
    face: FaceId,
) -> Result<&rcmg_topo::BRepPCurve, ExactFeatureError> {
    let candidates = topology
        .pcurves
        .iter()
        .filter(|pcurve| pcurve.edge_id == edge && pcurve.face_id == face)
        .collect::<Vec<_>>();
    if candidates.len() == 1 {
        Ok(candidates[0])
    } else {
        Err(kernel(
            "FILLET_CONTINUITY_PCURVE",
            "公共边在每张关联面上必须恰好存在一条 PCurve",
        ))
    }
}

fn oriented_normal(
    orientation: FaceOrientation,
    surface: &SurfaceGeometry,
    uv: [f32; 2],
) -> Result<XYZ<f32>, ExactFeatureError> {
    let normal = match surface {
        SurfaceGeometry::Plane(value) => value.u_axis.cross(value.v_axis).normalize(),
        SurfaceGeometry::Cylinder(value) => value.normal(uv[0], uv[1]),
        SurfaceGeometry::Sphere(value) => value.normal(uv[0], uv[1]),
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Line { start, end },
            direction,
        } => (*end - *start).cross(*direction).normalize(),
        _ => {
            evaluate_surface_differential(surface, uv, ExactSurfaceDifferentialOptions::default())
                .map_err(|_| kernel("FILLET_CONTINUITY_NORMAL", "公共边曲面单位法向无法求值"))?
                .normal
        }
    };
    Ok(match orientation {
        FaceOrientation::Forward => normal,
        FaceOrientation::Reversed => -normal,
    })
}
