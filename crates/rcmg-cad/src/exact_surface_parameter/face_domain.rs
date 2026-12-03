//! 修剪面参数域分类。

use super::*;

/// 已解包的解析曲面参数面域。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactSurfaceParameterFace {
    /// 外环参数点。
    pub outer: Vec<[f32; 2]>,
    /// 孔洞参数环。
    pub holes: Vec<Vec<[f32; 2]>>,
    /// U 方向周期。
    pub u_period: f32,
}

impl ExactSurfaceParameterFace {
    /// 从三维拓扑环投影并构造周期连续的参数面域。
    pub fn from_world_loops(
        surface: ExactAnalyticSurface,
        outer: &[XYZ<f32>],
        holes: &[Vec<XYZ<f32>>],
        tolerance: f32,
    ) -> Result<Self, ExactSurfaceParameterError> {
        if outer.len() < 3 || holes.iter().any(|hole| hole.len() < 3) {
            return Err(ExactSurfaceParameterError::InvalidLoop);
        }
        let period = surface.u_period();
        let outer = project_loop(surface, outer, period, tolerance)?;
        let holes = holes
            .iter()
            .map(|hole| project_loop(surface, hole, period, tolerance))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            outer,
            holes,
            u_period: period,
        })
    }

    /// 判断原生参数点是否位于外环内且不在孔洞中。
    pub fn contains(&self, uv: [f32; 2], tolerance: f32) -> bool {
        let adjusted = adjust_near_loop(uv, &self.outer, self.u_period);
        if !point_in_loop(adjusted, &self.outer, tolerance) {
            return false;
        }
        !self.holes.iter().any(|hole| {
            let hole_point = adjust_near_loop(adjusted, hole, self.u_period);
            point_in_loop(hole_point, hole, tolerance)
        })
    }
}

fn project_loop(
    surface: ExactAnalyticSurface,
    points: &[XYZ<f32>],
    period: f32,
    tolerance: f32,
) -> Result<Vec<[f32; 2]>, ExactSurfaceParameterError> {
    let mut result: Vec<[f32; 2]> = Vec::with_capacity(points.len());
    for point in points {
        let mut uv = surface.project(*point, tolerance)?;
        if let Some(previous) = result.last() {
            uv[0] = unwrap_near(uv[0], previous[0], period);
        }
        result.push(uv);
    }
    Ok(result)
}

fn unwrap_near(value: f32, reference: f32, period: f32) -> f32 {
    crate::exact_parameter_geometry::unwrap_periodic_near(value, reference, period)
}

fn adjust_near_loop(value: [f32; 2], boundary: &[[f32; 2]], period: f32) -> [f32; 2] {
    if period <= 0.0 {
        return value;
    }
    let center_u = boundary.iter().map(|point| point[0]).sum::<f32>() / boundary.len() as f32;
    [unwrap_near(value[0], center_u, period), value[1]]
}

fn point_in_loop(point: [f32; 2], boundary: &[[f32; 2]], tolerance: f32) -> bool {
    let mut inside = false;
    for index in 0..boundary.len() {
        let a = boundary[index];
        let b = boundary[(index + 1) % boundary.len()];
        if point_segment_distance(point, a, b) <= tolerance {
            return true;
        }
        if (a[1] > point[1]) != (b[1] > point[1]) {
            let crossing = a[0] + (point[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            if crossing > point[0] {
                inside = !inside;
            }
        }
    }
    inside
}

fn point_segment_distance(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let edge = [end[0] - start[0], end[1] - start[1]];
    let length_squared = edge[0] * edge[0] + edge[1] * edge[1];
    if length_squared <= f32::EPSILON {
        return ((point[0] - start[0]).powi(2) + (point[1] - start[1]).powi(2)).sqrt();
    }
    let parameter = (((point[0] - start[0]) * edge[0] + (point[1] - start[1]) * edge[1])
        / length_squared)
        .clamp(0.0, 1.0);
    let nearest = [
        start[0] + edge[0] * parameter,
        start[1] + edge[1] * parameter,
    ];
    ((point[0] - nearest[0]).powi(2) + (point[1] - nearest[1]).powi(2)).sqrt()
}
