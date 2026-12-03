use crate::model::*;
use rcmg_core::{Quat, XYZ};
use serde_json::{Value, json};

/// IFC 规则墙工程量：原 volume/surface_area/汇总 API，不称完整 IFC 几何导入。
pub fn bim(v: &Value) -> Result<Output, String> {
    let length = number(v, "length", 0.1, 20.)?;
    let height = number(v, "height", 0.1, 10.)?;
    let thickness = number(v, "thickness", 0.05, 2.)?;
    let wall = rcmg_bim::IfcWall::new(
        "wall-1".into(),
        "Demo wall".into(),
        XYZ::new(0., 0., 0.),
        Quat::IDENTITY,
        length,
        height,
        thickness,
    );
    let mut summary = rcmg_bim::QuantitySummary::new();
    summary.add_item(rcmg_bim::QuantityItem::volume(
        "wall-1".into(),
        "Wall".into(),
        wall.volume(),
    ));
    let profile = rcmg_cad::Profile::rectangle(length as f32, height as f32);
    let mesh = rcmg_cad::try_extrude(&profile, thickness as f32).map_err(|e| e.to_string())?;
    let triangles = mesh
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| {
            [
                xyz(mesh.vertices[t[0]]),
                xyz(mesh.vertices[t[1]]),
                xyz(mesh.vertices[t[2]]),
            ]
        })
        .collect();
    Ok(Output::mesh(
        json!({"volume_m3":wall.volume(),"area_m2":wall.surface_area(),"summary_volume_m3":summary.total_volume()}),
        triangles,
        vec![],
    ))
}
