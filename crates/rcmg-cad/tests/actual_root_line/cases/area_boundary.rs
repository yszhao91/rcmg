//! 实际Host输入曾把正长度原生边判退化；回归整次公开RootLine，不只孤立三角化。
use rcmg_cad::api::modeling::direct::{
    DirectBodyLineEditResult, DirectBodyPlane, DirectBodyRootLineRequest, DirectBodySource,
    insert_planar_root_line,
};

#[test]
fn actual_source25_continuation_preserves_small_positive_native_edges() {
    // 内部数值夹具只包含DirectBodySource；不携带App工程、相机、选择或UI状态。
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../fixtures/direct_root_line_actual25_area_before.json"
    ))
    .unwrap();
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (25, 31, 8)
    );
    source.to_brep().unwrap();
    let before = serde_json::to_vec(&source).unwrap();
    // 来自2026-11-03已验证Host提交参数的u32位，不能换理想整数坐标冒充同一输入。
    let [start, end] =
        [[1075838974_u32, 880803840], [3217031170, 0]].map(|point| point.map(f32::from_bits));
    let old_endpoint = "body_288a6eef-108d-4d85-be3f-68c8eb096fa5";
    assert!(source.vertices.iter().any(|v| v.id == old_endpoint));
    let mut allocated = 0_u32;
    let result = insert_planar_root_line(
        &source,
        DirectBodyRootLineRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            start,
            end,
            endpoint_vertices: [None, Some(old_endpoint)],
        },
        Default::default(),
        &mut || {
            allocated += 1;
            format!("actual25_area_regression_{allocated}")
        },
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("同一真实输入必须完整发布新分区，不能返回NoOp")
    };
    assert!(allocated > 0);
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (33, 46, 14)
    );
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    assert_eq!(change.endpoint_vertices[1], old_endpoint);
    for old in &source.vertices {
        let next = change
            .source
            .vertices
            .iter()
            .find(|v| v.id == old.id)
            .unwrap();
        assert_eq!(
            old.position.map(f32::to_bits),
            next.position.map(f32::to_bits)
        );
        assert_eq!(old.tolerance.to_bits(), next.tolerance.to_bits());
    }
    change.source.to_brep().unwrap();
    let encoded = serde_json::to_vec(&change.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(serde_json::to_vec(&reopened).unwrap(), encoded);
    reopened.to_brep().unwrap();
}
