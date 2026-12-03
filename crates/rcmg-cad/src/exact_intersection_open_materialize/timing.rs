//! 开放交线物化的按链阶段计时诊断。

use rcmg_topo::FaceId;

const STAGE_COUNT: usize = 6;
const SLOW_CHAIN_MILLIS: u128 = 50;

#[derive(Clone, Copy)]
pub(super) enum OpenMaterializeStage {
    ProjectionOptions = 0,
    BoundaryAnchor = 1,
    BoundaryRelocate = 2,
    LoopAssignment = 3,
    FaceSplit = 4,
    AreaValidation = 5,
}

pub(super) struct OpenMaterializeTiming {
    face: FaceId,
    edge_count: usize,
    #[cfg(feature = "std")]
    stages: [std::time::Duration; STAGE_COUNT],
}

impl OpenMaterializeTiming {
    pub(super) fn start(face: FaceId, edge_count: usize) -> Self {
        Self {
            face,
            edge_count,
            #[cfg(feature = "std")]
            stages: [std::time::Duration::ZERO; STAGE_COUNT],
        }
    }

    pub(super) fn measure<T>(&mut self, stage: OpenMaterializeStage, work: impl FnOnce() -> T) -> T {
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

impl Drop for OpenMaterializeTiming {
    fn drop(&mut self) {
        #[cfg(feature = "std")]
        {
            let total = self.stages.iter().sum::<std::time::Duration>();
            if total.as_millis() >= SLOW_CHAIN_MILLIS {
                eprintln!(
                    "RCMG open materialize breakdown: face={:?}, edges={}, projection_options={:?}, anchor={:?}, relocate={:?}, loop_assignment={:?}, face_split={:?}, area_validation={:?}",
                    self.face,
                    self.edge_count,
                    self.stages[OpenMaterializeStage::ProjectionOptions as usize],
                    self.stages[OpenMaterializeStage::BoundaryAnchor as usize],
                    self.stages[OpenMaterializeStage::BoundaryRelocate as usize],
                    self.stages[OpenMaterializeStage::LoopAssignment as usize],
                    self.stages[OpenMaterializeStage::FaceSplit as usize],
                    self.stages[OpenMaterializeStage::AreaValidation as usize],
                );
            }
        }
        #[cfg(not(feature = "std"))]
        let _ = (self.face, self.edge_count);
    }
}
