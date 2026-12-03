//! 原Metric量化清理回归的机械迁移，断言不变。
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use super::{Vertex, ring_tolerance, triangulate, triangulate_with_sources};
use crate::EdgeId;
use rcmg_mesh::MetricBoundary;

mod cdt_source_contract;

#[test]
fn triangulates_offset_trim_with_f32_quantization_micro_edges() {
    // 来自多特征齿轮精确布尔后的真实裁剪环。局部跨度仅约 3.4，参数原点
    // 却位于 u=43；仅按跨度计算容差会把数个 f32 ULP 误判成拓扑微边。
    let points = [
        [43.093086, -1.6587563],
        [43.71318, -1.537735],
        [44.493237, -1.3329716],
        [45.424675, -1.0234375],
        [46.496265, -0.5892296],
        [46.49626, 0.5892277],
        [45.424683, 1.0234356],
        [44.493233, 1.3329716],
        [43.71318, 1.537735],
        [43.093086, 1.6587543],
        [43.09545, 1.5961342],
        [43.095573, 1.592947],
        [43.095963, 1.5823269],
        [43.10432, 1.3353767],
        [43.104324, 1.3353729],
        [43.10459, 1.3267002],
        [43.108173, 1.2045422],
        [43.10839, 1.1968575],
        [43.11164, 1.0734558],
        [43.111977, 1.0598869],
        [43.11743, 0.80810547],
        [43.11743, 0.8080845],
        [43.117622, 0.7977009],
        [43.11979, 0.67033005],
        [43.120026, 0.6551342],
        [43.12155, 0.54543686],
        [43.12156, 0.5446758],
        [43.121674, 0.53567123],
        [43.12172, 0.532156],
        [43.123047, 0.41056824],
        [43.123158, 0.39876556],
        [43.1241, 0.27853394],
        [43.124104, 0.27851295],
        [43.124153, 0.27000046],
        [43.124756, 0.14448166],
        [43.124783, 0.13629723],
        [43.124786, 0.13629723],
        [43.12484, -0.117500305],
        [43.1248, -0.13074112],
        [43.123306, -0.38251495],
        [43.12329, -0.3834629],
        [43.1232, -0.39351654],
        [43.121986, -0.509552],
        [43.11785, -0.78496933],
        [43.117607, -0.7983532],
        [43.105106, -1.3097172],
        [43.104805, -1.319706],
        [43.096252, -1.5743675],
        [43.096252, -1.5743656],
        [43.096252, -1.5743885],
        [43.095947, -1.5827923],
        [43.093086, -1.658783],
    ];
    let vertices = points
        .into_iter()
        .map(|uv| Vertex {
            uv,
            world: XYZ::new(uv[0], uv[1], 0.0),
            boundary_edge: None,
        })
        .collect::<Vec<_>>();

    assert!(ring_tolerance(&vertices, &[]) > 2.7e-5);
    assert!(
        !triangulate(vertices, vec![])
            .expect("量化微边清理后必须形成有效裁剪域")
            .is_empty()
    );
}

#[test]
fn source_edges_survive_collinear_vertices_and_only_follow_ring_adjacency() {
    let points = [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]];
    let vertices = points
        .into_iter()
        .enumerate()
        .map(|(index, uv)| Vertex {
            uv,
            world: XYZ::new(uv[0], uv[1], 0.0),
            boundary_edge: Some(EdgeId(index)),
        })
        .collect();
    let triangles = triangulate_with_sources::<MetricBoundary, _>(vertices, vec![], &mut |_| {
        Ok::<(), core::convert::Infallible>(())
    })
    .expect("按来源边保留的共线顶点仍应形成有效裁剪域");

    assert_eq!(triangles.len(), 3);
    let mut actual = triangles
        .iter()
        .flat_map(|triangle| (0..3).filter_map(|side| triangle.edge_source(side)))
        .collect::<Vec<_>>();
    actual.sort_unstable();
    actual.dedup();
    assert_eq!(actual, (0..5).map(EdgeId).collect::<Vec<_>>());
}
