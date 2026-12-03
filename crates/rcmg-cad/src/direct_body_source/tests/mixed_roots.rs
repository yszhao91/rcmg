//! 混合作者可以合法保存，但未支持的旧曲面修改不得丢掉低维根。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, ExactTopologyEntity as Entity};

fn with_wire(original: &DirectBodySource) -> DirectBodySource {
    let decoded = original.to_brep().unwrap();
    let mut topology = decoded.topology;
    let a = topology.add_vertex(XYZ::new(100.0, 0.0, 0.0));
    let b = topology.add_vertex(XYZ::new(103.0, 0.0, 0.0));
    let edge = topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: topology.vertices[a.0].point,
            end: topology.vertices[b.0].point,
        },
        (0.0, 1.0),
    );
    let mut roots = decoded.roots;
    roots.push(Entity::Edge(edge));
    DirectBodySource::from_brep_with_roots(&topology, original.tolerance, &roots, &mut allocator())
        .unwrap()
}

#[test]
fn mixed_wire_pull_uses_target_work_scope_while_unadapted_imprint_stays_guarded() {
    for original in [face(&[], &mut allocator()), solid(&mut allocator())] {
        let source = with_wire(&original);
        let before = source.clone();
        let wire = source.edges.last().unwrap().clone();
        assert!(source.to_brep().unwrap().surface_edit_scope().is_err());
        let mut serial = 0;
        let mut allocate = || {
            serial += 1;
            format!("mixed_result_{serial}")
        };
        let edit =
            pull_direct_body_face(&source, &source.faces[0].id, 0.25, &mut allocate).unwrap();
        assert_eq!(
            edit.source.edges.iter().find(|e| e.id == wire.id),
            Some(&wire)
        );
        assert_eq!(source, before);
        edit.source.to_brep().unwrap();
        let mut allocations = 0;
        let mut forbidden = || {
            allocations += 1;
            format!("unexpected-{allocations}")
        };
        assert!(matches!(
            imprint_planar_face(
                &source,
                &source.faces[0].id,
                &[[0., 0.], [1., 0.], [0., 1.]],
                &[],
                &mut forbidden
            ),
            Err(DirectBodySourceError::SurfaceEditScopeUnsupported)
        ));
        assert_eq!(allocations, 0);
    }
}

#[test]
fn mixed_root_codec_still_rejects_bad_numeric_geometry_and_dangling_references() {
    let source = with_wire(&face(&[], &mut allocator()));
    let mut dangling = source.clone();
    dangling.edges.last_mut().unwrap().start_vertex = "missing".into();
    assert!(dangling.to_brep().is_err());
    let mut support = source.clone();
    support.edges.last_mut().unwrap().line_mut().unwrap().end[0] += 1.0;
    assert!(support.to_brep().is_err());
    let mut empty_shell = source.clone();
    empty_shell.shells[0].faces.clear();
    assert!(empty_shell.to_brep().is_err());
}
