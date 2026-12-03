//! 凸平面 B-Rep 面域的容差感知精确分裂。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;

use crate::exact_intersection::ExactPlane;

/// 已验证的凸平面外环。
#[derive(Debug, Clone, PartialEq)]
pub struct ConvexPlanarLoop {
    /// 按边界顺序排列的顶点，不重复首点。
    pub vertices: Vec<XYZ<f32>>,
    /// 环所在的权威平面。
    pub plane: ExactPlane,
}

impl ConvexPlanarLoop {
    /// 验证并创建凸平面外环。
    pub fn new(
        vertices: Vec<XYZ<f32>>,
        plane: ExactPlane,
        tolerance: f32,
    ) -> Result<Self, PlanarSplitError> {
        validate_tolerance(tolerance)?;
        if vertices.len() < 3 {
            return Err(PlanarSplitError::TooFewVertices);
        }
        if vertices.iter().any(|point| !finite(*point)) {
            return Err(PlanarSplitError::NonFiniteGeometry);
        }
        if vertices
            .iter()
            .any(|point| plane.signed_distance(*point).abs() > tolerance)
        {
            return Err(PlanarSplitError::NonPlanarLoop);
        }
        for index in 0..vertices.len() {
            if distance(vertices[index], vertices[(index + 1) % vertices.len()]) <= tolerance {
                return Err(PlanarSplitError::DegenerateEdge);
            }
        }
        if !is_convex(&vertices, plane.normal, tolerance) {
            return Err(PlanarSplitError::NonConvexLoop);
        }
        Ok(Self { vertices, plane })
    }
}

/// 平面分裂后的面域关系与结果。
#[derive(Debug, Clone, PartialEq)]
pub enum PlanarSplitResult {
    /// 面域完整位于分割平面正侧。
    Positive(ConvexPlanarLoop),
    /// 面域完整位于分割平面负侧。
    Negative(ConvexPlanarLoop),
    /// 面域与分割平面共面。
    Coplanar(ConvexPlanarLoop),
    /// 面域被分成两个有效凸环。
    Split {
        /// 正侧面域。
        positive: ConvexPlanarLoop,
        /// 负侧面域。
        negative: ConvexPlanarLoop,
        /// 有向截线的两个端点。
        section: [XYZ<f32>; 2],
    },
}

/// 平面面域分裂错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarSplitError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 顶点少于三个。
    TooFewVertices,
    /// 输入包含非有限坐标。
    NonFiniteGeometry,
    /// 顶点不位于声明平面内。
    NonPlanarLoop,
    /// 相邻顶点形成退化边。
    DegenerateEdge,
    /// 外环不是凸环，需要通用面域布置算法。
    NonConvexLoop,
    /// 分裂产生的截线拓扑不完整。
    DegenerateIntersection,
}

impl fmt::Display for PlanarSplitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "平面分裂容差必须是有限正数",
            Self::TooFewVertices => "平面外环至少需要三个顶点",
            Self::NonFiniteGeometry => "平面外环包含非有限坐标",
            Self::NonPlanarLoop => "外环顶点不位于声明平面内",
            Self::DegenerateEdge => "平面外环包含退化边",
            Self::NonConvexLoop => "当前精确分裂器只接受凸平面外环",
            Self::DegenerateIntersection => "平面分裂没有形成唯一有效截线",
        };
        formatter.write_str(message)
    }
}

/// 使用无限平面分裂一个凸平面外环。
pub fn split_convex_planar_loop(
    face: &ConvexPlanarLoop,
    splitter: ExactPlane,
    tolerance: f32,
) -> Result<PlanarSplitResult, PlanarSplitError> {
    validate_tolerance(tolerance)?;
    let distances = face
        .vertices
        .iter()
        .map(|point| splitter.signed_distance(*point))
        .collect::<Vec<_>>();
    let has_positive = distances.iter().any(|distance| *distance > tolerance);
    let has_negative = distances.iter().any(|distance| *distance < -tolerance);
    if !has_positive && !has_negative {
        return Ok(PlanarSplitResult::Coplanar(face.clone()));
    }
    if !has_negative {
        return Ok(PlanarSplitResult::Positive(face.clone()));
    }
    if !has_positive {
        return Ok(PlanarSplitResult::Negative(face.clone()));
    }

    let mut positive = Vec::new();
    let mut negative = Vec::new();
    let mut section = Vec::new();
    for index in 0..face.vertices.len() {
        let next = (index + 1) % face.vertices.len();
        let current_point = face.vertices[index];
        let next_point = face.vertices[next];
        let current_distance = distances[index];
        let next_distance = distances[next];

        if current_distance >= -tolerance {
            push_unique(&mut positive, current_point, tolerance);
        }
        if current_distance <= tolerance {
            push_unique(&mut negative, current_point, tolerance);
        }
        if current_distance.abs() <= tolerance {
            push_unique(&mut section, current_point, tolerance);
        }
        if (current_distance > tolerance && next_distance < -tolerance)
            || (current_distance < -tolerance && next_distance > tolerance)
        {
            let parameter = current_distance / (current_distance - next_distance);
            let point = current_point + (next_point - current_point) * parameter;
            push_unique(&mut positive, point, tolerance);
            push_unique(&mut negative, point, tolerance);
            push_unique(&mut section, point, tolerance);
        }
    }
    remove_closing_duplicate(&mut positive, tolerance);
    remove_closing_duplicate(&mut negative, tolerance);
    if section.len() != 2 {
        return Err(PlanarSplitError::DegenerateIntersection);
    }
    let positive = ConvexPlanarLoop::new(positive, face.plane, tolerance)?;
    let negative = ConvexPlanarLoop::new(negative, face.plane, tolerance)?;
    Ok(PlanarSplitResult::Split {
        positive,
        negative,
        section: [section[0], section[1]],
    })
}

fn is_convex(vertices: &[XYZ<f32>], normal: XYZ<f32>, tolerance: f32) -> bool {
    let mut orientation = 0.0_f32;
    for index in 0..vertices.len() {
        let a = vertices[index];
        let b = vertices[(index + 1) % vertices.len()];
        let c = vertices[(index + 2) % vertices.len()];
        let turn = dot(cross(b - a, c - b), normal);
        if turn.abs() <= tolerance {
            continue;
        }
        if orientation == 0.0 {
            orientation = turn.signum();
        } else if turn.signum() != orientation {
            return false;
        }
    }
    orientation != 0.0
}

fn push_unique(points: &mut Vec<XYZ<f32>>, point: XYZ<f32>, tolerance: f32) {
    if points
        .last()
        .is_none_or(|last| distance(*last, point) > tolerance)
    {
        points.push(point);
    }
}

fn remove_closing_duplicate(points: &mut Vec<XYZ<f32>>, tolerance: f32) {
    if points.len() > 1 && distance(points[0], points[points.len() - 1]) <= tolerance {
        points.pop();
    }
}

fn validate_tolerance(tolerance: f32) -> Result<(), PlanarSplitError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        Ok(())
    } else {
        Err(PlanarSplitError::InvalidTolerance)
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn distance(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    let delta = a - b;
    dot(delta, delta).sqrt()
}

fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
