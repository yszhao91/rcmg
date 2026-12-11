//! 流形与局部绕序分开演示，不将拓扑通过等同于实体几何认证。
mod author;
mod display;
use crate::model::{Output, number};
use rcmg_topo::TopologyValidator;
use serde_json::{Value, json};
pub fn run(id: &str, input: &Value) -> Result<Output, String> {
    let (m, shell) = author::prepare(input)?;
    let validator = TopologyValidator::new(&m);
    let result = if id == "topo-manifold-check" {
        validator.is_manifold(&shell)
    } else {
        validator.check_orientation(&shell)
    };
    let (scene, preview_rejections) = display::scene(
        &m,
        &shell,
        result.as_ref().err(),
        number(input, "normal_length_m", 0.001, 20.)?,
    );
    let summary = json!({"operation":id,"accepted":result.is_ok(),"error":result.err().map(|e|format!("{e:?}")),
  "source":super::topology_edit::describe_boundary(&m),"shell_faces":shell.faces,"preview_rejections":preview_rejections,
  "precision":"original f32 BRep, no coordinate welding","scope":"topological incidence/local winding only; not outward orientation, embedding, containment or a volume certificate"});
    Ok(Output {
        summary,
        scene,
        frames: vec![],
    })
}
