//! 有向边界环到原子有界面的组装。

use alloc::{collections::BTreeSet, format, string::String, vec, vec::Vec};
use core::fmt::Display;

use super::geometry::{bounds, cycle_polyline, distance, point_in_polygon};
use super::types::{PlanarArrangement, PlanarArrangementCurve, PlanarCurveInput, PlanarFace};

pub(super) fn assemble_faces<I, C>(
    inputs: &[PlanarCurveInput<I, C>],
    arrangement: &mut PlanarArrangement<I>,
    tolerance: f32,
) where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
{
    let polylines = (0..arrangement.cycles.len())
        .map(|cycle| cycle_polyline(inputs, arrangement, cycle, tolerance))
        .collect::<Vec<_>>();
    for (cycle, polyline) in arrangement.cycles.iter_mut().zip(&polylines) {
        cycle.bounds = bounds(polyline);
    }
    let positive = arrangement
        .cycles
        .iter()
        .enumerate()
        .filter_map(|(index, cycle)| (cycle.signed_area > 0.0).then_some(index))
        .collect::<Vec<_>>();
    let witnesses = polylines
        .iter()
        .enumerate()
        .map(|(index, polyline)| {
            interior_witness(polyline, arrangement.cycles[index].signed_area, tolerance)
        })
        .collect::<Vec<_>>();
    let mut face_by_outer = vec![None; arrangement.cycles.len()];
    for outer in &positive {
        let depth = positive
            .iter()
            .filter(|candidate| {
                arrangement.cycles[**candidate].signed_area
                    > arrangement.cycles[*outer].signed_area + tolerance * tolerance
                    && point_in_polygon(witnesses[*outer], &polylines[**candidate])
            })
            .count();
        let face = arrangement.faces.len();
        face_by_outer[*outer] = Some(face);
        arrangement.faces.push(PlanarFace {
            id: String::new(),
            outer_cycle: *outer,
            inner_cycles: Vec::new(),
            source_ids: Vec::new(),
            signed_area: arrangement.cycles[*outer].signed_area,
            bounds: arrangement.cycles[*outer].bounds,
            nesting_depth: depth,
        });
    }
    for inner in arrangement
        .cycles
        .iter()
        .enumerate()
        .filter_map(|(index, cycle)| (cycle.signed_area < 0.0).then_some(index))
    {
        let parent = positive
            .iter()
            .copied()
            .filter(|outer| {
                !twin_boundary(inner, *outer, arrangement)
                    && arrangement.cycles[*outer].signed_area
                        > arrangement.cycles[inner].signed_area.abs() + tolerance * tolerance
                    && point_in_polygon(witnesses[inner], &polylines[*outer])
            })
            .min_by(|left, right| {
                arrangement.cycles[*left]
                    .signed_area
                    .total_cmp(&arrangement.cycles[*right].signed_area)
            });
        if let Some(face) = parent.and_then(|outer| face_by_outer[outer]) {
            arrangement.faces[face].inner_cycles.push(inner);
            arrangement.faces[face].signed_area += arrangement.cycles[inner].signed_area;
        } else {
            arrangement.unbounded_cycles.push(inner);
        }
    }
    for face_index in 0..arrangement.faces.len() {
        let outer = arrangement.faces[face_index].outer_cycle;
        let inner = arrangement.faces[face_index].inner_cycles.clone();
        let mut sources = arrangement.cycles[outer]
            .source_ids
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        for cycle in &inner {
            sources.extend(arrangement.cycles[*cycle].source_ids.iter().cloned());
        }
        arrangement.faces[face_index].source_ids = sources.into_iter().collect();
        arrangement.faces[face_index].id = stable_face_id(outer, &inner, arrangement);
        arrangement.cycles[outer].face = Some(face_index);
        for cycle in inner {
            arrangement.cycles[cycle].face = Some(face_index);
        }
    }
    for edge in &mut arrangement.half_edges {
        edge.face = edge.cycle.and_then(|cycle| arrangement.cycles[cycle].face);
    }
}

/// 判断两个有向环是否由同一组双生半边构成。
///
/// 同一几何边界会产生方向相反的两个环；父面判断必须从拓扑上排除这对环，
/// 不能依赖正负面积绝对值相等，因为平移曲线的积分会引入微小舍入误差。
fn twin_boundary<I>(first: usize, second: usize, arrangement: &PlanarArrangement<I>) -> bool {
    // 同一cycle里的twin来回枝对净边界贡献为零，只抵消真实半边身份，不比较坐标。
    let effective_twin = |source: usize, target: usize| {
        let mut has_boundary = false;
        for index in &arrangement.cycles[source].half_edge_ids {
            let edge = &arrangement.half_edges[*index];
            let twin = &arrangement.half_edges[edge.twin];
            if edge.cycle != Some(source) || twin.twin != *index {
                return false;
            }
            if twin.cycle == Some(source) {
                continue;
            }
            if twin.cycle != Some(target) {
                return false;
            }
            has_boundary = true;
        }
        has_boundary
    };
    effective_twin(first, second) && effective_twin(second, first)
}

