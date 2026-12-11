//! 三角边关联与绕序传播的唯一正文；诊断不等于几何嵌入认证。
use alloc::{
    collections::{BTreeMap, VecDeque},
    vec,
    vec::Vec,
};

/// 保留原三角和顶点身份的绕序投影，不焊接坐标。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TriangleWinding {
    /// 与输入一一对应，只允许交换每个三角的后两个顶点。
    pub triangles: Vec<[usize; 3]>,
    /// 按输入种子顺序编号的边连通分量。
    pub components: Vec<usize>,
    /// 每条非退化无向边恰有两次 use；不证明空间闭合或无自交。
    pub closed_incidence: bool,
    /// 无退化索引边、非流形边或定向矛盾；不是嵌入证书。
    pub consistent: bool,
}
pub(crate) fn triangle_edges(t: [usize; 3]) -> [(usize, usize); 3] {
    [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]
}
pub(crate) fn order(e: (usize, usize)) -> (usize, usize) {
    if e.0 <= e.1 { e } else { (e.1, e.0) }
}

/// 关联构建 O(T log E)，传播 O(T+E)；非流形边用星形关联，避免 k² 邻接展开。
/// 回调为访问/复制/邻接项计费，原错误直接返回；分配自身不是 fallible/可中断保证。
/// 非流形/非可定向输入仍给尽力绕序，但 `consistent=false`，物理消费者必须拒绝。
pub fn orient_triangle_winding_with_work<E>(
    triangles: &[[usize; 3]],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<TriangleWinding, E> {
    work(triangles.len())?;
    let mut edge_ids = vec![[0; 3]; triangles.len()];
    let mut keys = BTreeMap::<(usize, usize), usize>::new();
    let mut uses = Vec::<Vec<(usize, bool)>>::new();
    let mut consistent = true;
    for (face, t) in triangles.iter().copied().enumerate() {
        work(3)?;
        for (slot, e) in triangle_edges(t).into_iter().enumerate() {
            consistent &= e.0 != e.1;
            let id = *keys.entry(order(e)).or_insert_with(|| {
                let id = uses.len();
                uses.push(Vec::new());
                id
            });
            uses[id].push((face, e.0 <= e.1));
            edge_ids[face][slot] = id;
        }
    }
    // 直接沿稠密边ID访问原use，不再构造一份逐三角Vec邻接图。
    drop(keys);
    let mut closed = !triangles.is_empty();
    for incidences in &uses {
        work(incidences.len())?;
        closed &= incidences.len() == 2;
        consistent &= incidences.len() <= 2;
    }
    let mut flips = vec![None; triangles.len()];
    let mut components = vec![0; triangles.len()];
    let mut component = 0;
    for seed in 0..triangles.len() {
        work(1)?;
        if flips[seed].is_some() {
            continue;
        }
        flips[seed] = Some(false);
        let mut queue = VecDeque::from([seed]);
        while let Some(face) = queue.pop_front() {
            work(4)?;
            components[face] = component;
            let current = flips[face].unwrap_or(false);
            for (slot, &edge) in edge_ids[face].iter().enumerate() {
                let incidences = &uses[edge];
                let first = incidences[0].0;
                let pair = triangle_edges(triangles[face])[slot];
                let direction = pair.0 <= pair.1;
                let adjacent = if face == first {
                    &incidences[1..]
                } else {
                    &incidences[..1]
                };
                work(adjacent.len())?;
                for &(other, other_direction) in adjacent {
                    let required = current ^ (direction == other_direction);
                    match flips[other] {
                        None => {
                            flips[other] = Some(required);
                            queue.push_back(other);
                        }
                        Some(v) => consistent &= v == required,
                    }
                }
            }
        }
        component += 1;
    }
    drop(uses);
    drop(edge_ids);
    work(triangles.len())?;
    let mut output = triangles.to_vec();
    for (t, flip) in output.iter_mut().zip(flips) {
        if flip == Some(true) {
            t.swap(1, 2);
        }
    }
    Ok(TriangleWinding {
        triangles: output,
        components,
        closed_incidence: closed,
        consistent,
    })
}
