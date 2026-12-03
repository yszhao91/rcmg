//! 角点类型到独立补片策略的统一分派。

use crate::{ExactFeatureError, ExactFeatureKernelResult};

use super::super::corner_network::{CornerNode, CornerPatchKind};
use super::{CornerExecution, execute_trihedral, setback::execute_two_edge_g1_setback};

trait CornerPatchStrategy {
    fn execute(
        self,
        request: CornerExecution<'_>,
        node: &CornerNode,
    ) -> Result<ExactFeatureKernelResult, ExactFeatureError>;
}

struct TwoEdgeG1SetbackStrategy;
struct TrihedralRollingBallStrategy;

impl CornerPatchStrategy for TwoEdgeG1SetbackStrategy {
    fn execute(
        self,
        request: CornerExecution<'_>,
        node: &CornerNode,
    ) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
        execute_two_edge_g1_setback(request, node)
    }
}

impl CornerPatchStrategy for TrihedralRollingBallStrategy {
    fn execute(
        self,
        request: CornerExecution<'_>,
        node: &CornerNode,
    ) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
        execute_trihedral(request, node.vertex, &node.support_faces)
    }
}

pub(super) fn execute(
    request: CornerExecution<'_>,
    node: &CornerNode,
) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
    match node.kind {
        CornerPatchKind::TwoEdgeG1Setback => TwoEdgeG1SetbackStrategy.execute(request, node),
        CornerPatchKind::TrihedralRollingBall => {
            TrihedralRollingBallStrategy.execute(request, node)
        }
    }
}
