//! 连续暂存+标准排序归组；不再为每个坐标做树节点分配/查找。
//! 恢复首出现顺序后再插入后端，不用输入重排偷换构建性能或共圆选择。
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
    first: usize,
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
        staged.push(Staged { first, id, point });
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
    for s in &mut staged {
        s.point = canonical(s.point);
    }
    staged.sort_unstable_by_key(|s| [s.point.x.to_bits(), s.point.y.to_bits()]);
    let mut grouped: Vec<(usize, Site)> = Vec::new();
    for s in staged {
        work.add(1)?;
        if let Some((first, last)) = grouped.last_mut()
            && last.point_m == s.point
        {
            last.sources.insert(s.id);
            *first = (*first).min(s.first);
            continue;
        }
        if grouped.len() >= options.max_sites {
            return Err(Error::Capacity);
        }
        grouped.push((
            s.first,
            Site {
                point_m: s.point,
                sources: Cohort::One(s.id),
            },
        ));
    }
    work.add(grouped.len())?;
    grouped.sort_unstable_by_key(|(first, _)| *first);
    let sites = grouped.into_iter().map(|(_, site)| site).collect();
    work.add(0)?;
    Ok(Prepared { authors, sites })
}
