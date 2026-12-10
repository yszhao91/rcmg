//! 有界真实操作与前后回执；被拒绝操作明确记录error/value:null，不返回伪编辑成功。
use super::{
    author::author,
    display::{describe, scene},
};
use crate::model::{Frame, Output, count};
use serde_json::{Value, json};
pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let mut model = author(id, v)?;
    let before = describe(&model);
    let before_scene = scene(&model, false)?;
    let budget = count(v, "max_entries", 0, 100000)?;
    let result = match id {
        "topo-delete-leaf" => model.kill_edge_vertex(0, budget),
        "topo-join-faces" => model.kill_edge_face(1, 0, budget),
        "topo-join-edges" => model.join_edge_kill_vertex(1, budget),
        "topo-split-edge" => model.split_edge_make_vertex(1, budget),
        _ => return Err(format!("Unknown topology demo: {id}")),
    };
    let after = describe(&model);
    let after_scene = scene(&model, true)?;
    let mut summary = json!({"operation":id,"before":before,"after":after,"geometry_units":"m",
        "topology_only_not_exact_cad_certificate":true});
    match result {
        Ok(r) => {
            summary["status"] = json!("committed");
            summary["error"] = Value::Null;
            summary["map"] =
                json!({"vertices":r.map.vertices,"edges":r.map.edges,"faces":r.map.faces});
            summary["created"] =
                json!({"vertex":r.created_vertex,"edge":r.created_edge,"face":r.created_face});
        }
        Err(error) => {
            summary["status"] = json!("rejected");
            summary["error"] = json!(format!("{error:?}"));
            summary["value"] = Value::Null;
            summary["source_unchanged"] = json!(before == after);
        }
    }
    Ok(Output {
        summary,
        scene: after_scene.clone(),
        frames: vec![
            Frame {
                title: "操作前 / Before".into(),
                summary: json!({"topology":before}),
                scene: before_scene,
            },
            Frame {
                title: "操作后 / After".into(),
                summary: json!({"topology":after}),
                scene: after_scene,
            },
        ],
    })
}
