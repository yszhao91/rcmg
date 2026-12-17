//! 精确母线旋转曲面的弦高受控网格化。

extern crate alloc;
use super::{TessellationError, TessellationOptions, curve};
use crate::{BRepTopology, CurveGeometry, EdgeOrientation, FaceId, SurfaceGeometry};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;

// 同一组解析直母线旋转面必须按最外轨统一角站。逐面按局部半径取样会撕开共享圆弧。
#[derive(Default)]
pub(super) struct Families(BTreeMap<[u32; 8], f32>);
fn key(o: XYZ<f32>, n: XYZ<f32>, a: f32, b: f32) -> [u32; 8] {
    [o.x, o.y, o.z, n.x, n.y, n.z, a, b].map(f32::to_bits)
}
impl Families {
    pub(super) fn for_face(brep: &BRepTopology, id: FaceId) -> Self {
        if brep
            .get_face(id)
            .is_some_and(|f| matches!(f.surface, SurfaceGeometry::CurveRevolution { .. }))
        {
            Self::new(brep)
        } else {
            Self::default()
        }
    }
    pub(super) fn new(brep: &BRepTopology) -> Self {
        let mut result = Self::default();
        for face in &brep.faces {
            if let SurfaceGeometry::CurveRevolution {
                profile: CurveGeometry::Line { start, end },
                profile_parameter_range: (0., 1.),
                axis_origin,
                axis_direction,
                start_angle,
                end_angle,
            } = face.surface
                && let Some(n) = normalized(axis_direction)
            {
                let max = result
                    .0
                    .entry(key(axis_origin, axis_direction, start_angle, end_angle))
                    .or_default();
                *max = max
                    .max(radial_distance(start, axis_origin, n))
                    .max(radial_distance(end, axis_origin, n));
            }
        }
        result
    }
}

// 轴点不生成零长圆边。只对起始母线及末端反向母线匹配的有界面锁定存储顶点。
fn ends(brep: &BRepTopology, id: FaceId, start: XYZ<f32>, end: XYZ<f32>) -> Option<[XYZ<f32>; 2]> {
    let face = brep.get_face(id)?;
    let SurfaceGeometry::CurveRevolution {
        axis_origin,
        axis_direction,
        end_angle,
        ..
    } = face.surface
    else {
        return None;
    };
    // 只锁定小于整周的有界转角，整周的首尾重合不代表母线端点落在轴上。
    if end_angle.abs() >= core::f32::consts::TAU - 1e-6 || !face.inner_loops.is_empty() {
        return None;
    }
    let axis = normalized(axis_direction)?;
    let edges = &brep.get_loop(face.outer_loop)?.edges;
    if !(3..=4).contains(&edges.len()) {
        return None;
    }
    let first = brep.get_edge(edges[0].edge_id)?;
    let point = |v| brep.get_vertex(v).map(|v| v.point);
    if edges[0].orientation != EdgeOrientation::Forward
        || point(first.start_vertex)? != start
        || point(first.end_vertex)? != end
    {
        return None;
    }
    for edge in edges.iter().skip(1) {
        let e = brep.get_edge(edge.edge_id)?;
        if edge.orientation == EdgeOrientation::Reversed
            && matches!(e.curve, CurveGeometry::Line { .. })
        {
            let targets = [
                brep.get_vertex(e.start_vertex)?,
                brep.get_vertex(e.end_vertex)?,
            ];
            if [start, end].into_iter().zip(targets).all(|(p, v)| {
                let expected = rotate(p, axis_origin, axis, end_angle);
                let rounding = 8. * f32::EPSILON * (p.length() + axis_origin.length());
                (expected - v.point).length() <= v.tolerance.max(rounding)
                    && (p != v.point
                        || radial_distance(p, axis_origin, axis) <= v.tolerance.max(rounding))
            }) {
                return Some(targets.map(|v| v.point));
            }
        }
    }
    None
}

pub(super) fn tessellate(
    brep: &BRepTopology,
    id: FaceId,
    families: &Families,
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    let face = brep
        .get_face(id)
        .ok_or(TessellationError::InvalidTopology("旋转面不存在"))?;
    let SurfaceGeometry::CurveRevolution {
        ref profile,
        profile_parameter_range: range,
        axis_origin,
        axis_direction,
        start_angle,
        end_angle,
    } = face.surface
    else {
        return Err(TessellationError::InvalidTopology("解析旋转面类型无效"));
    };
    let mut boundary = None;
    let mut family_radius: f32 = 0.;
    if let CurveGeometry::Line { start, end } = *profile
        && range == (0., 1.)
        && start_angle == 0.
    {
        boundary = ends(brep, id, start, end);
        family_radius = families
            .0
            .get(&key(axis_origin, axis_direction, start_angle, end_angle))
            .copied()
            .unwrap_or(0.);
    }
    let axis =
        normalized(axis_direction).ok_or(TessellationError::InvalidTopology("旋转轴退化"))?;
    let profile = if let CurveGeometry::Line { start, end } = *profile
        && boundary.is_some()
    {
        alloc::vec![start, end]
    } else {
        curve::sample_curve(profile, range, options)?
    };
    if profile.len() < 2 {
        return Err(TessellationError::InvalidTrim("旋转母线退化"));
    }
    let sweep = end_angle - start_angle;
    if !sweep.is_finite() || sweep.abs() <= 1.0e-7 {
        return Err(TessellationError::InvalidTrim("旋转角退化"));
    }
    let radius = profile
        .iter()
        .map(|point| radial_distance(*point, axis_origin, axis))
        .fold(0.0_f32, f32::max);
    if radius <= options.chord_tolerance && boundary.is_none() {
        return Ok(Vec::new());
    }
    let radius = radius.max(family_radius);
    let cosine = (1.0 - options.chord_tolerance / radius).clamp(-1.0, 1.0);
    let angular_limit = (2.0 * cosine.acos()).max(1.0e-4);
    let budget = (1_usize << options.max_curve_depth.min(12)).max(8);
    let steps = ((sweep.abs() / angular_limit).ceil() as usize).clamp(1, budget);
    let mut output = Vec::with_capacity((profile.len() - 1) * steps * 2);
    for pair in profile.windows(2) {
        for step in 0..steps {
            let at = |index: usize, k: usize| {
                if let Some(ends) = boundary {
                    if k == 0 || pair[index] == ends[index] {
                        return pair[index];
                    }
                    if k == steps {
                        return ends[index];
                    }
                }
                rotate(
                    pair[index],
                    axis_origin,
                    axis,
                    start_angle + sweep * k as f32 / steps as f32,
                )
            };
            let (a0, b0, a1, b1) = (at(0, step), at(1, step), at(0, step + 1), at(1, step + 1));
            if sweep > 0.0 {
                push(&mut output, [a0, b0, b1]);
                push(&mut output, [a0, b1, a1]);
            } else {
                push(&mut output, [a0, b1, b0]);
                push(&mut output, [a0, a1, b1]);
            }
        }
    }
    Ok(output)
}

fn push(output: &mut Vec<[XYZ<f32>; 3]>, value: [XYZ<f32>; 3]) {
    if (value[1] - value[0]).cross(value[2] - value[0]).length() > 1.0e-10 {
        output.push(value);
    }
}
fn radial_distance(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>) -> f32 {
    let value = point - origin;
    (value - axis * value.dot(axis)).length()
}
fn rotate(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let value = point - origin;
    origin
        + value * angle.cos()
        + axis.cross(value) * angle.sin()
        + axis * value.dot(axis) * (1.0 - angle.cos())
}
fn normalized(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let size = value.length();
    (size > 1.0e-12).then(|| value / size)
}
