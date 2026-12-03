//! 连续cap推拉只验证原ExactExtrude/AnalyticBoolean总线，不另造圆柱重建算法。
use super::*;
use crate::direct_body_source::{DirectBodySolidEditResult, pull_solid_face};

fn volume(source: &DirectBodySource, height: f64) {
    let decoded = source.to_brep().unwrap();
    let audit = crate::audit_exact_solid(
        &decoded.topology,
        crate::ExactSolidAuditOptions::for_feature_result(&decoded.topology),
    );
    assert!(audit.is_valid(), "{:?}", audit.issues);
    let mass = audit.mass_properties.unwrap();
    assert!(mass.boundary_signed_volume > 0.);
    assert!((mass.volume - core::f64::consts::PI * 4. * height).abs() < 1e-2);
    assert_eq!(source.version, ANALYTIC_DIRECT_BODY_SOURCE_VERSION);
    assert_eq!(source.solids.len(), 1);
    let side_count = source
        .faces
        .iter()
        .filter(|face| matches!(face.surface, DirectBodyFaceSurface::CurveExtrusion { .. }))
        .count();
    let plane_count = source
        .faces
        .iter()
        .filter(|face| matches!(face.surface, DirectBodyFaceSurface::Plane(_)))
        .count();
    assert_eq!(
        (source.faces.len(), side_count, plane_count),
        (3, 1, 2),
        "未切完整圆柱每次cap推拉须保1真实侧Face+2caps；height={height}; V/E/F={}/{}/{}; surfaces={:?}",
        source.vertices.len(),
        source.edges.len(),
        source.faces.len(),
        source
            .faces
            .iter()
            .map(|face| (&face.id, &face.surface))
            .collect::<alloc::vec::Vec<_>>()
    );
    assert!(
        source
            .edges
            .iter()
            .any(|e| matches!(e.geometry, DirectBodyEdgeGeometry::CircularArc { .. }))
    );
    assert!(
        source
            .faces
            .iter()
            .any(|f| matches!(f.surface, DirectBodyFaceSurface::CurveExtrusion { .. }))
    );
}
/// 底盖的未触边界只认原稳定身份，完整行包含参数、方向、Frame及出现位置。
fn unchanged_base(before: &DirectBodySource, edit: &DirectBodySolidEditResult, base: &str) {
    fn same<T: serde::Serialize>(old: &T, new: &T) {
        assert_eq!(
            serde_json::to_vec(old).unwrap(),
            serde_json::to_vec(new).unwrap()
        );
    }
    let after = &edit.source;
    let face = before.faces.iter().find(|row| row.id == base).unwrap();
    same(
        face,
        after
            .faces
            .iter()
            .find(|row| row.id == base)
            .expect("未触底Face须保名"),
    );
    let mut ids = alloc::collections::BTreeSet::new();
    for id in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
        let ring = before.loops.iter().find(|row| &row.id == id).unwrap();
        same(
            ring,
            after
                .loops
                .iter()
                .find(|row| &row.id == id)
                .expect("未触底Loop须保名"),
        );
        ids.insert(id.as_str());
        for usage in &ring.edges {
            let edge = before
                .edges
                .iter()
                .find(|row| row.id == usage.edge_id)
                .unwrap();
            same(
                edge,
                after
                    .edges
                    .iter()
                    .find(|row| row.id == edge.id)
                    .expect("未触底Edge须保名"),
            );
            ids.insert(edge.id.as_str());
            for id in [&edge.start_vertex, &edge.end_vertex] {
                let vertex = before.vertices.iter().find(|row| &row.id == id).unwrap();
                same(
                    vertex,
                    after
                        .vertices
                        .iter()
                        .find(|row| &row.id == id)
                        .expect("未触底Vertex须保名"),
                );
                ids.insert(id.as_str());
            }
        }
    }
    same(
        &before
            .pcurves
            .iter()
            .filter(|row| row.face_id == base)
            .collect::<alloc::vec::Vec<_>>(),
        &after
            .pcurves
            .iter()
            .filter(|row| row.face_id == base)
            .collect::<alloc::vec::Vec<_>>(),
    );
    assert!(
        !edit
            .evolution
            .deleted
            .iter()
            .any(|row| row.id == base || ids.contains(row.id.as_str()))
    );
}

fn next_face(result: &DirectBodySolidEditResult) -> &str {
    let [face] = result.primary_faces.as_slice() else {
        panic!("完整圆平面cap须有唯一实际后继，不以任意旧面冒充")
    };
    face
}

