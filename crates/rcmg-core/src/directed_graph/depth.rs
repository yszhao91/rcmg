//! 保留根和邻接次序的非递归完成序，供SCC与依赖后序复用。

use alloc::{collections::BTreeMap, vec::Vec};

/// 深度优先遍历结果；有环时完成序不能解释为拓扑顺序。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepthFirstOrder<N> {
    /// 邻接后于子节点退出的完成序，每个可达身份只输出一次。
    pub finished: Vec<N>,
    /// 是否遇到指向活动祖先的边（含自环）。
    pub cyclic: bool,
}

/// 按根及邻接枚举次序生成完成序，不复制邻接、不占用递归调用栈。
///
/// 邻接闭包须借用稳定快照；Ord/Eq一致。根可重复，也可包含不连通节点。
/// 所有可达身份均参与；闭包返回空邻接即叶子，不要求根列举全部可达节点。
/// source→target表示依赖边时，本完成序就是依赖先行序；相反边方向需反转。
pub fn depth_first_finish<N, Roots, Adjacent, Neighbors>(
    roots: Roots,
    adjacent: Adjacent,
) -> DepthFirstOrder<N>
where
    N: Ord + Clone,
    Roots: IntoIterator<Item = N>,
    Adjacent: Fn(&N) -> Neighbors,
    Neighbors: IntoIterator<Item = N>,
{
    let mut marks = BTreeMap::new();
    let mut finished = Vec::new();
    let mut stack = Vec::new();
    let mut cyclic = false;
    for root in roots {
        if marks.contains_key(&root) {
            continue;
        }
        marks.insert(root.clone(), false);
        stack.push((root.clone(), adjacent(&root).into_iter()));
        while let Some((_, neighbors)) = stack.last_mut() {
            if let Some(next) = neighbors.next() {
                match marks.get(&next) {
                    Some(false) => cyclic = true,
                    Some(true) => {}
                    None => {
                        marks.insert(next.clone(), false);
                        stack.push((next.clone(), adjacent(&next).into_iter()));
                    }
                }
            } else {
                let (node, _) = stack.pop().expect("活动栈必有当前节点");
                marks.insert(node.clone(), true);
                finished.push(node);
            }
        }
    }
    DepthFirstOrder { finished, cyclic }
}
