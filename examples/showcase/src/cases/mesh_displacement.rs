//! 原IndexedPolygonMesh顶点变形；显示真实多边形边，绝不将三角化对角线当物体边。
use crate::model::{Frame, Output, Scene, count, line, number};
use rcmg_core::XYZ;
use rcmg_mesh::{
    IndexedPolygonMesh, MeshDisplacementLimits, displace_vertices_by_face_normals,
    triangulate_simple_polygon_3d,
};
use serde_json::{Value, json};

fn preview(points: &[[f64; 3]], faces: &[Vec<usize>], color: &'static str) -> (Scene, Vec<String>) {
    let mut scene = Scene {
        dimension: 3,
        lines: vec![],
        triangles: vec![],
        labels: vec![],
    };
    let mut diagnostics = vec![];
    for (index, face) in faces.iter().enumerate() {
        let Some(loop_points) = face
            .iter()
            .map(|&i| points.get(i).copied())
            .collect::<Option<Vec<_>>>()
        else {
            diagnostics.push(format!(
                "Face {index}: invalid vertex reference; no invented preview"
            ));
            continue;
        };
        if loop_points.is_empty() {
            continue;
        }
        let mut outline = loop_points.clone();
        outline.push(loop_points[0]);
        scene.lines.push(line(outline, color));
        let xyz: Vec<_> = loop_points
            .iter()
            .map(|p| XYZ::new(p[0], p[1], p[2]))
            .collect();
        match triangulate_simple_polygon_3d(&xyz, 1e-8) {
            Ok(triangles) => scene
                .triangles
                .extend(triangles.iter().map(|t| t.map(|i| loop_points[i]))),
            Err(e) => diagnostics.push(format!(
                "Face {index}: {e:?}; outline retained without fake fill"
            )),
        }
    }
    (scene, diagnostics)
}
pub fn run(v: &Value) -> Result<Output, String> {
    let vertices = super::sample_geometry::points(v, "vertices_m", 256)?;
    let faces = v["faces"]
        .as_array()
        .filter(|f| f.len() <= 128)
        .ok_or("Demo face budget")?
        .iter()
        .map(|f| {
            f.as_array()
                .filter(|f| f.len() <= 64)
                .ok_or("Demo face corner budget")?
                .iter()
                .map(|i| {
                    i.as_u64()
                        .and_then(|n| usize::try_from(n).ok())
                        .ok_or("Expected vertex index")
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mesh = IndexedPolygonMesh { vertices, faces };
    let original = mesh.clone();
    let limits = MeshDisplacementLimits {
        max_vertices: count(v, "max_vertices", 0, 1024)?,
        max_faces: count(v, "max_faces", 0, 1024)?,
        max_corners: count(v, "max_corners", 0, 8192)?,
        max_face_corners: count(v, "max_face_corners", 0, 1024)?,
    };
    let d = number(v, "distance_m", -2., 2.)?;
    let (initial, initial_diagnostics) = preview(&mesh.vertices, &mesh.faces, "#8796ac");
    let mut scene = initial.clone();
    let summary = match displace_vertices_by_face_normals(&mesh, d, limits, |_| true) {
        Ok(moved) => {
            let (mut result, diagnostics) = preview(&moved, &mesh.faces, "#285ed0");
            result.lines.extend(initial.lines.clone());
            for (&a, &b) in mesh.vertices.iter().zip(&moved) {
                result.lines.push(line(vec![a, b], "#d4871c"));
            }
            scene = result;
            json!({"demo":"mesh-displacement","status":"displaced","error_reason":null,
                "result_vertices_m":moved,"faces":mesh.faces,"preview_diagnostics":diagnostics,
                "source_unchanged":mesh==original,"distance_m":d,
                "scope":"Vertex deformation; equal-weight unit face normals. Not equidistant solid shell offset"})
        }
        Err(e) => {
            json!({"demo":"mesh-displacement","status":"rejected","error_reason":format!("{e:?}"),
            "result_vertices_m":null,"source_unchanged":mesh==original})
        }
    };
    Ok(Output {
        summary: summary.clone(),
        scene: scene.clone(),
        frames: vec![
            Frame {
                title: "原多边形网格 / Source polygon mesh".into(),
                summary: json!({"vertices_m":mesh.vertices,
            "faces":mesh.faces,"preview_diagnostics":initial_diagnostics}),
                scene: initial,
            },
            Frame {
                title: "顶点变形（不是实体壳偏移） / Vertex deformation".into(),
                summary,
                scene,
            },
        ],
    })
}
