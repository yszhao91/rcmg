//! 面组装与点定位共享的自适应曲线几何近似。

use alloc::{collections::BTreeMap, vec, vec::Vec};

use super::types::{PlanarArrangement, PlanarArrangementCurve, PlanarBounds2D, PlanarCurveInput};

const MAX_SUBDIVISION_DEPTH: usize = 14;

/// 一次参数曲线细分共享的只读策略与有序输出。
struct CurveSubdivision<'a, C> {
    curve: &'a C,
    tolerance: f32,
    output: &'a mut Vec<[f32; 2]>,
}

pub(super) trait CurveLookup<I, C> {
    fn curve(&self, source_id: &I) -> Option<&C>;
}

impl<I: PartialEq, C> CurveLookup<I, C> for [PlanarCurveInput<I, C>] {
    fn curve(&self, source_id: &I) -> Option<&C> {
        self.iter()
            .find(|input| &input.source_id == source_id)
            .map(|input| &input.curve)
    }
}

impl<I: Ord, C> CurveLookup<I, C> for BTreeMap<I, C> {
    fn curve(&self, source_id: &I) -> Option<&C> {
        self.get(source_id)
    }
}

pub(super) fn cycle_polyline<I, C, L>(
    curves: &L,
    arrangement: &PlanarArrangement<I>,
    cycle: usize,
    tolerance: f32,
) -> Vec<[f32; 2]>
where
    C: PlanarArrangementCurve,
    L: CurveLookup<I, C> + ?Sized,
{
    let mut points = Vec::new();
    for edge in &arrangement.cycles[cycle].half_edge_ids {
        let edge_points = edge_polyline(curves, arrangement, *edge, tolerance);
        let skip = usize::from(!points.is_empty());
        points.extend(edge_points.into_iter().skip(skip));
    }
    points
}

pub(super) fn edge_polyline<I, C, L>(
    curves: &L,
    arrangement: &PlanarArrangement<I>,
    edge_index: usize,
    tolerance: f32,
) -> Vec<[f32; 2]>
where
    C: PlanarArrangementCurve,
    L: CurveLookup<I, C> + ?Sized,
{
    let edge = &arrangement.half_edges[edge_index];
    let Some(curve) = curves.curve(&edge.source_id) else {
        return vec![
            arrangement.nodes[edge.origin].point,
            arrangement.nodes[edge.target].point,
        ];
    };
    let first = curve.point(edge.parameter_start);
    let second = curve.point(edge.parameter_end);
    let mut points = vec![first];
    let mut subdivision = CurveSubdivision {
        curve,
        tolerance: tolerance.max(1.0e-7),
        output: &mut points,
    };
    subdivide(
        &mut subdivision,
        edge.parameter_start,
        edge.parameter_end,
        first,
        second,
        0,
    );
    points
}

fn subdivide<C: PlanarArrangementCurve>(
    subdivision: &mut CurveSubdivision<'_, C>,
    first_parameter: f32,
    second_parameter: f32,
    first: [f32; 2],
    second: [f32; 2],
    depth: usize,
) {
    let span = second_parameter - first_parameter;
    let quarter_parameter = first_parameter + span * 0.25;
    let middle_parameter = first_parameter + span * 0.5;
    let three_quarter_parameter = first_parameter + span * 0.75;
    let quarter = subdivision.curve.point(quarter_parameter);
    let middle = subdivision.curve.point(middle_parameter);
    let three_quarter = subdivision.curve.point(three_quarter_parameter);
    let deviation = distance_to_segment(quarter, first, second)
        .max(distance_to_segment(middle, first, second))
        .max(distance_to_segment(three_quarter, first, second));
    if depth >= MAX_SUBDIVISION_DEPTH || deviation <= subdivision.tolerance {
        subdivision.output.push(second);
        return;
    }
    subdivide(
        subdivision,
        first_parameter,
        middle_parameter,
        first,
        middle,
        depth + 1,
    );
    subdivide(
        subdivision,
        middle_parameter,
        second_parameter,
        middle,
        second,
        depth + 1,
    );
}

pub(super) fn bounds(points: &[[f32; 2]]) -> PlanarBounds2D {
    let Some(first) = points.first().copied() else {
        return PlanarBounds2D::default();
    };
    let mut minimum = first;
    let mut maximum = first;
    for point in points.iter().skip(1) {
        minimum[0] = minimum[0].min(point[0]);
        minimum[1] = minimum[1].min(point[1]);
        maximum[0] = maximum[0].max(point[0]);
        maximum[1] = maximum[1].max(point[1]);
    }
    PlanarBounds2D { minimum, maximum }
}

pub(super) fn point_in_polygon(point: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    // 原私有bool仍是兼容查询，不把invalid曲线派生数据的false称作认证Outside。
    // 有限f32的方向查询由唯一内核认证，保原半开EvenOdd边界；
    // locate的checked错误向上传递属于独立合同，不在此处复制第二套判定。
    rcmg_geometry::winding_number(
        point.map(f64::from),
        polygon.iter().map(|p| p.map(f64::from)),
    )
    .is_ok_and(|result| result.count & 1 != 0)
}

pub(super) fn distance_to_polyline(point: [f32; 2], polyline: &[[f32; 2]]) -> f32 {
    polyline
        .windows(2)
        .map(|segment| distance_to_segment(point, segment[0], segment[1]))
        .fold(f32::INFINITY, f32::min)
}

pub(super) fn distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    ((first[0] - second[0]).powi(2) + (first[1] - second[1]).powi(2)).sqrt()
}

fn distance_to_segment(point: [f32; 2], first: [f32; 2], second: [f32; 2]) -> f32 {
    let direction = [second[0] - first[0], second[1] - first[1]];
    let length_squared = direction[0] * direction[0] + direction[1] * direction[1];
    if length_squared <= f32::EPSILON {
        return distance(point, first);
    }
    let projection = (((point[0] - first[0]) * direction[0]
        + (point[1] - first[1]) * direction[1])
        / length_squared)
        .clamp(0.0, 1.0);
    distance(
        point,
        [
            first[0] + direction[0] * projection,
            first[1] + direction[1] * projection,
        ],
    )
}
