//! 展示同一空间折线上，保留折点的外圆角与中心线弯道的区别。
use super::sweep::{display, duct};
use crate::model::{Output, number};
use rcmg_cad::api::modeling::generated::{
    ExactPolylineSweepRequest, SweepCorner, sweep_exact_polyline,
};
use rcmg_core::{XY, XYZ};
use rcmg_curve::offset::stroke::OffsetJoin;
use rcmg_geometry::Polygon2;
use rcmg_topo::{CurveGeometry, SurfaceGeometry, tessellate_brep};
use serde_json::{Value, json};

fn xyz([x, y, z]: [f64; 3]) -> XYZ<f64> {
    XYZ::new(x, y, z)
}
/// 网页和 MCP 共用。可替换全部路线及截面，精确转角沿用 CAD 原类型。
pub fn space_sweep(input: &Value) -> Result<Output, String> {
    let wall = number(input, "wall_m", 0.15, 0.9)?;
    let rise = number(input, "rise_m", 3., 8.)?;
    let radius_m = number(input, "radius_m", 4., 6.)?;
    let limit = number(input, "miter_limit", 1., 8.)?;
    use SweepCorner::{Fillet, Join};
    let styles = if let Some(c) = input.get("corners") {
        serde_json::from_value::<Vec<SweepCorner>>(c.clone())
            .map_err(|e| format!("corners: {e}"))?
    } else {
        match input["mode"].as_str() {
            Some("round") => vec![Join(OffsetJoin::Round)],
            Some("fillet") => vec![Fillet { radius_m }],
            Some("square") => vec![Join(OffsetJoin::Square)],
            Some("bevel") => vec![Join(OffsetJoin::Bevel)],
            Some("miter") => vec![Join(OffsetJoin::Miter { limit })],
            Some("mixed") => vec![Join(OffsetJoin::Round), Fillet { radius_m }],
            _ => return Err("unknown corner mode".into()),
        }
    };
    let points = if let Some(p) = input.get("path_m") {
        serde_json::from_value::<Vec<[f64; 3]>>(p.clone()).map_err(|e| format!("path_m: {e}"))?
    } else {
        vec![[0., 0., 10.], [0.; 3], [-14., 0., 0.], [-14., rise, -8.]]
    };
    let x = if let Some(axis) = input.get("profile_x") {
        serde_json::from_value(axis.clone()).map_err(|e| format!("profile_x: {e}"))?
    } else {
        [-1., 0., 0.]
    };
    let profile = if let Some(p) = input.get("profile_m") {
        serde_json::from_value::<Vec<Vec<[f64; 2]>>>(p.clone())
            .map_err(|e| format!("profile_m: {e}"))?
            .into_iter()
            .map(|ring| Polygon2::new(ring.into_iter().map(|[x, y]| XY::new(x, y)).collect()))
            .collect::<Vec<_>>()
    } else {
        duct(wall).into()
    };
    let path = points.iter().copied().map(xyz).collect::<Vec<_>>();
    let result = sweep_exact_polyline(ExactPolylineSweepRequest {
        profile: &profile,
        path_m: &path,
        profile_x: xyz(x),
        corners: &styles,
        path_source: "showcase",
        tolerance_m: 1e-5,
    })
    .map_err(str::to_owned)?;
    let t = result.topology;
    let revolved = t
        .faces
        .iter()
        .filter(|f| matches!(f.surface, SurfaceGeometry::CurveRevolution { .. }))
        .count();
    let arcs = t
        .edges
        .iter()
        .filter(|e| matches!(e.curve, CurveGeometry::CircularArc { .. }))
        .count();
    let mesh = tessellate_brep(&t, Default::default()).map_err(|e| format!("{e:?}"))?;
    let vertices = mesh
        .vertices
        .iter()
        .map(|p| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z)))
        .collect::<Vec<_>>();
    let summary = json!({
        "mode":if input.get("corners").is_some(){"custom"}else{input["mode"].as_str().unwrap()},
        "corners":styles,"path_m":points,"profile_x":x,"holes":profile.len()-1,
        "solids":t.solids.len(),"faces":t.faces.len(),"revolved_faces":revolved,
        "planes":t.faces.len()-revolved,"arc_rails":arcs,"volume_source":"tessellated"
    });
    display(&vertices, &mesh.triangles, summary)
}
