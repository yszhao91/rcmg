//! 只将原BRep投影为显示数据；面填充调用原Mesh三角化，不在JS复制拓扑操作。
use crate::model::{Label, Scene, line};
use rcmg_mesh::triangulation::{
    PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon,
};
use rcmg_topo::BRep;
use serde_json::{Value, json};
pub(crate) fn describe(m: &BRep) -> Value {
    let mut data = describe_boundary(m);
    data["vertex_edges"] = json!(m.vertices.iter().map(|v| &v.edges).collect::<Vec<_>>());
    for (value, edge) in data["edges"]
        .as_array_mut()
        .expect("内部边投影为数组")
        .iter_mut()
        .zip(&m.edges)
    {
        value["faces"] = json!([edge.left_face, edge.right_face]);
    }
    data["counts"] = json!([m.vertices.len(), m.edges.len(), m.faces.len()]);
    data["euler"] = json!(m.euler_characteristic());
    data
}
/// 验证示例只投影原引用；不把可能过期的全局邻接缓存当成所选壳的真实关联。
pub(crate) fn describe_boundary(m: &BRep) -> Value {
    json!({"vertices_m":m.vertices.iter().map(|v|[v.position.x,v.position.y,v.position.z]).collect::<Vec<_>>(),
        "edges":m.edges.iter().map(|e|json!({"start":e.start,"end":e.end})).collect::<Vec<_>>(),
        "faces":m.faces.iter().map(|f|json!({"outer":f.outer_loop,"holes":f.inner_loops})).collect::<Vec<_>>()})
}
pub(super) fn scene(m: &BRep, after: bool) -> Result<Scene, String> {
    let coordinates = m
        .vertices
        .iter()
        .map(|v| {
            [
                v.position.x as f64,
                v.position.y as f64,
                v.position.z as f64,
            ]
        })
        .collect::<Vec<_>>();
    let mut triangles = Vec::new();
    for face in &m.faces {
        let ring = |edges: &[usize]| -> Result<Vec<PlanarPolygonVertex<usize>>, String> {
            Ok(m.boundary_vertices(edges)
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(|id| PlanarPolygonVertex {
                    point: [coordinates[id][0], coordinates[id][1]],
                    payload: id,
                })
                .collect())
        };
        let outer = ring(&face.outer_loop)?;
        let holes = face
            .inner_loops
            .iter()
            .map(|r| ring(r))
            .collect::<Result<Vec<_>, _>>()?;
        let result = triangulate_planar_polygon(
            &outer,
            &holes,
            PolygonTriangulationOptions {
                distance_tolerance: 1e-7,
            },
        )
        .map_err(|e| e.to_string())?;
        triangles.extend(result.into_iter().map(|t| t.map(|id| coordinates[id])));
    }
    let color = if after { "#148563" } else { "#315bd0" };
    let mut lines = m
        .edges
        .iter()
        .map(|e| line(vec![coordinates[e.start], coordinates[e.end]], color))
        .collect::<Vec<_>>();
    // 顶点点标记是真实原表项，不能只画一条外观不变的线掩盖删点/拆边。
    lines.extend(coordinates.iter().map(|&p| line(vec![p], "#c44b30")));
    let labels = coordinates
        .iter()
        .enumerate()
        .map(|(id, &point)| Label {
            point,
            text: format!("V{id}"),
        })
        .collect();
    Ok(Scene {
        dimension: 2,
        lines,
        triangles,
        labels,
    })
}
