//! 批输入的逐点定位提示。只为定位选择起点，插入顺序、判号和来源不变。
//! 按 Morton 顺序建双链，从最后的作者点向前删除，删除时左右邻点必已先插入。
//! 排序 O(n log n)，删除与选点 O(n)。后端仍保留原有层次索引供编辑及查询。
use super::Site;
use alloc::{vec, vec::Vec};
use rcmg_core::XY;

// 将两个 32 位无符号坐标交织成一个排序键。键相同时以下标消歧，不能用键合点。
fn spread(mut v: u64) -> u64 {
    v = (v | (v << 16)) & 0x0000_ffff_0000_ffff;
    v = (v | (v << 8)) & 0x00ff_00ff_00ff_00ff;
    v = (v | (v << 4)) & 0x0f0f_0f0f_0f0f_0f0f;
    v = (v | (v << 2)) & 0x3333_3333_3333_3333;
    (v | (v << 1)) & 0x5555_5555_5555_5555
}

pub(super) fn predecessors(sites: &[Site]) -> Vec<usize> {
    let n = sites.len();
    if n < 128 {
        return Vec::new();
    }
    let mut lo = sites[0].point_m;
    let mut hi = lo;
    for p in sites {
        lo.x = lo.x.min(p.point_m.x);
        lo.y = lo.y.min(p.point_m.y);
        hi.x = hi.x.max(p.point_m.x);
        hi.y = hi.y.max(p.point_m.y);
    }
    let scale = |span: f64| {
        if span > 0. {
            u32::MAX as f64 / span
        } else {
            0.
        }
    };
    let factor = XY::new(scale(hi.x - lo.x), scale(hi.y - lo.y));
    let mut keys: Vec<_> = sites
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let x = ((s.point_m.x - lo.x) * factor.x) as u32;
            let y = ((s.point_m.y - lo.y) * factor.y) as u32;
            (spread(x as u64) | (spread(y as u64) << 1), i)
        })
        .collect();
    keys.sort_unstable();
    let mut neighbors = vec![[n; 2]; n];
    for pair in keys.windows(2) {
        let (left, right) = (pair[0].1, pair[1].1);
        neighbors[left][1] = right;
        neighbors[right][0] = left;
    }
    drop(keys);
    let mut result = vec![0; n];
    for i in (1..n).rev() {
        let [left, right] = neighbors[i];
        let p = sites[i].point_m;
        let score = |j: usize| {
            if j == n {
                return f64::INFINITY;
            }
            let q = sites[j].point_m;
            let (dx, dy) = (p.x - q.x, p.y - q.y);
            dx * dx + dy * dy
        };
        let best = if right == n || score(left) < score(right) {
            left
        } else {
            right
        };
        debug_assert!(best < i);
        result[i] = best;
        if left != n {
            neighbors[left][1] = right;
        }
        if right != n {
            neighbors[right][0] = left;
        }
    }
    result
}
