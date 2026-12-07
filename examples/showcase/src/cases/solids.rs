use crate::model::*;
use rcmg_core::XYZ;
use rcmg_spatial::bsp_tree::Triangle;
use serde_json::{Value, json};

// 示例作者输入：固定外向六面盒，不借用布尔结果反造预期输入。
pub fn cube(origin: [f32; 3], side: f32) -> Vec<Triangle> {
    let p = [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [1., 0., 1.],
        [1., 1., 1.],
        [0., 1., 1.],
    ]
    .map(|p| {
        XYZ::new(
            origin[0] + p[0] * side,
            origin[1] + p[1] * side,
            origin[2] + p[2] * side,
        )
    });
    [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [3, 7, 6, 2],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
    ]
    .into_iter()
    .flat_map(|[a, b, c, d]| {
        [
            Triangle::new(p[a], p[b], p[c]),
            Triangle::new(p[a], p[c], p[d]),
        ]
    })
    .collect()
}

/// 原闭合三角实体 BooleanEngine，保留真实拓扑重建和诊断。
pub fn boolean(v: &Value) -> Result<Output, String> {
    use rcmg_algo::boolean::BooleanEngine;
    use rcmg_topo::BooleanOp;
    let offset = array(v, "offset", 3)?;
    let side = number(v, "side", 0.1, 4.)? as f32;
    let op = match v.get("operation").and_then(Value::as_str) {
        Some("union") => BooleanOp::Union,
        Some("intersection") => BooleanOp::Intersection,
        Some("difference") => BooleanOp::Difference,
        Some("xor") => BooleanOp::SymmetricDifference,
        _ => return Err("Unknown Boolean operation".into()),
    };
    let a = cube([0.; 3], side);
    let b = cube([offset[0], offset[1], offset[2]], side);
    let outlines = a
        .iter()
        .chain(&b)
        .map(|t| {
            let mut p = t.vertices.map(xyz).to_vec();
            p.push(p[0]);
            line(p, "#a2afc5")
        })
        .collect();
    let result = BooleanEngine::new(1e-5)
        .execute(a, b, op)
        .map_err(|e| format!("Boolean rejected input: {e:?}"))?;
    let triangles = result
        .triangles
        .iter()
        .map(|t| t.vertices.map(xyz))
        .collect();
    Ok(Output::mesh(
        json!({"operation":v["operation"],"input_triangles":24,"output_triangles":result.triangles.len(),
        "topology_rebuilt":result.mesh.is_some(),"removed_degenerate":result.diagnostics.removed_degenerate,
        "scope":"Closed outward-oriented boxes; not arbitrary B-Rep certification"}),
        triangles,
        outlines,
    ))
}