fn interior_witness(points: &[[f32; 2]], signed_area: f32, tolerance: f32) -> [f32; 2] {
    if points.len() < 3 {
        return points.first().copied().unwrap_or([0.0, 0.0]);
    }
    let centroid = polygon_centroid(points);
    if point_in_polygon(centroid, points) {
        return centroid;
    }
    let scale = bounds(points);
    let diagonal = distance(scale.minimum, scale.maximum);
    let offset = (tolerance * 4.0).max(diagonal * 1.0e-5);
    for index in 0..points.len() {
        let first = points[index];
        let second = points[(index + 1) % points.len()];
        let direction = [second[0] - first[0], second[1] - first[1]];
        let length = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
        if length <= f32::EPSILON {
            continue;
        }
        let sign = signed_area.signum();
        let normal = [-direction[1] / length * sign, direction[0] / length * sign];
        let candidate = [
            (first[0] + second[0]) * 0.5 + normal[0] * offset,
            (first[1] + second[1]) * 0.5 + normal[1] * offset,
        ];
        if point_in_polygon(candidate, points) {
            return candidate;
        }
    }
    points[0]
}

fn polygon_centroid(points: &[[f32; 2]]) -> [f32; 2] {
    let mut area_twice = 0.0;
    let mut x = 0.0;
    let mut y = 0.0;
    for index in 0..points.len() {
        let first = points[index];
        let second = points[(index + 1) % points.len()];
        let cross = first[0] * second[1] - second[0] * first[1];
        area_twice += cross;
        x += (first[0] + second[0]) * cross;
        y += (first[1] + second[1]) * cross;
    }
    if area_twice.abs() <= f32::EPSILON {
        let sum = points.iter().fold([0.0, 0.0], |sum, point| {
            [sum[0] + point[0], sum[1] + point[1]]
        });
        return [sum[0] / points.len() as f32, sum[1] / points.len() as f32];
    }
    [x / (3.0 * area_twice), y / (3.0 * area_twice)]
}

fn stable_face_id<I>(outer: usize, inner: &[usize], arrangement: &PlanarArrangement<I>) -> String {
    let mut labels = inner
        .iter()
        .map(|cycle| arrangement.cycles[*cycle].id.as_str())
        .collect::<Vec<_>>();
    labels.sort_unstable();
    let mut hash = 1469598103934665603_u64;
    for label in core::iter::once(arrangement.cycles[outer].id.as_str()).chain(labels) {
        for byte in label.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(1099511628211);
        }
    }
    format!("face_{hash:016x}")
}

#[cfg(test)]
mod tests {
    use alloc::{string::ToString, vec, vec::Vec};

    use super::super::{
        PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput,
        build_planar_arrangement,
    };

    #[derive(Clone)]
    struct Circle {
        center: [f32; 2],
        radius: f32,
    }

    impl PlanarArrangementCurve for Circle {
        fn parameter_range(&self) -> (f32, f32) {
            (0.0, core::f32::consts::TAU)
        }
        fn point(&self, parameter: f32) -> [f32; 2] {
            [
                self.center[0] + self.radius * parameter.cos(),
                self.center[1] + self.radius * parameter.sin(),
            ]
        }
        fn derivative(&self, parameter: f32) -> [f32; 2] {
            [
                -self.radius * parameter.sin(),
                self.radius * parameter.cos(),
            ]
        }
        fn is_closed(&self) -> bool {
            true
        }
        fn intersections(
            &self,
            _other: &Self,
            _tolerance: f32,
        ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError>
        {
            Ok(crate::planar_arrangement::query_fixture_report(
                Vec::new(),
                self.parameter_range(),
                _other.parameter_range(),
            ))
        }
    }

    #[test]
    fn translated_inner_loops_share_the_actual_outer_face() {
        let mut curves = vec![PlanarCurveInput {
            source_id: "outer".to_string(),
            curve: Circle {
                center: [0.0, 0.0],
                radius: 10.0,
            },
        }];
        curves.extend(
            [[-4.0, -4.0], [4.0, -4.0], [4.0, 4.0], [-4.0, 4.0]]
                .into_iter()
                .enumerate()
                .map(|(index, center)| PlanarCurveInput {
                    source_id: format!("hole_{index}"),
                    curve: Circle {
                        center,
                        radius: 0.75,
                    },
                }),
        );

        let arrangement = build_planar_arrangement(&curves, PlanarArrangementOptions::default());
        assert_eq!(arrangement.faces.len(), 5);
        let material = arrangement
            .faces
            .iter()
            .find(|face| face.inner_cycles.len() == 4)
            .expect("外圆材料面必须包含全部四个平移孔");
        assert_eq!(
            arrangement.cycles[material.outer_cycle].source_ids,
            ["outer"]
        );
    }
}
