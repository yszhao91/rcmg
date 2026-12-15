//! 顶帽分两侧放样，凹槽底部带斜角。桩段为截断展示，长度不代表设计桩长。
use super::super::assembly::segment;
use super::{Assembly, BEVEL, LIP, RECESS, TOP_DEPTH, TOP_WIDTH, XYZ};
use crate::{
    ExactProfileEdge, ExactProfileLoop, ExactProfileRegion,
    api::modeling::generated::{ExactLoftSection, loft_exact_sections},
    extrude_exact_regions,
};
use rcmg_topo::CurveGeometry;
use std::f32::consts::FRAC_PI_2;

fn arc(name: &str, c: XYZ<f32>, u: XYZ<f32>, r: f32) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name: name.into(),
        start: c + u * r,
        end: c + XYZ::Y.cross(u) * r,
        curve: CurveGeometry::CircularArc {
            center: c,
            normal: XYZ::Y,
            reference_direction: u,
            radius: r,
            start_angle: 0.,
            end_angle: FRAC_PI_2,
        },
        parameter_range: (0., FRAC_PI_2),
    }
}
fn region(key: &str, edges: Vec<ExactProfileEdge>) -> ExactProfileRegion {
    ExactProfileRegion {
        source_name: key.into(),
        holes: vec![],
        outer: ExactProfileLoop {
            source_name: "rim".into(),
            edges,
        },
    }
}
pub(super) fn pile(a: &mut Assembly, key: &str, base: XYZ<f32>, h: f32) -> Result<(), String> {
    let edges = [XYZ::Z, XYZ::X, -XYZ::Z, -XYZ::X]
        .into_iter()
        .enumerate()
        .map(|(i, d)| arc(&format!("quadrant-{i}"), base, d, 0.5))
        .collect();
    let body = extrude_exact_regions(
        &[region(key, edges)],
        base,
        XYZ::X,
        -XYZ::Z,
        XYZ::Y * h,
        1e-5,
    )
    .map_err(|e| format!("{key} extrusion {e}"))?
    .topology;
    a.add_checked(key, body, Some(std::f64::consts::FRAC_PI_4 * h as f64))
}
pub(super) fn cap(a: &mut Assembly, key: &str, s: f32, top: f32) -> Result<(), String> {
    let r = TOP_DEPTH * 0.5;
    let b = TOP_WIDTH * 0.5 - r;
    let cut = RECESS * 0.5;
    // 左右两端旋转 180°，保持轮廓正向和放样对应关系。
    let section = |y: f32, x: f32| {
        let center = XYZ::new(s * b, y, 0.);
        let start = XYZ::new(s * x, y, 0.);
        let offset = XYZ::Z * (r * s);
        let edges = vec![
            segment("front", start + offset, center + offset),
            arc("front-end", center, XYZ::Z * s, r),
            arc("back-end", center, XYZ::X * s, r),
            segment("back", center - offset, start - offset),
            segment("inner", start - offset, start + offset),
        ];
        ExactLoftSection {
            source_name: format!("{key}/{y}"),
            region: region(key, edges),
            plane_origin: center,
            plane_u: XYZ::X,
            plane_v: -XYZ::Z,
        }
    };
    let levels = [
        section(top - LIP, cut - BEVEL),
        section(top - LIP + BEVEL, cut),
        section(top, cut),
    ];
    let loft = loft_exact_sections(
        &levels,
        &[],
        Default::default(),
        Default::default(),
        false,
        true,
        1e-5,
    )
    .map_err(|e| format!("{key} loft {e}"))?;
    let area = (b - cut) * 2. * r + std::f32::consts::FRAC_PI_2 * r * r;
    a.add_checked(
        key,
        loft.topology,
        Some((area * LIP + r * BEVEL * BEVEL) as f64),
    )
}
