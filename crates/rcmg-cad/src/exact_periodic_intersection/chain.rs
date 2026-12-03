//! 同一原Circle/parent/strand的整周期有向链证书；不能把任意3D闭圈当参数面内闭圈。
use crate::{
    ExactCircle3, ExactIntersectionCurve3, ExactIntersectionGraph, FaceIntersectionChain,
    IntersectionComponentKind, IntersectionMaterializeError, IntersectionNodeId,
    OrientedIntersectionEdge,
};
use alloc::{collections::BTreeSet, vec, vec::Vec};
use rcmg_scalar::Expansion64;

pub(super) struct RingChain {
    pub edges: Vec<OrientedIntersectionEdge>,
    pub range: (f32, f32),
    pub first: IntersectionNodeId,
    pub circle: ExactCircle3,
    pub single: bool,
}
pub(super) fn prepare(
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
) -> Result<Option<RingChain>, IntersectionMaterializeError> {
    let Some(first) = chain.ordered_edges.first() else {
        return Ok(None);
    };
    let original = graph
        .edges
        .get(first.edge_id.0)
        .ok_or(IntersectionMaterializeError::InvalidComponent)?;
    let ExactIntersectionCurve3::Circle(circle) = original.curve else {
        return Ok(None);
    };
    if chain.ordered_edges.len() == 1 {
        if original.start != original.end {
            return Ok(None);
        }
        return Ok(Some(RingChain {
            edges: vec![*first],
            range: original.parameter_range,
            first: original.start,
            circle,
            single: true,
        }));
    }
    if chain.kind != IntersectionComponentKind::ClosedLoop {
        return Ok(None);
    }
    let mut edges = chain.ordered_edges.clone();
    let mut seen = BTreeSet::new();
    let mut minimum = f32::INFINITY;
    let mut maximum = f32::NEG_INFINITY;
    let mut increasing = None;
    for row in &edges {
        if !seen.insert(row.edge_id) {
            return Err(IntersectionMaterializeError::InvalidComponent);
        }
        let edge = graph
            .edges
            .get(row.edge_id.0)
            .ok_or(IntersectionMaterializeError::InvalidComponent)?;
        if edge.parent_edge != original.parent_edge
            || edge.strand_id != original.strand_id
            || edge.first_face != original.first_face
            || edge.second_face != original.second_face
            || !matches!(&edge.curve,ExactIntersectionCurve3::Circle(value) if *value==circle)
        {
            return Ok(None);
        }
        if edge.first_face != chain.face && edge.second_face != chain.face {
            return Err(IntersectionMaterializeError::FaceMismatch);
        }
        let (a, z) = if row.forward {
            edge.parameter_range
        } else {
            (edge.parameter_range.1, edge.parameter_range.0)
        };
        if !a.is_finite() || !z.is_finite() || a == z {
            return Err(IntersectionMaterializeError::InvalidComponent);
        }
        let sense = z > a;
        if increasing.is_some_and(|v| v != sense) {
            return Ok(None);
        }
        increasing = Some(sense);
        minimum = minimum.min(a).min(z);
        maximum = maximum.max(a).max(z);
    }
    let start = if increasing == Some(true) {
        minimum
    } else {
        maximum
    };
    let at = edges
        .iter()
        .position(|row| {
            let edge = &graph.edges[row.edge_id.0];
            (if row.forward {
                edge.parameter_range.0
            } else {
                edge.parameter_range.1
            }) == start
        })
        .ok_or(IntersectionMaterializeError::InvalidComponent)?;
    edges.rotate_left(at);
    let endpoint = |row: &OrientedIntersectionEdge| {
        let edge = &graph.edges[row.edge_id.0];
        if row.forward {
            (edge.start, edge.end, edge.parameter_range)
        } else {
            (
                edge.end,
                edge.start,
                (edge.parameter_range.1, edge.parameter_range.0),
            )
        }
    };
    for pair in edges.windows(2) {
        let a = endpoint(&pair[0]);
        let z = endpoint(&pair[1]);
        if a.1 != z.0 || a.2.1 != z.2.0 {
            return Ok(None);
        }
    }
    let a = endpoint(&edges[0]);
    let z = endpoint(edges.last().expect("已核非空"));
    if a.0 != z.1 {
        return Ok(None);
    }
    let delta = Expansion64::difference(f64::from(z.2.1), f64::from(a.2.0));
    let period = Expansion64::scalar(f64::from(core::f32::consts::TAU));
    if delta.sub(&period).sign() != 0 && delta.add(&period).sign() != 0 {
        return Ok(None);
    }
    Ok(Some(RingChain {
        edges,
        range: (a.2.0, z.2.1),
        first: a.0,
        circle,
        single: false,
    }))
}
#[cfg(test)]
mod tests;
