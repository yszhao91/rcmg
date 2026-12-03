//! 原CAD投影面积/绕向消费者：不重写采样、曲率、面积或方向内核。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use super::canonical_edges;
use crate::ExactProfileEdge;

fn rectangle(trimmed_support: bool) -> Vec<ExactProfileEdge> {
    let x = f32::from_bits(0x461c_4000);
    let next = f32::from_bits(0x461c_4001);
    let points = [
        XYZ::new(x, 0.0, 0.0),
        XYZ::new(next, 0.0, 0.0),
        XYZ::new(next, 0.5, 0.0),
        XYZ::new(x, 0.5, 0.0),
    ];
    let mut edges = (0..4)
        .map(|index| {
            let start = points[index];
            let end = points[(index + 1) % 4];
            ExactProfileEdge {
                source_name: ["bottom", "right", "top", "left"][index].into(),
                start,
                end,
                curve: CurveGeometry::Line { start, end },
                parameter_range: (0.0, 1.0),
            }
        })
        .collect::<Vec<_>>();
    if trimmed_support {
        edges[0].curve = CurveGeometry::Line {
            start: points[0],
            end: XYZ::new(f32::from_bits(0x461c_4005), 0.0, 0.0),
        };
        edges[0].parameter_range = (f32::from_bits(0x3dcc_cccc), 0.25);
    }
    edges
}

fn canonical(trimmed_support: bool) -> Result<Vec<ExactProfileEdge>, &'static str> {
    canonical_edges(
        rectangle(trimmed_support),
        true,
        XYZ::new(f32::from_bits(0x461c_4000), 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        1.0e-6,
    )
}

#[test]
fn trimmed_line_keeps_real_cad_profile_orientation_consumer_success() {
    let result = canonical(true).expect("四条严格Line的闭矩形不能被原CAD离散链误拒绝");
    assert_eq!(result.len(), 4);
    assert_eq!(
        result
            .iter()
            .map(|edge| edge.source_name.as_str())
            .collect::<Vec<_>>(),
        vec!["bottom", "right", "top", "left"]
    );
}

#[test]
fn same_rectangle_with_untrimmed_support_remains_successful() {
    assert_eq!(canonical(false).unwrap().len(), 4);
}
