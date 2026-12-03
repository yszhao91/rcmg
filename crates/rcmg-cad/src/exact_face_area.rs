//! 基于精确 p-curve 修剪域和曲面 Jacobian 的自适应面面积测量。

use alloc::vec::Vec;
#[path = "exact_face_area/extrusion_quadrature.rs"]
mod extrusion_quadrature;
use core::fmt;

use rcmg_mesh::{
    MetricBoundary, PlanarPolygonVertex, PolygonBoundaryPolicy, PolygonTriangulationOptions,
    triangulate_planar_polygon_with_boundary,
};
use rcmg_topo::{BRepTopology, FaceId, PCurveDomainOptions, SurfaceGeometry};

use crate::exact_surface_differential::area_scale;

/// 修剪边界与面积积分误差预算。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactFaceAreaOptions {
    /// 边界离散与匹配容差。
    pub boundary_tolerance: f32,
    /// 面积数值积分容差。
    pub integration_tolerance: f64,
    /// 自适应算法允许的最大递归深度。
    pub maximum_depth: u8,
}

impl Default for ExactFaceAreaOptions {
    fn default() -> Self {
        Self {
            boundary_tolerance: 1.0e-6,
            integration_tolerance: 1.0e-8,
            maximum_depth: 18,
        }
    }
}

/// 精确拓扑面面积测量失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactFaceAreaError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 裁剪参数域无效。
    InvalidTrimDomain,
    /// 裁剪面三角剖分失败。
    Triangulation,
    /// 曲面求值失败。
    SurfaceEvaluation,
    /// 达到最大细分深度仍未满足误差要求。
    MaximumDepth,
    /// 计算结果不是有限数。
    NonFiniteResult,
}

impl fmt::Display for ExactFaceAreaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "面面积输入或误差预算无效",
            Self::InvalidTrimDomain => "面面积无法构造精确修剪参数域",
            Self::Triangulation => "面面积修剪参数域三角化失败",
            Self::SurfaceEvaluation => "面面积曲面 Jacobian 求值失败",
            Self::MaximumDepth => "面面积积分未在递归预算内收敛",
            Self::NonFiniteResult => "面面积积分产生非有限结果",
        })
    }
}

/// 测量一个 B-Rep 修剪面的面积。
pub fn measure_face_area(
    topology: &BRepTopology,
    face_id: FaceId,
    options: ExactFaceAreaOptions,
) -> Result<f64, ExactFaceAreaError> {
    measure_face_area_with_boundary::<MetricBoundary>(topology, face_id, options)
}

/// crate内调用方显式提供离散边界准入；不改变准备、积分或面积预算。
/// 严格策略只证明所给有限f32离散域，不替代原生参数/真实Face资格。
pub(crate) fn measure_face_area_with_boundary<P: PolygonBoundaryPolicy>(
    topology: &BRepTopology,
    face_id: FaceId,
    options: ExactFaceAreaOptions,
) -> Result<f64, ExactFaceAreaError> {
    validate(options)?;
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(ExactFaceAreaError::InvalidInput)?;
    let domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
        topology,
        face_id,
        PCurveDomainOptions {
            tolerance: options.boundary_tolerance,
            max_depth: options.maximum_depth,
        },
    )
    .map_err(|_| ExactFaceAreaError::InvalidTrimDomain)?;
    let outer = vertices(domain.outer_points());
    let holes = domain.hole_points().map(vertices).collect::<Vec<_>>();
    let triangles = triangulate_planar_polygon_with_boundary::<P, _>(
        &outer,
        &holes,
        PolygonTriangulationOptions {
            distance_tolerance: f64::from(options.boundary_tolerance) * 0.01,
        },
    )
    .map_err(|_| ExactFaceAreaError::Triangulation)?;
    if triangles.is_empty() {
        return Err(ExactFaceAreaError::Triangulation);
    }
    let tolerance = options.integration_tolerance / triangles.len() as f64;
    let mut area = 0.0;
    for triangle in triangles {
        area += integrate_triangle(&face.surface, triangle, tolerance, 0, options.maximum_depth)?;
    }
    (area.is_finite() && area > 0.0)
        .then_some(area)
        .ok_or(ExactFaceAreaError::NonFiniteResult)
}

fn vertices(points: &[[f32; 2]]) -> Vec<PlanarPolygonVertex<[f32; 2]>> {
    points
        .iter()
        .map(|point| PlanarPolygonVertex {
            point: [f64::from(point[0]), f64::from(point[1])],
            payload: *point,
        })
        .collect()
}

