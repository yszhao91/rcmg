//! 精确布尔窄相位使用的解析求交基础。

use core::fmt;
use rcmg_core::XYZ;

/// 归一化平面方程 `normal · point = offset`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactPlane {
    /// 平面上一点。
    pub origin: XYZ<f32>,
    /// 单位法向。
    pub normal: XYZ<f32>,
    /// 方程右侧常数。
    pub offset: f32,
}

impl ExactPlane {
    /// 从原点和两个参数方向创建平面。
    pub fn from_frame(
        origin: XYZ<f32>,
        u: XYZ<f32>,
        v: XYZ<f32>,
        tolerance: f32,
    ) -> Result<Self, ExactIntersectionError> {
        validate_tolerance(tolerance)?;
        if !finite(origin) || !finite(u) || !finite(v) {
            return Err(ExactIntersectionError::NonFiniteGeometry);
        }
        let raw = cross(u, v);
        let length = magnitude(raw);
        if length <= tolerance {
            return Err(ExactIntersectionError::DegeneratePlane);
        }
        let normal = raw / length;
        Ok(Self {
            origin,
            normal,
            offset: dot(normal, origin),
        })
    }

    /// 返回点到平面的有符号距离。
    pub fn signed_distance(&self, point: XYZ<f32>) -> f32 {
        dot(self.normal, point) - self.offset
    }

    /// 按容差分类一个点。
    pub fn classify_point(&self, point: XYZ<f32>, tolerance: f32) -> PointPlaneRelation {
        let distance = self.signed_distance(point);
        if distance > tolerance {
            PointPlaneRelation::Positive
        } else if distance < -tolerance {
            PointPlaneRelation::Negative
        } else {
            PointPlaneRelation::OnPlane
        }
    }
}

/// 点相对于有向平面的关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointPlaneRelation {
    /// 位于法向正侧。
    Positive,
    /// 位于法向负侧。
    Negative,
    /// 位于容差带内。
    OnPlane,
}

/// 两个平面的解析关系。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlanePlaneIntersection {
    /// 两个平面重合。
    Coincident,
    /// 两个平面平行但不重合。
    Parallel,
    /// 两平面的无限交线。
    Line(ExactLine),
}

/// 三维参数直线 `origin + direction * t`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactLine {
    /// 直线上的稳定原点。
    pub origin: XYZ<f32>,
    /// 单位方向。
    pub direction: XYZ<f32>,
}

impl ExactLine {
    /// 求参数位置对应的点。
    pub fn point_at(&self, parameter: f32) -> XYZ<f32> {
        self.origin + self.direction * parameter
    }
}

/// 直线与平面的解析关系。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LinePlaneIntersection {
    /// 直线完全位于平面内。
    Contained,
    /// 直线平行于平面且不相交。
    Parallel,
    /// 唯一交点及其直线参数。
    Point {
        /// 直线参数。
        parameter: f32,
        /// 三维交点。
        position: XYZ<f32>,
    },
}

/// 线段与平面的解析关系。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SegmentPlaneIntersection {
    /// 线段完全位于平面内。
    Contained,
    /// 线段不穿过平面。
    Disjoint,
    /// 唯一交点及归一化线段参数。
    Point {
        /// `0..=1` 内的线段参数。
        parameter: f32,
        /// 三维交点。
        position: XYZ<f32>,
    },
}

/// 解析求交错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactIntersectionError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 输入包含非有限坐标。
    NonFiniteGeometry,
    /// 平面参数方向退化或共线。
    DegeneratePlane,
    /// 直线方向退化。
    DegenerateLine,
}

impl fmt::Display for ExactIntersectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "求交容差必须是有限正数",
            Self::NonFiniteGeometry => "求交输入包含非有限坐标",
            Self::DegeneratePlane => "平面参数方向退化或共线",
            Self::DegenerateLine => "直线方向退化",
        };
        formatter.write_str(message)
    }
}

