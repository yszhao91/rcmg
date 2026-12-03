//! 真实草图排列器输出风格的精确轮廓测试夹具。

use rcmg_cad::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};
use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

pub fn arrangement_style_mounting_plate_region() -> ExactProfileRegion {
    let centers = [
        XYZ::new(-30.0, -15.0, 0.0),
        XYZ::new(30.0, -15.0, 0.0),
        XYZ::new(-30.0, 15.0, 0.0),
        XYZ::new(30.0, 15.0, 0.0),
    ];
    ExactProfileRegion {
        source_name: "arrangement_style_mounting_plate".into(),
        outer: ExactProfileLoop {
            source_name: "outer".into(),
            edges: vec![
                reversed_line("bottom", [40.0, -25.0], [-40.0, -25.0]),
                reversed_line("right", [40.0, 25.0], [40.0, -25.0]),
                reversed_line("top", [-40.0, 25.0], [40.0, 25.0]),
                reversed_line("left", [-40.0, -25.0], [-40.0, 25.0]),
            ],
        },
        holes: centers
            .into_iter()
            .enumerate()
            .map(|(index, center)| quarter_circle_hole(index, center, 5.0))
            .collect(),
    }
}

fn reversed_line(name: &str, support_start: [f32; 2], support_end: [f32; 2]) -> ExactProfileEdge {
    let support_start = XYZ::new(support_start[0], support_start[1], 0.0);
    let support_end = XYZ::new(support_end[0], support_end[1], 0.0);
    ExactProfileEdge {
        source_name: name.into(),
        start: support_end,
        end: support_start,
        curve: CurveGeometry::Line {
            start: support_start,
            end: support_end,
        },
        parameter_range: (1.0, 0.0),
    }
}

fn quarter_circle_hole(index: usize, center: XYZ<f32>, radius: f32) -> ExactProfileLoop {
    let ranges = [
        (core::f32::consts::FRAC_PI_2, 0.0),
        (core::f32::consts::TAU, 3.0 * core::f32::consts::FRAC_PI_2),
        (3.0 * core::f32::consts::FRAC_PI_2, core::f32::consts::PI),
        (core::f32::consts::PI, core::f32::consts::FRAC_PI_2),
    ];
    ExactProfileLoop {
        source_name: format!("quarter-hole/{index}"),
        edges: ranges
            .into_iter()
            .enumerate()
            .map(|(quarter, (start_angle, end_angle))| {
                let point =
                    |angle: f32| center + XYZ::new(radius * angle.cos(), radius * angle.sin(), 0.0);
                circular_edge(
                    format!("quarter-hole/{index}/{quarter}"),
                    center,
                    radius,
                    point(start_angle),
                    point(end_angle),
                    start_angle,
                    end_angle,
                )
            })
            .collect(),
    }
}

fn circular_edge(
    source_name: String,
    center: XYZ<f32>,
    radius: f32,
    start: XYZ<f32>,
    end: XYZ<f32>,
    start_angle: f32,
    end_angle: f32,
) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name,
        start,
        end,
        curve: CurveGeometry::CircularArc {
            center,
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius,
            start_angle,
            end_angle,
        },
        parameter_range: (start_angle, end_angle),
    }
}
