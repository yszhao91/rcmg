//! 双孔管廊等截面折线扫掠。示例只构造输入、量测及显示回执。
use crate::model::{Output, number};
use rcmg_cad::api::modeling::generated::sweep_polyline_region;
use rcmg_core::{XY, XYZ};
use rcmg_curve::offset::stroke::OffsetJoin;
use rcmg_geometry::Polygon2;
use rcmg_mesh::measurement::{MeshMeasureOptions, integrate_triangle_boundary};
use rcmg_mesh::{IndexedTriangleMesh, MeshPresentationOptions, build_source_mesh_presentation};
use serde_json::{Value, json};

fn rectangle(left: f64, right: f64, half_height: f64) -> Polygon2<f64> {
    Polygon2::new(vec![
        XY::new(left, -half_height),
        XY::new(right, -half_height),
        XY::new(right, half_height),
        XY::new(left, half_height),
    ])
}

pub(super) fn duct(wall: f64) -> [Polygon2<f64>; 3] {
    [
        rectangle(-3., 3., 1.5),
        rectangle(-3. + wall, -0.5 * wall, 1.5 - wall),
        rectangle(0.5 * wall, 3. - wall, 1.5 - wall),
    ]
}

/// 两直段各 8 m。墙厚 0.5 m 时净材料截面 9 m²，封口只覆盖材料。
pub fn sweep(input: &Value) -> Result<Output, String> {
    let wall = number(input, "wall_m", 0.15, 0.9)?;
    let angle = number(input, "turn_deg", -130., 130.)?.to_radians();
    let chord = number(input, "arc_tolerance_m", 0.0001, 0.1)?;
    let limit = number(input, "miter_limit", 1., 8.)?;
    let join = match input["join"].as_str() {
        Some("round") => OffsetJoin::Round,
        Some("square") => OffsetJoin::Square,
        Some("bevel") => OffsetJoin::Bevel,
        Some("miter") => OffsetJoin::Miter { limit },
        _ => return Err("join must be round, square, bevel or miter".into()),
    };
    let region = duct(wall);
    let route = [
        XY::new(0., 8.),
        XY::new(0., 0.),
        XY::new(-8. * angle.sin(), -8. * angle.cos()),
    ];
    let result =
        sweep_polyline_region(&region, &route, &[join], chord).map_err(|e| e.to_string())?;
    let indices = result.indices.as_chunks::<3>().0;
    let applied = match join.effective(angle.cos()).map_err(|e| e.to_string())? {
        _ if angle == 0. => "straight",
        OffsetJoin::Miter { .. } => "miter",
        OffsetJoin::Square => "square",
        OffsetJoin::Bevel => "bevel",
        OffsetJoin::Round => "round",
    };
    let summary = json!({
        "join":input["join"],"applied_join":applied,"holes":2,"section_m":[6.,3.],
        "wall_m":wall,"turn_deg":input["turn_deg"],
        "path_xz_m":route.map(|p|[p.x,p.y]),
    });
    display(&result.vertices, indices, summary)
}

/// 只在显示阶段选取特征线，体积基于实际三角边界。
pub(super) fn display(
    vertices: &[XYZ<f64>],
    indices: &[[usize; 3]],
    mut summary: Value,
) -> Result<Output, String> {
    let props = integrate_triangle_boundary(vertices, indices, MeshMeasureOptions::default())
        .map_err(|e| format!("{e:?}"))?;
    let triangles = indices
        .iter()
        .map(|t| {
            t.map(|i| {
                let p = vertices[i];
                [p.x, p.y, p.z]
            })
        })
        .collect();
    // f32 只供显示特征边选择。量测、端面和回执坐标保留原 f64，显示端只画线。
    let display = IndexedTriangleMesh {
        vertices: vertices
            .iter()
            .map(|p| [p.x as f32, p.y as f32, p.z as f32])
            .collect(),
        triangles: indices.to_vec(),
    };
    let features = build_source_mesh_presentation(
        &display,
        MeshPresentationOptions {
            repair_winding: false,
            ..Default::default()
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    let lines = features
        .feature_edges
        .into_iter()
        .map(|edge| {
            let points = edge
                .into_iter()
                .map(|i| {
                    let p = vertices[i];
                    [p.x, p.y, p.z]
                })
                .collect();
            crate::model::line(points, "#235680")
        })
        .collect();
    summary["vertices"] = json!(vertices.len());
    summary["triangles"] = json!(indices.len());
    summary["volume_m3"] = json!(props.boundary_signed_volume);
    Ok(Output::mesh(summary, triangles, lines))
}
