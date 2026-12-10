//! 示例作者数据，不含编辑/求交/拓扑推断算法；长度为m。
use crate::model::number;
use rcmg_core::XYZ;
use rcmg_topo::BRep;
use serde_json::Value;
pub(super) fn author(id: &str, v: &Value) -> Result<BRep, String> {
    let w = number(v, "width_m", 0.05, 20.)? as f32;
    let h = number(v, "height_m", 0.05, 20.)? as f32;
    let mut m = BRep::new();
    let mut point = |x, y| {
        m.add_vertex(XYZ::new(x, y, 0.));
    };
    if id == "topo-delete-leaf" {
        for (x, y) in [(0., 0.), (w * 0.5, h), (w, 0.), (w * 2., 0.)] {
            point(x, y);
        }
        for (a, b) in [(0, 1), (0, 2), (2, 3)] {
            m.add_edge(a, b);
        }
    } else if id == "topo-join-edges" {
        let bend = number(v, "bend_ratio", 0., 1.)? as f32;
        for (x, y) in [(0., 0.), (w * 0.5, h * bend), (w, 0.)] {
            point(x, y);
        }
        m.add_edge(0, 1);
        m.add_edge(2, 1);
        if v["branch"].as_bool().ok_or("Missing branch boolean")? {
            let added = m.add_vertex(XYZ::new(w * 0.5, h * 1.5, 0.));
            m.add_edge(1, added);
        }
    } else {
        for (x, y) in [
            (0., 0.),
            (w, 0.),
            (2. * w, 0.),
            (2. * w, h),
            (w, h),
            (0., h),
        ] {
            point(x, y);
        }
        for (a, b) in [(0, 1), (1, 4), (4, 5), (5, 0), (1, 2), (2, 3), (3, 4)] {
            m.add_edge(a, b);
        }
        m.add_face(vec![0, 1, 2, 3]);
        m.add_face(vec![4, 5, 6, 1]);
        if v["with_hole"]
            .as_bool()
            .ok_or("Missing with_hole boolean")?
        {
            let start = m.vertices.len();
            let edge = m.edges.len();
            for (x, y) in [(0.25, 0.3), (0.25, 0.7), (0.6, 0.7), (0.6, 0.3)] {
                m.add_vertex(XYZ::new(x * w, y * h, 0.));
            }
            for i in 0..4 {
                m.add_edge(start + i, start + (i + 1) % 4);
            }
            m.faces[0].add_hole((edge..edge + 4).collect());
        }
    }
    m.rebuild_incidence(10000).map_err(|e| e.to_string())?;
    Ok(m)
}