#[test]
fn reader_circle_cylinder_cap_uses_original_analytic_boolean_for_repeated_positive_and_negative_pull()
 {
    let mut allocator = allocate();
    let circle = create_planar_circle(request(), &mut allocator).unwrap();
    let original = extrude_open_face(&circle, &circle.faces[0].id, 1., &mut allocator).unwrap();
    volume(&original.source, 1.);
    let base = original
        .source
        .faces
        .iter()
        .find(|face| {
            face.id != original.primary_face
                && matches!(face.surface, DirectBodyFaceSurface::Plane(_))
        })
        .unwrap()
        .id
        .clone();
    let original_side = original
        .source
        .faces
        .iter()
        .find(|face| matches!(face.surface, DirectBodyFaceSurface::CurveExtrusion { .. }))
        .unwrap()
        .clone();
    let bytes = serde_json::to_vec(&original.source).unwrap();
    let loaded: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    loaded.to_brep().unwrap();
    let first = pull_solid_face(&loaded, &original.primary_face, 0.5, &mut allocator).unwrap();
    volume(&first.source, 1.5);
    unchanged_base(&original.source, &first, &base);
    let side = first
        .source
        .faces
        .iter()
        .find(|face| face.id == original_side.id)
        .expect("已证同侧壁延长必须保稳定Face ID");
    assert_eq!(
        side.surface, original_side.surface,
        "同一原侧壁native Surface框不重建或换名字"
    );
    assert!(
        first
            .evolution
            .modified
            .iter()
            .any(|row| row.source.id == original_side.id
                && row.results.iter().any(|next| next.id == original_side.id))
    );
    assert_eq!(first.source.solids[0].id, original.source.solids[0].id);
    assert_eq!(first.source.shells[0].id, original.source.shells[0].id);
    assert_eq!(serde_json::to_vec(&loaded).unwrap(), bytes);
    let first_bytes = serde_json::to_vec(&first.source).unwrap();
    let second = pull_solid_face(&first.source, next_face(&first), -0.25, &mut allocator).unwrap();
    volume(&second.source, 1.25);
    unchanged_base(&original.source, &second, &base);
    let side = second
        .source
        .faces
        .iter()
        .find(|face| face.id == original_side.id)
        .expect("同侧壁裁剪必须沿真实Target谱系保Face ID");
    assert_eq!(side.surface, original_side.surface);
    assert_eq!(serde_json::to_vec(&first.source).unwrap(), first_bytes);
    let roundtrip = serde_json::to_vec(&second.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&roundtrip).unwrap();
    reopened.to_brep().unwrap();
    assert_eq!(serde_json::to_vec(&reopened).unwrap(), roundtrip);
}

#[test]
fn curved_side_and_invalid_distance_never_publish_or_allocate_a_fake_planar_pull() {
    let mut allocator = allocate();
    let circle = create_planar_circle(request(), &mut allocator).unwrap();
    let original = extrude_open_face(&circle, &circle.faces[0].id, 1., &mut allocator).unwrap();
    let before = serde_json::to_vec(&original.source).unwrap();
    let side = original
        .source
        .faces
        .iter()
        .find(|f| matches!(f.surface, DirectBodyFaceSurface::CurveExtrusion { .. }))
        .unwrap();
    assert!(
        pull_solid_face(&original.source, &side.id, 0.5, &mut || panic!(
            "曲面不能被当Plane分配ID"
        ))
        .is_err()
    );
    for distance in [f32::NAN, f32::INFINITY, 0.] {
        assert!(
            pull_solid_face(
                &original.source,
                &original.primary_face,
                distance,
                &mut || panic!("坏距离不得申请ID")
            )
            .is_err()
        );
    }
    assert_eq!(serde_json::to_vec(&original.source).unwrap(), before);
}

/// 实际CLI半径的f32位型；不拿理想2半径代替原UI舍入条件。
#[test]
fn actual_cli_radius_repeated_pull_preserves_original_bottom_topology_rows() {
    let mut allocator = allocate();
    let mut request = request();
    request.radius = f32::from_bits(1065353208);
    let circle = create_planar_circle(request, &mut allocator).unwrap();
    let original = extrude_open_face(&circle, &circle.faces[0].id, 1., &mut allocator).unwrap();
    let base = circle.faces[0].id.clone();
    let bytes = serde_json::to_vec(&original.source).unwrap();
    let mut current: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    let mut cap = original.primary_face;
    for distance in [0.5, -0.25] {
        let input = serde_json::to_vec(&current).unwrap();
        let next = pull_solid_face(&current, &cap, distance, &mut allocator).unwrap();
        assert_eq!(serde_json::to_vec(&current).unwrap(), input);
        unchanged_base(&original.source, &next, &base);
        cap = next_face(&next).into();
        let encoded = serde_json::to_vec(&next.source).unwrap();
        current = serde_json::from_slice(&encoded).unwrap();
        current.to_brep().unwrap();
        assert_eq!(serde_json::to_vec(&current).unwrap(), encoded);
    }
    assert_eq!(serde_json::to_vec(&original.source).unwrap(), bytes);
}
