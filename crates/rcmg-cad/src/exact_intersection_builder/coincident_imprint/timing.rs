//! 重合边界压印的聚合阶段计时。

use rcmg_topo::FaceId;

#[derive(Clone, Copy)]
pub(super) enum CoincidentImprintStage {
    SeamLookup = 0,
    BoundaryMatch = 1,
    DualTrim = 2,
    DomainClassification = 3,
    GraphCoverage = 4,
    GraphInsertion = 5,
}

const STAGE_COUNT: usize = 6;

pub(super) struct CoincidentImprintTiming {
    target_face: FaceId,
    tool_face: FaceId,
    #[cfg(feature = "std")]
    elapsed: [std::time::Duration; STAGE_COUNT],
    #[cfg(feature = "std")]
    enabled: bool,
}

impl CoincidentImprintTiming {
    pub(super) fn start(target_face: FaceId, tool_face: FaceId) -> Self {
        Self {
            target_face,
            tool_face,
            #[cfg(feature = "std")]
            elapsed: [std::time::Duration::ZERO; STAGE_COUNT],
            #[cfg(feature = "std")]
            enabled: crate::exact_boolean_trace::timing_enabled(),
        }
    }

    pub(super) fn measure<T>(
        &mut self,
        stage: CoincidentImprintStage,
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

    pub(super) fn finish(self) {
        #[cfg(feature = "std")]
        if self.enabled {
            eprintln!(
                "RCMG coincident imprint breakdown: target={:?}, tool={:?}, seam={:?}, boundary_match={:?}, trim={:?}, domain={:?}, coverage={:?}, insertion={:?}",
                self.target_face,
                self.tool_face,
                self.elapsed[CoincidentImprintStage::SeamLookup as usize],
                self.elapsed[CoincidentImprintStage::BoundaryMatch as usize],
                self.elapsed[CoincidentImprintStage::DualTrim as usize],
                self.elapsed[CoincidentImprintStage::DomainClassification as usize],
                self.elapsed[CoincidentImprintStage::GraphCoverage as usize],
                self.elapsed[CoincidentImprintStage::GraphInsertion as usize],
            );
        }
        #[cfg(not(feature = "std"))]
        let _ = (self.target_face, self.tool_face);
    }
}
