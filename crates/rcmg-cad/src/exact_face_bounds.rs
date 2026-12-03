//! 精确 B-Rep 修剪面的保守三维包围盒与宽相判定。

mod analytic;
pub(crate) use analytic::bounded_line_arc_face_bounds;

use rcmg_core::XYZ;
use rcmg_geometry::AABB;
use rcmg_topo::{BRepTopology, CurveGeometry, FaceId, evaluate_curve};

#[derive(Debug, Clone, Copy)]
pub(crate) struct FaceBounds {
    minimum: XYZ<f32>,
    maximum: XYZ<f32>,
}

impl FaceBounds {
    #[cfg(test)]
    pub(crate) fn from_min_max(minimum: XYZ<f32>, maximum: XYZ<f32>) -> Self {
        Self { minimum, maximum }
    }

    pub(crate) fn aabb(self) -> AABB {
        AABB::from_min_max(self.minimum, self.maximum)
    }

    /// 合并两个已认证的保守包围盒。
    pub(crate) fn union(self, other: Self) -> Self {
        Self {
            minimum: XYZ::new(
                self.minimum.x.min(other.minimum.x),
                self.minimum.y.min(other.minimum.y),
                self.minimum.z.min(other.minimum.z),
            ),
            maximum: XYZ::new(
                self.maximum.x.max(other.maximum.x),
                self.maximum.y.max(other.maximum.y),
                self.maximum.z.max(other.maximum.z),
            ),
        }
    }

    /// 判断点是否位于按几何容差扩张后的包围盒内。
    pub(crate) fn contains(self, point: XYZ<f32>, tolerance: f32) -> bool {
        point.x >= self.minimum.x - tolerance
            && point.x <= self.maximum.x + tolerance
            && point.y >= self.minimum.y - tolerance
            && point.y <= self.maximum.y + tolerance
            && point.z >= self.minimum.z - tolerance
            && point.z <= self.maximum.z + tolerance
    }

    /// 返回包围盒最短轴方向，优先用于减少射线穿越的候选面数量。
    pub(crate) fn shortest_axis(self) -> XYZ<f32> {
        let extent = self.maximum - self.minimum;
        if extent.x <= extent.y && extent.x <= extent.z {
            XYZ::new(1.0, 0.0, 0.0)
        } else if extent.y <= extent.z {
            XYZ::new(0.0, 1.0, 0.0)
        } else {
            XYZ::new(0.0, 0.0, 1.0)
        }
    }
}

pub(crate) fn face_bounds(topology: &BRepTopology, face_id: FaceId) -> Option<FaceBounds> {
    let face = topology.faces.get(face_id.0)?;
    let mut bounds = None;
    for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        for occurrence in &topology.loops.get(loop_id.0)?.edges {
            let edge = topology.edges.get(occurrence.edge_id.0)?;
            include_curve_bounds(&mut bounds, &edge.curve, edge.parameter_range)?;
        }
    }
    bounds
}

/// 返回一段精确 B-Rep 曲线的保守三维包围盒。
///
/// 正权 NURBS 使用完整控制网凸包，虽然可能偏宽，但不会漏掉真实曲线；无法证明
/// 保守性的曲线类型返回 `None`，调用方必须回退到完整候选集合。
pub(crate) fn curve_bounds_aabb(curve: &CurveGeometry, range: (f32, f32)) -> Option<AABB> {
    let mut bounds = None;
    include_curve_bounds(&mut bounds, curve, range)?;
    let bounds = bounds?;
    let scale = [
        bounds.minimum.x,
        bounds.minimum.y,
        bounds.minimum.z,
        bounds.maximum.x,
        bounds.maximum.y,
        bounds.maximum.z,
    ]
    .into_iter()
    .map(f32::abs)
    .fold(1.0_f32, f32::max);
    Some(AABB::from_min_max(bounds.minimum, bounds.maximum).expand(scale * f32::EPSILON * 32.0))
}