fn integrate_triangle(
    surface: &SurfaceGeometry,
    triangle: [[f32; 2]; 3],
    tolerance: f64,
    depth: u8,
    maximum_depth: u8,
) -> Result<f64, ExactFaceAreaError> {
    integrate_promoted(
        surface,
        triangle.map(|p| p.map(f64::from)),
        tolerance,
        depth,
        maximum_depth,
    )
}

// 裁剪点只提升一次；递归中点保f64，不把f32 UV舍入噪声当作积分不收敛。
fn integrate_promoted(
    surface: &SurfaceGeometry,
    triangle: [[f64; 2]; 3],
    tolerance: f64,
    depth: u8,
    maximum_depth: u8,
) -> Result<f64, ExactFaceAreaError> {
    let coarse = estimate(surface, triangle)?;
    // Plane的Su/Sv与参数无关，原estimate已验证有限曲面求值；常Jac积分无需四分。
    // 继续细分f32 UV会引入中点舍入噪声，不能用增加递归/放宽容差来掩盖。
    if matches!(surface, SurfaceGeometry::Plane(_)) {
        return Ok(coarse);
    }
    let children = split(triangle);
    let mut fine = 0.0;
    for child in children {
        fine += estimate(surface, child)?;
    }
    if (fine - coarse).abs() <= tolerance {
        return Ok(fine);
    }
    if depth >= maximum_depth {
        return Err(ExactFaceAreaError::MaximumDepth);
    }
    let mut area = 0.0;
    for child in children {
        area += integrate_promoted(surface, child, tolerance * 0.25, depth + 1, maximum_depth)?;
    }
    Ok(area)
}

fn estimate(surface: &SurfaceGeometry, triangle: [[f64; 2]; 3]) -> Result<f64, ExactFaceAreaError> {
    let uv_area = triangle_area(triangle);
    if uv_area <= f64::EPSILON {
        return Ok(0.0);
    }
    if matches!(
        surface,
        SurfaceGeometry::CurveExtrusion {
            profile: rcmg_topo::CurveGeometry::Line { .. }
                | rcmg_topo::CurveGeometry::Arc { .. }
                | rcmg_topo::CurveGeometry::CircularArc { .. },
            ..
        }
    ) {
        return extrusion_quadrature::estimate(surface, triangle);
    }
    let centroid = [
        (triangle[0][0] + triangle[1][0] + triangle[2][0]) / 3.0,
        (triangle[0][1] + triangle[1][1] + triangle[2][1]) / 3.0,
    ];
    let jacobian =
        area_scale(surface, centroid).map_err(|_| ExactFaceAreaError::SurfaceEvaluation)?;
    (jacobian.is_finite())
        .then_some(uv_area * jacobian)
        .ok_or(ExactFaceAreaError::SurfaceEvaluation)
}

fn split(value: [[f64; 2]; 3]) -> [[[f64; 2]; 3]; 4] {
    let ab = midpoint(value[0], value[1]);
    let bc = midpoint(value[1], value[2]);
    let ca = midpoint(value[2], value[0]);
    [
        [value[0], ab, ca],
        [ab, value[1], bc],
        [ca, bc, value[2]],
        [ab, bc, ca],
    ]
}

fn midpoint(left: [f64; 2], right: [f64; 2]) -> [f64; 2] {
    [(left[0] + right[0]) * 0.5, (left[1] + right[1]) * 0.5]
}

fn triangle_area<T: Copy + Into<f64>>(value: [[T; 2]; 3]) -> f64 {
    let value: [[f64; 2]; 3] = value.map(|p| p.map(Into::into));
    let ax = value[1][0] - value[0][0];
    let ay = value[1][1] - value[0][1];
    let bx = value[2][0] - value[0][0];
    let by = value[2][1] - value[0][1];
    (ax * by - ay * bx).abs() * 0.5
}

fn validate(options: ExactFaceAreaOptions) -> Result<(), ExactFaceAreaError> {
    if options.boundary_tolerance.is_finite()
        && options.boundary_tolerance > 0.0
        && options.integration_tolerance.is_finite()
        && options.integration_tolerance > 0.0
        && options.maximum_depth > 0
    {
        Ok(())
    } else {
        Err(ExactFaceAreaError::InvalidInput)
    }
}

#[cfg(test)]
#[path = "exact_face_area/plane_regression.rs"]
mod plane_regression;

#[cfg(test)]
#[path = "exact_face_area/extrusion_regression.rs"]
mod extrusion_regression;
