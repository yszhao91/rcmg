//! 原固定维度闭包的只读投影；不复制几何，不产生第二套遍历。
use super::*;
/// 返回原seed闭包中的原稠密元素，按Vertex至Solid表序；允许重复/祖先后代seed。
/// 只认证引用与容量，不代替流形、native或几何审核；非法seed不返回部分结果。
pub fn exact_brep_seed_closure(
    topology: &BRepTopology,
    seeds: &[ExactTopologyEntity],
    max_entries: usize,
) -> Result<Vec<ExactTopologyEntity>, ExactCompactionError> {
    validation::preflight(topology, seeds.len(), max_entries)?;
    topology
        .validate()
        .map_err(|e| ExactCompactionError::InvalidSource(alloc::format!("{e:?}")))?;
    let keep = retain::from_roots(topology, seeds, true)?;
    use ExactTopologyEntity as E;
    let mut output = Vec::new();
    for (kind, table) in [
        &keep.vertices,
        &keep.edges,
        &keep.loops,
        &keep.faces,
        &keep.shells,
        &keep.solids,
    ]
    .into_iter()
    .enumerate()
    {
        output.extend(table.iter().enumerate().filter(|(_, kept)| **kept).map(
            |(at, _)| match kind {
                0 => E::Vertex(crate::VertexId(at)),
                1 => E::Edge(crate::EdgeId(at)),
                2 => E::Loop(crate::LoopId(at)),
                3 => E::Face(crate::FaceId(at)),
                4 => E::Shell(crate::ShellId(at)),
                _ => E::Solid(at),
            },
        ));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CurveGeometry, ExactTopologyEntity as E};
    use rcmg_core::XYZ;
    fn source() -> (BRepTopology, crate::EdgeId, crate::VertexId) {
        let mut t = BRepTopology::new();
        let a = t.add_vertex(XYZ::new(0., 0., 0.));
        let b = t.add_vertex(XYZ::new(1., 0., 0.));
        let loose = t.add_vertex(XYZ::new(9., 8., 7.));
        let edge = t.add_edge(
            a,
            b,
            CurveGeometry::Line {
                start: t.vertices[a.0].point,
                end: t.vertices[b.0].point,
            },
            (0., 1.),
        );
        (t, edge, loose)
    }
    #[test]
    fn same_closure_owner_deduplicates_seeds_without_copying_geometry() {
        let (t, edge, loose) = source();
        let kept = exact_brep_seed_closure(
            &t,
            &[E::Edge(edge), E::Vertex(crate::VertexId(0)), E::Edge(edge)],
            usize::MAX,
        )
        .unwrap();
        assert_eq!(
            kept,
            alloc::vec![
                E::Vertex(crate::VertexId(0)),
                E::Vertex(crate::VertexId(1)),
                E::Edge(edge)
            ]
        );
        assert!(!kept.contains(&E::Vertex(loose)));
        assert!(matches!(
            exact_brep_seed_closure(&t, &[E::Edge(edge)], 0),
            Err(ExactCompactionError::Budget)
        ));
        assert_eq!((t.vertices.len(), t.edges.len()), (3, 1));
    }
    #[test]
    fn element_plan_cascades_vertex_and_rejects_non_geometric_selection() {
        let (t, edge, loose) = source();
        let roots = [E::Edge(edge), E::Vertex(loose)];
        let plan = crate::plan_brep_element_erase(
            &t,
            &roots,
            &[E::Vertex(crate::VertexId(0))],
            usize::MAX,
        )
        .unwrap();
        assert_eq!(plan.topology.erased_edges, alloc::vec![edge]);
        assert_eq!(plan.erased_vertices, alloc::vec![crate::VertexId(0)]);
        assert!(plan.topology.invalid_faces.is_empty());
        assert!(crate::plan_brep_element_erase(&t, &roots, &[E::Model], usize::MAX).is_err());
        assert_eq!((t.vertices.len(), t.edges.len()), (3, 1));
    }
}
