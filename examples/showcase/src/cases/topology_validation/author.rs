//! 只生成有限演示作者记录；验证和关联规则全部由Topo执行。
use crate::model::number;
use rcmg_core::XYZ;
use rcmg_topo::{BRep, Shell};
use serde_json::Value;

fn vertex(m: &mut BRep, p: [f64; 3]) -> usize {
    m.add_vertex(XYZ::new(p[0] as f32, p[1] as f32, p[2] as f32))
}
fn face(m: &mut BRep, vertices: &[usize]) -> usize {
    let edges = (0..vertices.len())
        .map(|i| m.add_edge(vertices[i], vertices[(i + 1) % vertices.len()]))
        .collect();
    m.add_face(edges)
}
fn index(v: &Value) -> Result<usize, String> {
    v.as_u64()
        .filter(|&v| v <= u32::MAX as u64)
        .and_then(|v| usize::try_from(v).ok())
        .ok_or_else(|| "Expected32-bit nonnegative demo index".into())
}
fn indices(v: &Value, max: usize) -> Result<Vec<usize>, String> {
    v.as_array()
        .filter(|v| v.len() <= max)
        .ok_or("Demo index budget")?
        .iter()
        .map(index)
        .collect()
}
fn manual(v: &Value) -> Result<(BRep, Shell), String> {
    let mut m = BRep::new();
    for p in super::super::sample_geometry::points(v, "vertices_m", 128)? {
        vertex(&mut m, p);
    }
    for edge in v["edges"]
        .as_array()
        .filter(|a| a.len() <= 256)
        .ok_or("At most256 edges")?
    {
        m.add_edge(index(&edge["start"])?, index(&edge["end"])?);
    }
    for face in v["faces"]
        .as_array()
        .filter(|a| a.len() <= 64)
        .ok_or("At most64 faces")?
    {
        let outer = indices(&face["outer"], 128)?;
        let id = m.add_face(outer);
        if let Some(holes) = face.get("holes") {
            for hole in holes
                .as_array()
                .filter(|a| a.len() <= 16)
                .ok_or("At most16 holes")?
            {
                m.faces[id].add_hole(indices(hole, 128)?);
            }
        }
    }
    let selected = if v.get("shell_faces").is_none_or(Value::is_null) {
        (0..m.faces.len()).collect()
    } else {
        indices(&v["shell_faces"], 64)?
    };
    Ok((m, Shell::new(selected)))
}

pub(super) fn prepare(v: &Value) -> Result<(BRep, Shell), String> {
    if v.get("vertices_m").is_some_and(|v| !v.is_null()) {
        return manual(v);
    }
    let s = number(v, "scale_m", 0.05, 50.)?;
    let h = number(v, "height_m", 0.02, 20.)?;
    let reverse = v["reverse_second"]
        .as_bool()
        .ok_or("Expected reverse_second boolean")?;
    let split = v["split_vertex"]
        .as_bool()
        .ok_or("Expected split_vertex boolean")?;
    let mut m = BRep::new();
    let mut faces = vec![];
    match v["shape"].as_str().ok_or("Expected shape")? {
        "pair" | "bad_reference" => {
            for p in [[0., 0., 0.], [s, 0., 0.], [0., s, 0.], [0., 0., h]] {
                vertex(&mut m, p);
            }
            let shared = m.add_edge(0, 1);
            let a = m.add_edge(1, 2);
            let b = m.add_edge(2, 0);
            faces.push(m.add_face(vec![shared, a, b]));
            let a = m.add_edge(1, 3);
            let b = m.add_edge(3, 0);
            let mut ring = vec![shared, a, b];
            if reverse {
                ring.reverse();
            }
            faces.push(m.add_face(ring));
            if v["shape"] == "bad_reference" {
                m.faces[0].outer_loop[2] = 999;
            }
        }
        "pinched" => {
            for p in [
                [0., 0., 0.],
                [s, 0., 0.],
                [0., s, 0.],
                [-s, 0., 0.],
                [0., -s, h],
            ] {
                vertex(&mut m, p);
            }
            let origin = if split {
                vertex(&mut m, [0., 0., 0.])
            } else {
                0
            };
            faces.push(face(&mut m, &[0, 1, 2]));
            faces.push(face(&mut m, &[origin, 3, 4]));
        }
        "hole_pair" | "hole_overuse" => {
            for p in [
                [-2. * s, -2. * s, 0.],
                [2. * s, -2. * s, 0.],
                [2. * s, 2. * s, 0.],
                [-2. * s, 2. * s, 0.],
                [-0.5 * s, -0.5 * s, 0.],
                [0.5 * s, -0.5 * s, 0.],
                [0.5 * s, 0.5 * s, 0.],
                [-0.5 * s, 0.5 * s, 0.],
                [0., 0., h],
                [0., 0., -h],
            ] {
                vertex(&mut m, p);
            }
            let outer = face(&mut m, &[0, 1, 2, 3]);
            // 内孔与外环反向；示例不借材料三角化的自动翻向掩盖作者绕序。
            let hole = [4, 7, 6, 5];
            let ring: Vec<_> = (0..4)
                .map(|i| m.add_edge(hole[i], hole[(i + 1) % 4]))
                .collect();
            m.faces[outer].inner_loops.push(ring.clone());
            faces.push(outer);
            let count = if v["shape"] == "hole_overuse" { 2 } else { 1 };
            let (start, end) = (m.edges[ring[0]].start, m.edges[ring[0]].end);
            for top in [8, 9].into_iter().take(count) {
                let a = m.add_edge(end, top);
                let b = m.add_edge(top, start);
                let mut wall = vec![ring[0], a, b];
                if reverse {
                    wall.reverse();
                }
                faces.push(m.add_face(wall));
            }
        }
        _ => return Err("Unknown topology shape".into()),
    }
    Ok((m, Shell::new(faces)))
}
