//! 解析交线集合构建的聚合阶段计时。

/// 构建阶段；顺序同时是聚合数组的稳定索引。
#[derive(Clone, Copy)]
pub(super) enum IntersectionBuildStage {
    FaceBounds = 0,
    BroadPhase = 1,
    DomainPreparation = 2,
    FaceIntersection = 3,
    GraphInsertion = 4,
    CoincidentImprint = 5,
    GraphValidation = 6,
}

const STAGE_COUNT: usize = 7;

/// 仅在显式启用布尔计时时积累耗时，生产路径保持空操作。
pub(super) struct IntersectionBuildTiming {
    #[cfg(feature = "std")]
    elapsed: [std::time::Duration; STAGE_COUNT],
    #[cfg(feature = "std")]
    enabled: bool,
}

impl IntersectionBuildTiming {
    pub(super) fn start() -> Self {
        Self {
            #[cfg(feature = "std")]
            elapsed: [std::time::Duration::ZERO; STAGE_COUNT],
            #[cfg(feature = "std")]
            enabled: crate::exact_boolean_trace::timing_enabled(),
        }
    }

    pub(super) fn measure<T>(
        &mut self,
        stage: IntersectionBuildStage,
        action: impl FnOnce() -> T,
    ) -> T {
        #[cfg(feature = "std")]
        let started = self.enabled.then(std::time::Instant::now);
        let result = action();
        #[cfg(feature = "std")]
        if let Some(started) = started {
            self.elapsed[stage as usize] += started.elapsed();
        }
        #[cfg(not(feature = "std"))]
        let _ = stage;
        result
    }

    pub(super) fn finish(self, edge_count: usize) {
        #[cfg(feature = "std")]
        if self.enabled {
            eprintln!(
                "RCMG intersection build breakdown: edges={edge_count}, bounds={:?}, broadphase={:?}, domains={:?}, face_intersection={:?}, graph_insertion={:?}, coincident_imprint={:?}, validation={:?}",
                self.elapsed[IntersectionBuildStage::FaceBounds as usize],
                self.elapsed[IntersectionBuildStage::BroadPhase as usize],
                self.elapsed[IntersectionBuildStage::DomainPreparation as usize],
                self.elapsed[IntersectionBuildStage::FaceIntersection as usize],
                self.elapsed[IntersectionBuildStage::GraphInsertion as usize],
                self.elapsed[IntersectionBuildStage::CoincidentImprint as usize],
                self.elapsed[IntersectionBuildStage::GraphValidation as usize],
            );
        }
        #[cfg(not(feature = "std"))]
        let _ = edge_count;
    }
}
