//! 原生内边界的只读消费者；使用Topo原类型及唯一归属算法，显示使用native UV。
use crate::model::{Label, Output, line};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::pcurve_domain::{
    ParameterInnerBoundary, assign_face_inner_boundaries, project_face_inner_boundaries,
};
use rcmg_topo::{ExactParameterFaceDomain, PCurveDomainOptions, ParameterFaceLocation};
use serde::Deserialize;
use serde_json::{Value, json};
mod source;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    point_uv: [f32; 2],
    separator_uv: [f32; 4],
    world_scale_m: f32,
    skew: f32,
    mirror_u: bool,
}

pub fn run(value: &Value) -> Result<Output, String> {
    let input: Input = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    let [left, bottom, right, top] = input.separator_uv;
    if !input.world_scale_m.is_finite()
        || input.world_scale_m <= 0.
        || !input.skew.is_finite()
        || input
            .point_uv
            .into_iter()
            .chain(input.separator_uv)
            .any(|v| !v.is_finite())
        || left >= right
        || bottom >= top
    {
        return Err("需要有限native UV、有序分隔矩形及正的世界尺度m".into());
    }
    let scale = input.world_scale_m;
    let plane = PlaneSurface {
        origin: XYZ::ZERO,
        u_axis: XYZ::new(if input.mirror_u { -scale } else { scale }, 0., 0.),
        v_axis: XYZ::new(input.skew * scale, scale, 0.),
    };
    let (topology, face) = source::build(plane, input.point_uv)?;
    let before = format!("{topology:?}");
    let options = PCurveDomainOptions::default();
    let domain =
        ExactParameterFaceDomain::from_topology(&topology, face).map_err(|e| e.to_string())?;
    if domain
        .tessellate(options)
        .map_err(|e| e.to_string())?
        .classify(input.point_uv)
        != ParameterFaceLocation::Inside
    {
        return Err("本例的点记录须位于原面材料内部".into());
    }
    let separator = source::rectangle([left, bottom, right, top]);
    let captured = assign_face_inner_boundaries(&topology, face, &separator, 0., options)
        .map_err(|e| e.to_string())?;
    let records = project_face_inner_boundaries(&topology, face).map_err(|e| e.to_string())?;
    let display = |p: [f32; 2]| [f64::from(p[0]), f64::from(p[1]), 0.];
    let mut lines = Vec::new();
    for (boundary, color) in [(&domain.outer, "#245eae"), (&separator, "#24866a")]
        .into_iter()
        .chain(domain.holes.iter().map(|b| (b, "#c36a25")))
    {
        let mut points = boundary.tessellate(options).map_err(|e| e.to_string())?;
        if let Some(first) = points.first().copied() {
            points.push(first);
        }
        lines.push(line(points.into_iter().map(display).collect(), color));
    }
    let mut labels = Vec::new();
    let mut receipt = Vec::new();
    for item in records {
        match item {
            ParameterInnerBoundary::Material { loop_id, .. } => {
                receipt.push(json!({"loop_id":loop_id.0,"kind":"material"}));
            }
            ParameterInnerBoundary::DeclaredPoint {
                loop_id,
                vertex_id,
                parameter_point,
            } => {
                receipt.push(json!({"loop_id":loop_id.0,"kind":"declared_point",
                    "vertex_id":vertex_id.0,"parameter_point":parameter_point}));
                labels.push(Label {
                    point: display(parameter_point),
                    text: format!("Loop {} / Vertex {}", loop_id.0, vertex_id.0),
                });
                let [x, y] = parameter_point;
                lines.push(line(
                    vec![display([x - 0.02, y]), display([x + 0.02, y])],
                    "#b24d77",
                ));
                lines.push(line(
                    vec![display([x, y - 0.02]), display([x, y + 0.02])],
                    "#b24d77",
                ));
            }
        }
    }
    if before != format!("{topology:?}") {
        return Err("只读查询修改了原拓扑".into());
    }
    Ok(Output::plot(json!({
        "boundaries":receipt,"captured_loop_ids":captured.iter().map(|id|id.0).collect::<Vec<_>>(),
        "raw_inner_boundary_count":topology.faces[face.0].inner_loops.len(),
        "material_hole_count":domain.holes.len(),"source_unchanged":true,
        "world_scale_m":scale,"skew":input.skew,"mirror_u":input.mirror_u,
        "display_coordinates":"native UV (dimensionless)","source_scalar":"f32",
        "scope":"材料孔与已声明平面点边界的只读归属；不授予整曲线退化证明"
    }),lines).with_labels(labels))
}
