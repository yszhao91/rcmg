//! 合法负向推拉已由dad393d8b支持；混合根也必须保同一有向扫掠与身份合同。
use super::*;

#[test]
fn original_multi_face_open_pull_supports_both_signs_inside_mixed_source() {
    let base = face(0.);
    let painted = imprint_planar_face(
        &base,
        &base.faces[0].id,
        &[[0.5, 0.5], [1.5, 0.5], [1.5, 1.5], [0.5, 1.5]],
        &[],
        &mut allocator("split"),
    )
    .unwrap();
    let at = painted
        .source
        .faces
        .iter()
        .position(|f| f.id == painted.primary_face)
        .unwrap();
    let (source, tail) = add_extras(painted.source, false, true);
    let selected = source.faces[at].id.clone();
    let frozen = source.clone();
    for distance in [0.25_f32, -0.25] {
        let edit = pull_open_shell_face(&source, &selected, distance, &mut allocator("open"))
            .unwrap_or_else(|error| panic!("signed={distance}: {error:?}"));
        assert_eq!(source, frozen, "正负推拉都不能修改原来源");
        let shared = &source.vertices[0];
        assert_eq!(
            edit.source.vertices.iter().find(|v| v.id == shared.id),
            Some(shared),
            "原共享Vertex位置/精度必须逐字段保留"
        );
        assert!(edit.source.solids.is_empty());
        assert_eq!(edit.source.faces.len(), 6);
        assert_eq!(edit.source.shells[0].id, source.shells[0].id);
        assert!(!edit.source.shells[0].closed);
        preserved_tail(&source, &edit.source, tail);
        let decoded = edit.source.to_brep().unwrap();
        let primary = rcmg_topo::FaceId(decoded.index[&edit.primary_face].index);
        let cap = &decoded.topology.faces[primary.0];
        for usage in &decoded.topology.loops[cap.outer_loop.0].edges {
            let edge = &decoded.topology.edges[usage.edge_id.0];
            for at in [edge.start_vertex, edge.end_vertex] {
                assert_eq!(
                    decoded.topology.vertices[at.0].point.z, distance,
                    "目标盖面须处于真实有向位移高度"
                );
            }
        }
        let cap_area = measure_face_area(&decoded.topology, primary, Default::default()).unwrap();
        assert!((cap_area - 1.0).abs() < 1e-5);
        let area = decoded
            .topology
            .faces
            .iter()
            .map(|face| measure_face_area(&decoded.topology, face.id, Default::default()).unwrap())
            .sum::<f64>();
        // 原4面积平面替换1面积目标，再增加周长4*|distance|，两种方向均为5。
        assert!(
            (area - (4.0 + 4.0 * f64::from(distance.abs()))).abs() < 1e-5,
            "signed={distance}, area={area}"
        );
        let reopened: DirectBodySource =
            serde_json::from_slice(&serde_json::to_vec(&edit.source).unwrap()).unwrap();
        assert_eq!(reopened, edit.source);
        reopened.to_brep().unwrap();
    }
    // 非法距离负控保原子失败；真实障碍拒绝仍由direct_open_pull_signed独立覆盖。
    let mut calls = 0;
    assert!(matches!(
        pull_open_shell_face(&source, &selected, 0.0, &mut || {
            calls += 1;
            format!("unexpected_{calls}")
        }),
        Err(DirectBodySourceError::InvalidDistance)
    ));
    assert_eq!(calls, 0);
    assert_eq!(source, frozen);
}
