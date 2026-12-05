use super::input;
use crate::model::{Frame, Output, array64};
use rcmg_spatial::{
    BVH, BvhBuildOptions, BvhBuildStrategy, DynamicAabbTree, OctreeIndex, PackedRTree, RStarTree,
    UniformGridIndex,
};
use serde_json::{Value, json};

/// 静态后端显示一次建树查询；动态后端额外执行移动与删除，原ID保持不变。
pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let mut entries = input::boxes(v)?;
    let original_entries = entries.clone();
    let mut moved_box = None;
    let query = input::aabb(&array64(v, "query", 6)?)?;
    let mut moved_hits = None;
    let mut removed_hits = None;
    let mut candidates = None;
    let initial;
    match id {
        "spatial-packed" => {
            let tree = PackedRTree::build(entries.clone(), Default::default())
                .map_err(|e| format!("{e:?}"))?;
            initial = input::ids(tree.query_aabb(&query));
        }
        "spatial-lbvh" => {
            let raw_bounds: Vec<_> = entries.iter().map(|(_, b)| *b).collect();
            let mut tree = BVH::try_build_with_options(
                &raw_bounds,
                BvhBuildOptions {
                    strategy: BvhBuildStrategy::LinearMorton,
                    ..Default::default()
                },
                raw_bounds.len(),
            )
            .map_err(|e| e.to_string())?;
            let raw = tree.query_intersections(&query);
            initial = tree
                .query_aabb_intersections(&query)
                .map_err(|e| e.to_string())?;
            candidates = Some(raw);
            let refit = match v.get("refit_first") {
                None => false,
                Some(Value::Bool(value)) => *value,
                _ => return Err("refit_first必须为bool".into()),
            };
            if refit {
                let moved = input::aabb(&array64(v, "move_first", 6)?)?;
                let mut updated = raw_bounds;
                updated[0] = moved;
                tree.refit_checked(&updated).map_err(|e| e.to_string())?;
                moved_hits = Some(
                    tree.query_aabb_intersections(&query)
                        .map_err(|e| e.to_string())?,
                );
                entries[0].1 = moved;
            }
        }
        _ => {
            let moved = input::aabb(&array64(v, "move_first", 6)?)?;
            moved_box = Some(moved);
            let last = entries.len() - 1;
            match id {
                "spatial-dynamic" => {
                    let mut tree = DynamicAabbTree::build(entries.clone(), Default::default())
                        .map_err(|e| format!("{e:?}"))?;
                    initial = input::ids(tree.query_aabb(&query));
                    tree.update(&0, moved).map_err(|e| format!("{e:?}"))?;
                    moved_hits = Some(input::ids(tree.query_aabb(&query)));
                    tree.remove(&last);
                    removed_hits = Some(input::ids(tree.query_aabb(&query)));
                }
                "spatial-rstar" => {
                    let mut tree = RStarTree::build(entries.clone(), Default::default())
                        .map_err(|e| format!("{e:?}"))?;
                    initial = input::ids(tree.query_aabb(&query));
                    tree.update(&0, moved).map_err(|e| format!("{e:?}"))?;
                    moved_hits = Some(input::ids(tree.query_aabb(&query)));
                    tree.remove(&last);
                    removed_hits = Some(input::ids(tree.query_aabb(&query)));
                }
                "spatial-octree" => {
                    let root = entries
                        .iter()
                        .fold(moved, |root, (_, b)| root.union(b))
                        .expand(0.25);
                    let mut tree = OctreeIndex::build(root, entries.clone(), Default::default())
                        .map_err(|e| format!("{e:?}"))?;
                    initial = input::ids(tree.query_aabb(&query));
                    tree.update(&0, moved).map_err(|e| format!("{e:?}"))?;
                    moved_hits = Some(input::ids(tree.query_aabb(&query)));
                    tree.remove(&last);
                    removed_hits = Some(input::ids(tree.query_aabb(&query)));
                }
                "spatial-grid" => {
                    let mut tree = UniformGridIndex::build(entries.clone(), Default::default())
                        .map_err(|e| format!("{e:?}"))?;
                    initial = input::ids(tree.query_aabb(&query).map_err(|e| format!("{e:?}"))?);
                    tree.update(&0, moved).map_err(|e| format!("{e:?}"))?;
                    moved_hits = Some(input::ids(
                        tree.query_aabb(&query).map_err(|e| format!("{e:?}"))?,
                    ));
                    tree.remove(&last);
                    removed_hits = Some(input::ids(
                        tree.query_aabb(&query).map_err(|e| format!("{e:?}"))?,
                    ));
                }
                _ => return Err("Unknown bounds example".into()),
            }
            entries[0].1 = moved;
            entries.pop();
        }
    }
    let final_hits = removed_hits
        .as_ref()
        .or(moved_hits.as_ref())
        .unwrap_or(&initial);
    let mut output = input::scene(
        json!({"backend":id,"coordinate_type":"f32","initial_overlap":initial,"raw_leaf_candidates":candidates,
        "after_move":moved_hits,"after_remove_last":removed_hits,"display":"final state; stable original IDs"}),
        &entries,
        query,
        final_hits,
    );
    // 每帧绑定同一次查询的原生回执，显示移动/删除过程，而非仅画最终盒集合。
    if let (Some(moved), Some(moved_hits), Some(removed_hits)) =
        (moved_box, &moved_hits, &removed_hits)
    {
        let mut moved_entries = original_entries.clone();
        moved_entries[0].1 = moved;
        output.frames = vec![
            Frame {
                title: "建树后查询 / Initial query".into(),
                summary: json!({"hit_ids":initial}),
                scene: input::scene(json!({}), &original_entries, query, &initial).scene,
            },
            Frame {
                title: "移动对象 0 / Move object 0".into(),
                summary: json!({"hit_ids":moved_hits}),
                scene: input::scene(json!({}), &moved_entries, query, moved_hits).scene,
            },
            Frame {
                title: "删除最后对象 / Remove last object".into(),
                summary: json!({"hit_ids":removed_hits}),
                scene: output.scene.clone(),
            },
        ];
    }
    if let ("spatial-lbvh", Some(refitted)) = (id, &moved_hits) {
        output.frames = vec![
            Frame {
                title: "原始索引 / Initial index".into(),
                summary: json!({"hit_ids":initial}),
                scene: input::scene(json!({}), &original_entries, query, &initial).scene,
            },
            Frame {
                title: "原拓扑refit / Refit original topology".into(),
                summary: json!({"hit_ids":refitted}),
                scene: output.scene.clone(),
            },
        ];
    }
    Ok(output)
}
