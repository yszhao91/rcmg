//! 单操作数交线物化的低噪声慢阶段诊断。

use crate::{IntersectionFaceRef, IntersectionOperand};

const SLOW_STAGE_MILLIS: u128 = 100;

/// 仅在显式启用布尔计时且单链阶段超过阈值时输出，默认路径不产生日志。
pub(super) struct MaterializeStageTrace {
    operand: IntersectionOperand,
    chain_index: usize,
    face: IntersectionFaceRef,
    edge_count: usize,
    stage: &'static str,
    #[cfg(feature = "std")]
    started: Option<std::time::Instant>,
}

impl MaterializeStageTrace {
    pub(super) fn start(
        operand: IntersectionOperand,
        chain_index: usize,
        face: IntersectionFaceRef,
        edge_count: usize,
        stage: &'static str,
    ) -> Self {
        Self {
            operand,
            chain_index,
            face,
            edge_count,
            stage,
            #[cfg(feature = "std")]
            started: crate::exact_boolean_trace::timing_enabled()
                .then(std::time::Instant::now),
        }
    }
}

impl Drop for MaterializeStageTrace {
    fn drop(&mut self) {
        #[cfg(feature = "std")]
        if let Some(started) = self.started {
            let elapsed = started.elapsed();
            if elapsed.as_millis() >= SLOW_STAGE_MILLIS {
                eprintln!(
                    "RCMG operand materialize slow stage: operand={:?}, chain={}, face={:?}, edges={}, stage={}, elapsed={elapsed:?}",
                    self.operand,
                    self.chain_index,
                    self.face,
                    self.edge_count,
                    self.stage,
                );
            }
        }
        #[cfg(not(feature = "std"))]
        let _ = (
            self.operand,
            self.chain_index,
            self.face,
            self.edge_count,
            self.stage,
        );
    }
}

const OPERAND_STAGE_COUNT: usize = 9;

#[derive(Clone, Copy)]
pub(super) enum OperandMaterializeStage {
    ChainExtraction = 0,
    BoundaryArrangement = 1,
    CommitBoundaryReuse = 2,
    RefreshPlans = 3,
    BoundaryReuse = 4,
    RouteChain = 5,
    AuditMappings = 6,
    FinalValidation = 7,
    SynchronizeMappings = 8,
}

/// 汇总一次操作数物化尝试的跨链共享阶段，避免只观察单链慢日志。
pub(super) struct OperandMaterializeTiming {
    operand: IntersectionOperand,
    graph_edges: usize,
    #[cfg(feature = "std")]
    stages: [std::time::Duration; OPERAND_STAGE_COUNT],
}

impl OperandMaterializeTiming {
    pub(super) fn start(operand: IntersectionOperand, graph_edges: usize) -> Self {
        Self {
            operand,
            graph_edges,
            #[cfg(feature = "std")]
            stages: [std::time::Duration::ZERO; OPERAND_STAGE_COUNT],
        }
    }

    pub(super) fn measure<T>(
        &mut self,
        stage: OperandMaterializeStage,
        work: impl FnOnce() -> T,
    ) -> T {
        #[cfg(feature = "std")]
        let started = crate::exact_boolean_trace::timing_enabled().then(std::time::Instant::now);
        let result = work();
        #[cfg(feature = "std")]
        if let Some(started) = started {
            self.stages[stage as usize] += started.elapsed();
        }
        result
    }
}

impl Drop for OperandMaterializeTiming {
    fn drop(&mut self) {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::timing_enabled() {
            eprintln!(
                "RCMG operand materialize breakdown: operand={:?}, graph_edges={}, extraction={:?}, arrangement={:?}, commit_reuse={:?}, refresh={:?}, boundary_reuse={:?}, route={:?}, audit={:?}, final_validation={:?}, synchronize={:?}",
                self.operand,
                self.graph_edges,
                self.stages[OperandMaterializeStage::ChainExtraction as usize],
                self.stages[OperandMaterializeStage::BoundaryArrangement as usize],
                self.stages[OperandMaterializeStage::CommitBoundaryReuse as usize],
                self.stages[OperandMaterializeStage::RefreshPlans as usize],
                self.stages[OperandMaterializeStage::BoundaryReuse as usize],
                self.stages[OperandMaterializeStage::RouteChain as usize],
                self.stages[OperandMaterializeStage::AuditMappings as usize],
                self.stages[OperandMaterializeStage::FinalValidation as usize],
                self.stages[OperandMaterializeStage::SynchronizeMappings as usize],
            );
        }
        #[cfg(not(feature = "std"))]
        let _ = (self.operand, self.graph_edges);
    }
}
