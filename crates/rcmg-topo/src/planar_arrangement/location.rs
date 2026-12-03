//! 基于曲线参数区间的面、边界和外部点定位。

use alloc::collections::BTreeMap;

use super::geometry::{
    CurveLookup, cycle_polyline, distance_to_polyline, edge_polyline, point_in_polygon,
};
use super::types::{PlanarArrangement, PlanarArrangementCurve, PlanarCurveInput};

/// 平面点相对于 Arrangement 的定位结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarPointLocation {
    /// 位于全部有界面之外。
    Outside,
    /// 位于指定半边代表的无向曲线段上。
    Boundary {
        /// 代表命中无向边的规范半边索引。
        half_edge: usize,
    },
    /// 位于指定原子有界面内部。
    Face {
        /// 命中的原子有界面索引。
        face: usize,
    },
}

/// 使用调用方曲线快照定位二维点。
pub fn locate_planar_point<I, C>(
    arrangement: &PlanarArrangement<I>,
    inputs: &[PlanarCurveInput<I, C>],
    point: [f32; 2],
    tolerance: f32,
) -> PlanarPointLocation
where
    I: PartialEq,
    C: PlanarArrangementCurve,
{
    locate(arrangement, inputs, point, tolerance)
}

pub(super) fn locate_planar_point_map<I, C>(
    arrangement: &PlanarArrangement<I>,
    curves: &BTreeMap<I, C>,
    point: [f32; 2],
    tolerance: f32,
) -> PlanarPointLocation
where
    I: Ord,
    C: PlanarArrangementCurve,
{
    locate(arrangement, curves, point, tolerance)
}

fn locate<I, C, L>(
    arrangement: &PlanarArrangement<I>,
    curves: &L,
    point: [f32; 2],
    tolerance: f32,
) -> PlanarPointLocation
where
    C: PlanarArrangementCurve,
    L: CurveLookup<I, C> + ?Sized,
{
    let tolerance = tolerance.max(1.0e-7);
    for (edge_index, edge) in arrangement.half_edges.iter().enumerate() {
        if edge_index > edge.twin {
            continue;
        }
        if let Some(projection) = curves.curve(&edge.source_id).and_then(|curve| {
            curve.project_interval(point, edge.parameter_start, edge.parameter_end, tolerance)
        }) {
            if projection.distance <= tolerance {
                return PlanarPointLocation::Boundary {
                    half_edge: edge_index,
                };
            }
            continue;
        }
        let polyline = edge_polyline(curves, arrangement, edge_index, tolerance * 0.25);
        if distance_to_polyline(point, &polyline) <= tolerance {
            return PlanarPointLocation::Boundary {
                half_edge: edge_index,
            };
        }
    }
    let mut containing = None;
    for (face_index, face) in arrangement.faces.iter().enumerate() {
        let outer = cycle_polyline(curves, arrangement, face.outer_cycle, tolerance * 0.25);
        if !point_in_polygon(point, &outer) {
            continue;
        }
        if face.inner_cycles.iter().any(|cycle| {
            let inner = cycle_polyline(curves, arrangement, *cycle, tolerance * 0.25);
            point_in_polygon(point, &inner)
        }) {
            continue;
        }
        if containing.is_none_or(|current: usize| {
            face.signed_area.abs() < arrangement.faces[current].signed_area.abs()
        }) {
            containing = Some(face_index);
        }
    }
    containing.map_or(PlanarPointLocation::Outside, |face| {
        PlanarPointLocation::Face { face }
    })
}
