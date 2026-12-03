//! 基本体共享的稳定线性轮廓构造。

extern crate alloc;

use alloc::{format, string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};

pub(super) fn polyline_loop(name: &str, points: &[XYZ<f32>]) -> ExactProfileLoop {
    let edges = (0..points.len())
        .map(|index| {
            let next = (index + 1) % points.len();
            line_edge(format!("{name}/edge/{index}"), points[index], points[next])
        })
        .collect();
    ExactProfileLoop {
        source_name: name.into(),
        edges,
    }
}

pub(super) fn line_edge(source_name: String, start: XYZ<f32>, end: XYZ<f32>) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name,
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0.0, 1.0),
    }
}

pub(super) fn region(
    source_name: &str,
    outer: ExactProfileLoop,
    holes: Vec<ExactProfileLoop>,
) -> ExactProfileRegion {
    ExactProfileRegion {
        source_name: source_name.into(),
        outer,
        holes,
    }
}
