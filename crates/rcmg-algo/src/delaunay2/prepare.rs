//! 按输入顺序归组。索引表只记录候选，重复位置以规范化后的 f64 坐标为准。
//! 保留首出现顺序插入后端，不用输入重排偷换构建性能或共圆选择。
use super::{
    DelaunayError as Error, DelaunayOptions, Site,
    build::{Work, canonical, checked_point},
    cohort::Cohort,
};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XY;

pub(super) struct Prepared {
    pub authors: BTreeMap<u64, XY<f64>>,
    pub sites: Vec<Site>,
}
struct Staged {
    id: u64,
    point: XY<f64>,
}
pub(super) fn prepare<F: FnMut(usize) -> bool>(
    points: impl Iterator<Item = (u64, XY<f64>)>,
    count: usize,
    options: DelaunayOptions,
    work: &mut Work<'_, F>,
) -> Result<Prepared, Error> {
    let mut staged = Vec::with_capacity(count);
    for (first, (id, point)) in points.enumerate() {
        work.add(1)?;
        if first >= count {
            return Err(Error::InconsistentState);
        }
        checked_point(point)?;
        staged.push(Staged { id, point });
    }
    if staged.len() != count {
        return Err(Error::InconsistentState);
    }
    // BTreeMap的标准批收集以连续排序构建，仍只保一份权威原身份表和原坐标位模式。
    // 标准排序/一次后端调用之间可取消，内部不承诺指令级抢占；工作按记录而非比较计。
    work.add(count)?;
    let authors: BTreeMap<_, _> = staged.iter().map(|s| (s.id, s.point)).collect();
    if authors.len() != count {
        staged.sort_unstable_by_key(|s| s.id);
        let duplicate = staged
            .windows(2)
            .find(|w| w[0].id == w[1].id)
            .ok_or(Error::InconsistentState)?[0]
            .id;
        return Err(Error::DuplicateSource(duplicate));
    }
    work.add(count)?;
    let mut sites: Vec<Site> = Vec::with_capacity(count.min(options.max_sites));
    // 暂存表负载最多 1/2。连续探测设上限，病态冲突用有序表保证 O(n log n)。
    let capacity = count
        .checked_mul(2)
        .and_then(usize::checked_next_power_of_two)
        .ok_or(Error::Capacity)?;
    let mut slots = alloc::vec![usize::MAX; capacity];
    let mut spill = BTreeMap::new();
    for s in staged {
        work.add(1)?;
        let point = canonical(s.point);
        let slot = locate(&sites, &mut slots, &mut spill, point);
        if *slot != usize::MAX {
            sites[*slot].sources.insert(s.id);
        } else {
            if sites.len() >= options.max_sites {
                return Err(Error::Capacity);
            }
            *slot = sites.len();
            sites.push(Site {
                point_m: point,
                sources: Cohort::One(s.id),
            });
        }
    }
    work.add(sites.len())?;
    work.add(0)?;
    Ok(Prepared { authors, sites })
}

// 对每个分量单独混合高低位，网格和等半径点常共享大量有效位。
fn locate<'a>(
    sites: &[Site],
    slots: &'a mut [usize],
    spill: &'a mut BTreeMap<[u64; 2], usize>,
    point: XY<f64>,
) -> &'a mut usize {
    let key = [point.x.to_bits(), point.y.to_bits()];
    let mix = |bits: u64| (bits ^ (bits >> 32)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let hash = mix(key[0]).rotate_left(19) ^ mix(key[1]).rotate_left(37);
    let mask = slots.len() - 1;
    let mut i = hash as usize & mask;
    for _ in 0..32 {
        let index = slots[i];
        if index == usize::MAX || sites[index].point_m == point {
            return &mut slots[i];
        }
        i = (i + 1) & mask;
    }
    spill.entry(key).or_insert(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturated_table_retains_all_distinct_positions_and_duplicate_members() {
        // 刻意令所有后续输入溢出，确认碰撞不会合并不同坐标或拆开同点。
        let mut slots = [usize::MAX; 1];
        let mut spill = BTreeMap::new();
        let mut sites: Vec<Site> = Vec::new();
        for i in 0..200u64 {
            let p = XY::new((i % 100) as f64, 0.);
            let entry = locate(&sites, &mut slots, &mut spill, p);
            if *entry == usize::MAX {
                *entry = sites.len();
                sites.push(Site {
                    point_m: p,
                    sources: Cohort::One(i),
                });
            } else {
                sites[*entry].sources.insert(i);
            }
        }
        assert_eq!(spill.len(), 99);
        for (i, site) in sites.iter().enumerate() {
            assert_eq!(site.point_m.x, i as f64);
            assert_eq!(
                site.sources.iter().collect::<Vec<_>>(),
                [i as u64, i as u64 + 100]
            );
        }
    }
}
