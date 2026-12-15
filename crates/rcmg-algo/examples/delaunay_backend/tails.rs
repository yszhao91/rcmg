//! 成对交替顺序及完整原始样本；分配指标是请求字节，不伪称RSS/独占内存。
use super::*;
use crate::allocation::{Metric, Stamp};
#[path = "tail_owner.rs"]
mod tail_owner;

fn raw(source: &[Sample]) -> Result<Metric, Box<dyn Error>> {
    let stamp = Stamp::start();
    let mut dt = Dt::<HierarchyHintGenerator<f64>>::new();
    for sample in source.iter().cloned() {
        dt.insert(sample).map_err(|e| format!("{e:?}"))?;
    }
    black_box(&dt);
    let metric = stamp.finish();
    drop(dt);
    Ok(metric)
}
pub(super) fn measure(
    source: &[Sample],
    family: &str,
    repeats: usize,
) -> Result<(), Box<dyn Error>> {
    let points = source
        .iter()
        .map(|s| (s.source as u64, s.point_m))
        .collect::<Vec<_>>();
    for repeat in 0..repeats {
        let (raw, owner, order) = if repeat.is_multiple_of(2) {
            let raw = raw(source)?;
            let owner = tail_owner::measure(&points)?;
            (raw, owner, "raw_then_owner")
        } else {
            let owner = tail_owner::measure(&points)?;
            let raw = raw(source)?;
            (raw, owner, "owner_then_raw")
        };
        println!(
            "{{\"kind\":\"tail_pair\",\"family\":\"{family}\",\"points\":{},\"repeat\":{repeat},\"order\":\"{order}\",\"first_in_process\":{},\"raw\":{},\"owner\":{},\"owner_to_raw_overhead_fraction\":{}}}",
            source.len(),
            repeat == 0,
            raw.json(),
            owner.json,
            owner.build_ms / raw.ms - 1.
        );
    }
    Ok(())
}

/// 单独测构建，并在每对观测后重跑同一个未包装后端。A/A 量化同进程计时波动，
/// 不从 A/B 扣除，不删除慢样本，也不替代包含快照、查询、编辑的 --tails。
pub(super) fn build_only(
    source: &[Sample],
    family: &str,
    repeats: usize,
) -> Result<(), Box<dyn Error>> {
    let points = source
        .iter()
        .map(|s| (s.source as u64, s.point_m))
        .collect::<Vec<_>>();
    let build = || -> Result<Metric, Box<dyn Error>> {
        let stamp = Stamp::start();
        let graph = rcmg_algo::delaunay2::Delaunay2::from_points(&points, Default::default())?;
        black_box(&graph);
        let metric = stamp.finish();
        drop(graph);
        Ok(metric)
    };
    for repeat in 0..repeats {
        let (reference, owner, order) = if repeat.is_multiple_of(2) {
            (raw(source)?, build()?, "raw_then_owner")
        } else {
            let owner = build()?;
            (raw(source)?, owner, "owner_then_raw")
        };
        let control = raw(source)?;
        println!(
            r#"{{"family":"{family}","points":{},"repeat":{repeat},"order":"{order}","raw":{},"owner":{},"control":{},"overhead":{},"control_delta":{}}}"#,
            source.len(),
            reference.json(),
            owner.json(),
            control.json(),
            owner.ms / reference.ms - 1.,
            control.ms / reference.ms - 1.
        );
    }
    Ok(())
}