fn include_curve_bounds(
    bounds: &mut Option<FaceBounds>,
    curve: &CurveGeometry,
    range: (f32, f32),
) -> Option<()> {
    match curve {
        CurveGeometry::Line { .. } => {
            include_point(bounds, evaluate_curve(curve, range.0));
            include_point(bounds, evaluate_curve(curve, range.1));
        }
        CurveGeometry::Arc { center, radius, .. } => include_oriented_arc(
            bounds,
            *center,
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            *radius,
            range,
        ),
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            ..
        } => {
            let x = reference_direction.normalize();
            let y = normal.normalize().cross(x).normalize();
            if !finite(x) || !finite(y) {
                return None;
            }
            include_oriented_arc(bounds, *center, x, y, *radius, range);
        }
        CurveGeometry::Nurbs(curve) => {
            // 正权 NURBS 位于控制点凸包内；子区间暂沿用完整控制网以保持保守。
            if curve
                .weights()
                .iter()
                .any(|weight| *weight <= 0.0 || !weight.is_finite())
            {
                return None;
            }
            for point in curve.control_points() {
                include_point(bounds, *point);
            }
        }
        CurveGeometry::LoftRail { section_points, .. } => {
            for point in section_points {
                include_point(bounds, *point);
            }
        }
        CurveGeometry::SweepRail { .. } => return None,
    }
    Some(())
}

fn include_oriented_arc(
    bounds: &mut Option<FaceBounds>,
    center: XYZ<f32>,
    x: XYZ<f32>,
    y: XYZ<f32>,
    radius: f32,
    range: (f32, f32),
) {
    include_point(bounds, arc_point(center, x, y, radius, range.0));
    include_point(bounds, arc_point(center, x, y, radius, range.1));
    for (x_component, y_component) in [(x.x, y.x), (x.y, y.y), (x.z, y.z)] {
        if x_component == 0.0 && y_component == 0.0 {
            continue;
        }
        let maximum = y_component.atan2(x_component);
        for parameter in [maximum, maximum + core::f32::consts::PI] {
            if parameter_in_periodic_range(parameter, range) {
                let lifted = lift_near(parameter, (range.0 + range.1) * 0.5);
                include_point(bounds, arc_point(center, x, y, radius, lifted));
            }
        }
    }
}

fn parameter_in_periodic_range(parameter: f32, range: (f32, f32)) -> bool {
    if (range.1 - range.0).abs() >= core::f32::consts::TAU {
        return true;
    }
    let lifted = lift_near(parameter, (range.0 + range.1) * 0.5);
    lifted >= range.0.min(range.1) && lifted <= range.0.max(range.1)
}

fn lift_near(parameter: f32, reference: f32) -> f32 {
    parameter + ((reference - parameter) / core::f32::consts::TAU).round() * core::f32::consts::TAU
}

fn arc_point(center: XYZ<f32>, x: XYZ<f32>, y: XYZ<f32>, radius: f32, parameter: f32) -> XYZ<f32> {
    center + x * (radius * parameter.cos()) + y * (radius * parameter.sin())
}

fn include_point(bounds: &mut Option<FaceBounds>, point: XYZ<f32>) {
    match bounds {
        Some(bounds) => {
            bounds.minimum.x = bounds.minimum.x.min(point.x);
            bounds.minimum.y = bounds.minimum.y.min(point.y);
            bounds.minimum.z = bounds.minimum.z.min(point.z);
            bounds.maximum.x = bounds.maximum.x.max(point.x);
            bounds.maximum.y = bounds.maximum.y.max(point.y);
            bounds.maximum.z = bounds.maximum.z.max(point.z);
        }
        None => {
            *bounds = Some(FaceBounds {
                minimum: point,
                maximum: point,
            });
        }
    }
}

fn finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

#[cfg(test)]
#[path = "exact_face_bounds/tests.rs"]
mod tests;
