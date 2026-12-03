use crate::model::*;
use serde_json::{Value, json};

/// 原代际身份：删除/槽复用不会使旧句柄重新有效。
pub fn arena(v: &Value) -> Result<Output, String> {
    let len = v["values"].as_array().map_or(0, Vec::len);
    if !(2..=8).contains(&len) {
        return Err("Arena example requires 2–8 values".into());
    }
    let values = array(v, "values", len)?;
    let remove = count(v, "remove", 0, len - 1)?;
    let replacement = number(v, "replacement", -10., 10.)? as f32;
    let mut arena = rcmg::core::identity::GenerationalArena::new();
    let handles = values
        .iter()
        .map(|x| arena.insert(*x).map_err(|e| format!("{e:?}")))
        .collect::<Result<Vec<_>, _>>()?;
    let old = handles[remove];
    let removed = arena.remove(old);
    let new = arena.insert(replacement).map_err(|e| format!("{e:?}"))?;
    let mut lines = values
        .iter()
        .enumerate()
        .map(|(i, x)| {
            line(
                vec![[i as f64, 0., 0.], [i as f64, *x as f64, 0.]],
                "#a2afc5",
            )
        })
        .collect::<Vec<_>>();
    lines.extend(arena.iter().map(|(h, x)| {
        line(
            vec![
                [h.index() as f64, 0., 0.],
                [h.index() as f64, *x as f64, 0.],
            ],
            "#148563",
        )
    }));
    let labels = arena
        .iter()
        .map(|(h, _)| Label {
            point: [h.index() as f64, 0., 0.],
            text: format!("{}:g{}", h.index(), h.generation()),
        })
        .collect();
    Ok(Output::plot(
        json!({"removed":removed,"old_handle":[old.index(),old.generation()],"new_handle":[new.index(),new.generation()],"old_handle_valid":arena.contains(old),"replacement":arena.get(new),"active":arena.len(),"slots":arena.slot_count()}),
        lines,
    ).with_labels(labels))
}
