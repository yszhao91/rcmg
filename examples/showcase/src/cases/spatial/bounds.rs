use super::input;
use crate::model::{Output, array64};
use rcmg_spatial::{
    BvhBuildOptions, BvhBuildStrategy, BvhIndex, DynamicAabbTree, OctreeIndex, PackedRTree,
    RStarTree, UniformGridIndex,
};
use serde_json::{Value, json};

/// 静态后端显示一次建树查询；动态后端额外执行移动与删除，原ID保持不变。
pub fn run(id: &str, v: &Value) -> Result<Output, String> {
    let mut entries = input::boxes(v)?;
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
            let tree = BvhIndex::build_with_options(
                entries.clone(),
                BvhBuildOptions {
                    strategy: BvhBuildStrategy::LinearMorton,
                    ..Default::default()
                },
            );
            let raw = input::ids(tree.query_intersections(&query));
            // 叶查询返回候选；保留原回执，再调用原AABB相交完成此例的窄相。
            initial = raw
                .iter()
                .copied()
                .filter(|id| entries[*id].1.intersects(&query))
                .collect();
            candidates = Some(raw);
        }
        _ => {
            let moved = input::aabb(&array64(v, "move_first", 6)?)?;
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
    let final_hits = removed_hits.as_ref().unwrap_or(&initial);
    Ok(input::scene(
        json!({"backend":id,"coordinate_type":"f32","initial_overlap":initial,"raw_leaf_candidates":candidates,
        "after_move":moved_hits,"after_remove_last":removed_hits,"display":"final state; stable original IDs"}),
        &entries,
        query,
        final_hits,
    ))
}
