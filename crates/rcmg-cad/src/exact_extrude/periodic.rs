//! 原完整圆支撑的周期侧面；裁剪段不是独立曲面身份，不按近似同曲面合并作者。
use super::types::ExactProfileEdge;
use crate::exact_edge_direction::CanonicalEdgeDirection;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceId, FaceOrientation,
    LoopId, OrientedEdge, ParametricCurve2D, SurfaceGeometry,
};

/// 只借本次已规范化轮廓；不持久化证明、不改变原生支撑或原段范围。
pub(crate) struct FullCircle<'a> {
    edges: &'a [ExactProfileEdge],
    start: f32,
    end: f32,
}

pub(crate) fn certify(edges: &[ExactProfileEdge]) -> Option<FullCircle<'_>> {
    let first = edges.first()?;
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        radius,
        start_angle,
        end_angle,
    } = &first.curve
    else {
        return None;
    };
    // 本片只接原完整周期支持域。部分圆弧、混合支撑或不连续原生范围仍走原逐边路径。
    if !start_angle.is_finite()
        || !end_angle.is_finite()
        || *end_angle - *start_angle != core::f32::consts::TAU
    {
        return None;
    }
    let start = first.parameter_range.0;
    let end = edges.last()?.parameter_range.1;
    if !((start == *start_angle && end == *end_angle)
        || (start == *end_angle && end == *start_angle))
    {
        return None;
    }
    let increasing = end > start;
    for (index, edge) in edges.iter().enumerate() {
        if !matches!(&edge.curve, CurveGeometry::CircularArc {
            center:c, normal:n, reference_direction:x, radius:r, start_angle:a, end_angle:b,
        } if c==center && n==normal && x==reference_direction && r==radius
            && a==start_angle && b==end_angle)
            || !edge.parameter_range.0.is_finite()
            || !edge.parameter_range.1.is_finite()
            || edge.parameter_range.0 == edge.parameter_range.1
            || (edge.parameter_range.1 > edge.parameter_range.0) != increasing
            || (index > 0 && edges[index - 1].parameter_range.1 != edge.parameter_range.0)
        {
            return None;
        }
    }
    Some(FullCircle { edges, start, end })
}

/// 只借原截面构造的规范边/方向列，不重新计算方向或复制拓扑。
pub(super) struct Sections<'a> {
    pub(super) base: &'a [EdgeId],
    pub(super) top: &'a [EdgeId],
    pub(super) directions: &'a [CanonicalEdgeDirection],
}

/// 单缝在同一Face的两个occurrence分别有u=start/end，原pcurve按edge_index区分。
/// extrusion保原任意合法向量，不能把斜向拉伸冒充直圆柱。
pub(super) fn build(
    topology: &mut BRepTopology,
    circle: FullCircle<'_>,
    sections: Sections<'_>,
    seam: EdgeId,
    extrusion: XYZ<f32>,
    reverse_extrusion: bool,
) -> Result<(LoopId, FaceId), &'static str> {
    let Sections {
        base,
        top,
        directions,
    } = sections;
    if base.len() != circle.edges.len() || top.len() != base.len() || directions.len() != base.len()
    {
        return Err("周期侧面原截面维度不一致");
    }
    let mut uses = Vec::with_capacity(2 * base.len() + 2);
    for (&id, direction) in base.iter().zip(directions) {
        let edge = &topology.edges[id.0];
        let occurrence = direction.along_profile(id);
        uses.push((
            occurrence,
            ParametricCurve2D::Line {
                origin: [0., 0.],
                direction: [1., 0.],
            },
            edge.parameter_range,
        ));
    }
    uses.push((
        OrientedEdge::forward(seam),
        ParametricCurve2D::Line {
            origin: [circle.end, 0.],
            direction: [0., 1.],
        },
        (0., 1.),
    ));
    for (&id, direction) in top.iter().zip(directions).rev() {
        let edge = &topology.edges[id.0];
        let occurrence = direction.against_profile(id);
        uses.push((
            occurrence,
            ParametricCurve2D::Line {
                origin: [0., 1.],
                direction: [1., 0.],
            },
            edge.parameter_range,
        ));
    }
    uses.push((
        OrientedEdge::reversed(seam),
        ParametricCurve2D::Line {
            origin: [circle.start, 0.],
            direction: [0., 1.],
        },
        (0., 1.),
    ));
    // 负原生方向须同时翻转Face与Loop：保持原实体有向边贡献，同时规范UV外环。
    let reverse_native = circle.end < circle.start;
    if reverse_native {
        uses.reverse();
        for (edge, _, _) in &mut uses {
            edge.orientation = match edge.orientation {
                EdgeOrientation::Forward => EdgeOrientation::Reversed,
                EdgeOrientation::Reversed => EdgeOrientation::Forward,
            };
        }
    }
    let loop_id = topology.add_loop(true);
    for (edge, _, _) in &uses {
        topology.loops[loop_id.0].add_edge(*edge);
    }
    let face = topology.add_face(
        SurfaceGeometry::CurveExtrusion {
            profile: circle.edges[0].curve.clone(),
            direction: extrusion,
        },
        loop_id,
    );
    if reverse_native != reverse_extrusion {
        topology.faces[face.0].orientation = FaceOrientation::Reversed;
    }
    for (edge_index, (edge, curve, parameter_range)) in uses.into_iter().enumerate() {
        topology.add_pcurve(BRepPCurve {
            face_id: face,
            loop_id,
            edge_index,
            edge_id: edge.edge_id,
            curve,
            parameter_range,
        });
    }
    Ok((loop_id, face))
}
