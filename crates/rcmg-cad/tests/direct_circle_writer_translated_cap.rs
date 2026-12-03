//! 原普通App Writer失败源DTO的公共Pull回归；不依赖App文档或运行目录。
#![cfg(feature = "std")]

use rcmg_cad::api::modeling::direct::{DirectBodySource, pull_solid_face};

#[test]
fn actual_writer_center_four_radius_one_cap_positive_half_keeps_real_single_solid() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "fixtures/direct_circle_writer_center4_radius1_height1.json"
    ))
    .expect("原Writer源DTO必须按原serde合同读取");
    assert_eq!(source.version, 3);
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (8, 12, 6)
    );
    assert_eq!(source.solids.len(), 1);
    assert_eq!(source.shells.len(), 1);
    assert!(source.shells[0].closed);
    let supports = source.analytic_curves.as_ref().unwrap();
    assert_eq!(supports.len(), 2);
    assert!(
        supports
            .iter()
            .all(|curve| curve.radius.to_bits() == 1.0_f32.to_bits())
    );
    assert_eq!(supports[0].center, [4., 0., 0.]);
    assert_eq!(supports[1].center, [4., 0., 1.]);
    let cap = "body_2cfed609-3e09-439a-ba8d-ab611c062c7d";
    let face = source.faces.iter().find(|face| face.id == cap).unwrap();
    assert_eq!(face.plane().unwrap().origin, [4., 0., 1.]);
    assert!(!face.reversed);
    source.to_brep().expect("原Reader后的同一真实源必须合法");
    let before = serde_json::to_vec(&source).unwrap();
    let mut allocations = 0;
    let result = pull_solid_face(&source, cap, 0.5, &mut || {
        allocations += 1;
        format!("writer-cap-regression-{allocations}")
    });
    // 只观察原公共总线返回，不复制Extrude/Boolean/materialize阶段。
    eprintln!("XOR_WRITER_TRANSLATED_CAP_PULL result={result:?}; allocations={allocations}");
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    let next = result.expect("真实偏心r1圆柱顶面+.5必须继续同一闭体");
    assert_eq!(next.source.solids.len(), 1);
    assert_eq!(next.source.solids[0].id, source.solids[0].id);
    assert_eq!(next.source.shells[0].id, source.shells[0].id);
    assert!(next.source.shells[0].closed);
    assert_eq!(next.primary_faces.len(), 1);
    let raised = next
        .source
        .faces
        .iter()
        .find(|face| face.id == next.primary_faces[0])
        .unwrap();
    assert_eq!(raised.plane().unwrap().origin[2], 1.5);
    next.source.to_brep().expect("后继仍须通过唯一源准入");
}
