//! 原生pcurve端点绑定认证；空间接点预算与二维分类带分离。
use super::*;
use alloc::collections::BTreeMap;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_topo::{BRepTopology, EdgeOrientation, FaceId};
#[cfg(test)]
mod tests;

impl FaceParameterization<'_> {
    /// 原线性参数框的轴向空间速度上界；只认证接点，不放宽二维分类边界带。
    fn endpoint_metric(self, tolerance: f32) -> Option<rcmg_topo::PCurveContinuityBudget> {
        let bound = |v: XYZ<f32>| {
            if v.x == 0. && v.y == 0. && v.z == 0. {
                return 0.;
            }
            (((v.x as f64).abs() + (v.y as f64).abs()).next_up() + (v.z as f64).abs()).next_up()
        };
        let speeds = match self.geometry? {
            SurfaceGeometry::Plane(plane) => [bound(plane.u_axis), bound(plane.v_axis)],
            SurfaceGeometry::CurveExtrusion { profile, direction } => {
                let first = match profile {
                    CurveGeometry::Line { start, end } => {
                        // 不先做f32端点差；逐轴扩宽和向外加法保原参数速度上界。
                        let differences = [(start.x, end.x), (start.y, end.y), (start.z, end.z)];
                        differences.into_iter().fold(0., |sum, (a, b)| {
                            let gap = (b as f64 - a as f64).abs();
                            if gap == 0. {
                                sum
                            } else {
                                (sum + gap.next_up()).next_up()
                            }
                        })
                    }
                    CurveGeometry::Arc { radius, .. } if *radius > 0. => (*radius as f64).next_up(),
                    CurveGeometry::CircularArc {
                        normal,
                        reference_direction,
                        radius,
                        ..
                    } if *radius > 0. => {
                        // 复用原求值Owner坐标架；不假定f32归一化后精确单位/正交。
                        let (x, y) = rcmg_topo::tessellation::try_circular_arc_axes(
                            *normal,
                            *reference_direction,
                        )?;
                        ((bound(x) + bound(y)).next_up() * (*radius as f64)).next_up()
                    }
                    _ => return None,
                };
                [first, bound(*direction)]
            }
            _ => return None,
        };
        if speeds.iter().any(|v| !v.is_finite() || *v <= 0.)
            || !tolerance.is_finite()
            || tolerance <= 0.
        {
            return None;
        }
        Some(rcmg_topo::PCurveContinuityBudget {
            parameter_speeds: speeds,
            geometric_tolerance: tolerance as f64,
        })
    }

    /// 只有原面闭环身份及每个原生端点均绑定到同一顶点预算，才允许相邻端点各消费一次误差。
    /// 两个端点分别离原顶点不超过t，因此点对上界为2t；不是扩大单点预算或二维分类带。
    pub(crate) fn certified_continuity_budget(
        self,
        topology: &BRepTopology,
        face_id: FaceId,
        tolerance: f32,
    ) -> Option<rcmg_topo::PCurveContinuityBudget> {
        let endpoint = self.endpoint_metric(tolerance)?;
        let mut maximum_endpoint_limit = endpoint.geometric_tolerance;
        let face = topology.faces.get(face_id.0)?;
        // 原访问器为全表线性find；本次认证只建本面的借用索引，不重复逐边扫描全表。
        // 重复occurrence无证，不任选第一条，也不缓存到可变拓扑之外。
        let mut curves = BTreeMap::new();
        for pcurve in topology.pcurves.iter().filter(|p| p.face_id == face_id) {
            if curves
                .insert((pcurve.loop_id, pcurve.edge_index), pcurve)
                .is_some()
            {
                return None;
            }
        }
        for id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let ring = topology.loops.get(id.0)?;
            if ring.edges.is_empty() {
                return None;
            }
            for (i, occurrence) in ring.edges.iter().enumerate() {
                let edge = topology.edges.get(occurrence.edge_id.0)?;
                let next_occurrence = ring.edges[(i + 1) % ring.edges.len()];
                let next = topology.edges.get(next_occurrence.edge_id.0)?;
                let end = if occurrence.orientation == EdgeOrientation::Forward {
                    edge.end_vertex
                } else {
                    edge.start_vertex
                };
                let start = if next_occurrence.orientation == EdgeOrientation::Forward {
                    next.start_vertex
                } else {
                    next.end_vertex
                };
                if end != start {
                    #[cfg(feature = "std")]
                    if crate::exact_boolean_trace::enabled() {
                        eprintln!(
                            "RCMG continuity identity mismatch: face={face_id:?}, loop={id:?}, at={i}, previous={end:?}, next={start:?}"
                        );
                    }
                    return None;
                }
                let p = curves.get(&(id, i))?;
                if p.parameter_range != edge.parameter_range || p.edge_id != occurrence.edge_id {
                    return None;
                }
                for (parameter, vertex) in [
                    (p.parameter_range.0, edge.start_vertex),
                    (p.parameter_range.1, edge.end_vertex),
                ] {
                    let uv = p.curve.evaluate(parameter).ok()?;
                    let actual = self.evaluate(uv);
                    let point = topology.vertices.get(vertex.0)?.point;
                    // 复用原投影Owner的几何/存储ULP/解析运算预算，不另造epsilon策略。
                    let limit = crate::exact_numeric_tolerance::certified_projection_residual_limit(
                        point, actual, tolerance,
                    );
                    if !limit.is_finite() || limit <= 0. {
                        return None;
                    }
                    if !matches!(
                        classify_point_distance_f32(actual, point, limit),
                        Ok(PointDistanceRelation::Within)
                    ) {
                        #[cfg(feature = "std")]
                        if crate::exact_boolean_trace::enabled() {
                            eprintln!(
                                "RCMG continuity endpoint mismatch: face={face_id:?}, loop={id:?}, at={i}, vertex={vertex:?}, actual={actual:?}, stored={point:?}, budget={limit}"
                            );
                        }
                        return None;
                    }
                    maximum_endpoint_limit = maximum_endpoint_limit.max(limit as f64);
                }
            }
        }
        Some(rcmg_topo::PCurveContinuityBudget {
            geometric_tolerance: 2. * maximum_endpoint_limit,
            ..endpoint
        })
    }
}
