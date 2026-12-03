use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use crate::sheet_metal_panel_partition::FlatPanelRegion;
use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};

pub(super) fn region<F, C>(
    prefix: &str,
    source: &FlatPanelRegion,
    map: F,
    connection: C,
) -> ExactProfileRegion
where
    F: Fn([f32; 2]) -> XYZ<f32> + Copy,
    C: Fn([f32; 2], [f32; 2]) -> bool + Copy,
{
    ExactProfileRegion {
        source_name: format!("{prefix}/region"),
        outer: profile_loop(
            &format!("{prefix}/outer"),
            &source.outer,
            map,
            connection,
            true,
        ),
        holes: source.holes.iter().enumerate().map(|(index, points)| {
            profile_loop(
                &format!("{prefix}/hole/{index}"),
                points,
                map,
                connection,
                false,
            )
        }).collect(),
    }
}

fn profile_loop<F, C>(
    prefix: &str,
    points: &[[f32; 2]],
    map: F,
    connection: C,
    allow_connection: bool,
) -> ExactProfileLoop
where
    F: Fn([f32; 2]) -> XYZ<f32> + Copy,
    C: Fn([f32; 2], [f32; 2]) -> bool + Copy,
{
    let edges = (0..points.len()).map(|index| {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        let start = map(a);
        let end = map(b);
        let role = if allow_connection && connection(a, b) {
            "connection".to_string()
        } else {
            format!("edge/{index}")
        };
        ExactProfileEdge {
            source_name: format!("{prefix}/{role}"),
            start,
            end,
            curve: CurveGeometry::Line { start, end },
            parameter_range: (0.0, 1.0),
        }
    }).collect();
    ExactProfileLoop { source_name: prefix.to_string(), edges }
}
