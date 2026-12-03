use super::{AssemblySequence, AssemblySequenceValidation, AssemblyStepId};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
/// 一个工序的最早开始调度结果。
pub struct AssemblyScheduleEntry {
    /// 被调度工序的稳定标识。
    pub step_id: AssemblyStepId,
    /// 满足依赖和工位互斥后的最早开始时间。
    pub earliest_start_seconds: f64,
    /// 最早完成时间。
    pub earliest_finish_seconds: f64,
    /// 执行工序的可选工位。
    pub station: Option<String>,
    /// 该工序是否位于关键路径。
    pub critical: bool,
}

#[derive(Debug, Clone, PartialEq)]
/// 装配工艺序列的确定性最早开始计划。
pub struct AssemblySequenceSchedule {
    /// 按拓扑顺序排列的调度条目。
    pub entries: Vec<AssemblyScheduleEntry>,
    /// 完成全部工序的最短总时长。
    pub makespan_seconds: f64,
    /// 决定总工期的工序路径。
    pub critical_path: Vec<AssemblyStepId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 装配工艺序列调度错误。
pub enum AssemblySequenceScheduleError {
    /// 输入序列未通过完整性和依赖校验。
    InvalidSequence,
}

impl AssemblySequence {
    /// 在前置依赖和同名工位互斥约束下生成最早开始计划。
    pub fn schedule(
        &self,
        validation: &AssemblySequenceValidation,
    ) -> Result<AssemblySequenceSchedule, AssemblySequenceScheduleError> {
        if !validation.valid {
            return Err(AssemblySequenceScheduleError::InvalidSequence);
        }
        let steps = self.steps.iter().map(|step| (step.id, step)).collect::<BTreeMap<_, _>>();
        let mut finish = BTreeMap::<AssemblyStepId, f64>::new();
        let mut blockers = BTreeMap::<AssemblyStepId, Option<AssemblyStepId>>::new();
        let mut stations = BTreeMap::<String, (f64, AssemblyStepId)>::new();
        let mut entries = Vec::with_capacity(self.steps.len());
        for id in &validation.topological_order {
            let step = steps[id];
            let mut start = 0.0_f64;
            let mut blocker = None;
            for predecessor in &step.predecessors {
                let candidate = finish.get(predecessor).copied().unwrap_or(0.0);
                if candidate > start || (candidate == start && blocker.is_none()) {
                    start = candidate;
                    blocker = Some(*predecessor);
                }
            }
            if let Some(station) = &step.station
                && let Some((candidate, station_step)) = stations.get(station)
                && (*candidate > start || (*candidate == start && blocker.is_none()))
            {
                start = *candidate;
                blocker = Some(*station_step);
            }
            let end = start + step.estimated_duration_seconds;
            finish.insert(*id, end);
            blockers.insert(*id, blocker);
            if let Some(station) = &step.station {
                stations.insert(station.clone(), (end, *id));
            }
            entries.push(AssemblyScheduleEntry {
                step_id: *id, earliest_start_seconds: start, earliest_finish_seconds: end,
                station: step.station.clone(), critical: false,
            });
        }
        let makespan_seconds = entries.iter().map(|entry| entry.earliest_finish_seconds)
            .fold(0.0_f64, f64::max);
        let terminal = entries.iter().filter(|entry| entry.earliest_finish_seconds == makespan_seconds)
            .map(|entry| entry.step_id).min();
        let critical_path = critical_path(terminal, &blockers);
        let critical = critical_path.iter().copied().collect::<BTreeSet<_>>();
        for entry in &mut entries { entry.critical = critical.contains(&entry.step_id); }
        Ok(AssemblySequenceSchedule { entries, makespan_seconds, critical_path })
    }
}

fn critical_path(
    mut current: Option<AssemblyStepId>,
    blockers: &BTreeMap<AssemblyStepId, Option<AssemblyStepId>>,
) -> Vec<AssemblyStepId> {
    let mut path = Vec::new();
    while let Some(id) = current {
        path.push(id);
        current = blockers.get(&id).copied().flatten();
    }
    path.reverse();
    path
}