/// 计算两个无限平面的解析交集。
pub fn intersect_planes(
    first: ExactPlane,
    second: ExactPlane,
    tolerance: f32,
) -> Result<PlanePlaneIntersection, ExactIntersectionError> {
    use rcmg_geometry::intersection::{
        PlanePlaneError, PlanePlaneRelation, plane_plane_equations_checked,
    };
    validate_tolerance(tolerance)?;
    if !finite(first.origin) || !finite(second.origin) {
        return Err(ExactIntersectionError::NonFiniteGeometry);
    }
    // 领域合同的offset是权威方程常数，不能因复用公共核重新由origin计算。
    // 旧入口的一个tolerance兼任两种阈值；这里显式传递，正弦最多为1。
    let relation = plane_plane_equations_checked(
        (first.normal, first.offset),
        (second.normal, second.offset),
        tolerance,
        tolerance.min(1.0),
    )
    .map_err(|error| match error {
        PlanePlaneError::InvalidTolerance => ExactIntersectionError::InvalidTolerance,
        PlanePlaneError::DegenerateNormal => ExactIntersectionError::DegeneratePlane,
        PlanePlaneError::NonFiniteGeometry | PlanePlaneError::NonFiniteResult => {
            ExactIntersectionError::NonFiniteGeometry
        }
    })?;
    Ok(match relation {
        PlanePlaneRelation::Coincident => PlanePlaneIntersection::Coincident,
        PlanePlaneRelation::Parallel => PlanePlaneIntersection::Parallel,
        PlanePlaneRelation::Line(line) => PlanePlaneIntersection::Line(ExactLine {
            origin: line.origin,
            direction: line.direction,
        }),
    })
}

/// 计算无限直线与平面的解析交集。
pub fn intersect_line_plane(
    line: ExactLine,
    plane: ExactPlane,
    tolerance: f32,
) -> Result<LinePlaneIntersection, ExactIntersectionError> {
    validate_tolerance(tolerance)?;
    let direction_length = magnitude(line.direction);
    if !finite(line.origin) || !finite(line.direction) {
        return Err(ExactIntersectionError::NonFiniteGeometry);
    }
    if direction_length <= tolerance {
        return Err(ExactIntersectionError::DegenerateLine);
    }
    let denominator = dot(plane.normal, line.direction);
    let distance = plane.signed_distance(line.origin);
    if denominator.abs() <= tolerance {
        return Ok(if distance.abs() <= tolerance {
            LinePlaneIntersection::Contained
        } else {
            LinePlaneIntersection::Parallel
        });
    }
    let parameter = -distance / denominator;
    Ok(LinePlaneIntersection::Point {
        parameter,
        position: line.point_at(parameter),
    })
}

/// 计算闭线段与平面的解析交集。
pub fn intersect_segment_plane(
    start: XYZ<f32>,
    end: XYZ<f32>,
    plane: ExactPlane,
    tolerance: f32,
) -> Result<SegmentPlaneIntersection, ExactIntersectionError> {
    validate_tolerance(tolerance)?;
    if !finite(start) || !finite(end) {
        return Err(ExactIntersectionError::NonFiniteGeometry);
    }
    let start_distance = plane.signed_distance(start);
    let end_distance = plane.signed_distance(end);
    if start_distance.abs() <= tolerance && end_distance.abs() <= tolerance {
        return Ok(SegmentPlaneIntersection::Contained);
    }
    if (start_distance > tolerance && end_distance > tolerance)
        || (start_distance < -tolerance && end_distance < -tolerance)
    {
        return Ok(SegmentPlaneIntersection::Disjoint);
    }
    let denominator = start_distance - end_distance;
    if denominator.abs() <= tolerance {
        return Ok(SegmentPlaneIntersection::Disjoint);
    }
    let parameter = (start_distance / denominator).clamp(0.0, 1.0);
    Ok(SegmentPlaneIntersection::Point {
        parameter,
        position: start + (end - start) * parameter,
    })
}

fn validate_tolerance(tolerance: f32) -> Result<(), ExactIntersectionError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        Ok(())
    } else {
        Err(ExactIntersectionError::InvalidTolerance)
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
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

fn magnitude(value: XYZ<f32>) -> f32 {
    dot(value, value).sqrt()
}
