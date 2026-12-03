//! 轮廓有向参数到 B-Rep 规范边方向的共享转换。

use rcmg_topo::{EdgeId, EdgeOrientation, OrientedEdge, VertexId};

/// B-Rep 边使用递增参数域，轮廓行进方向单独编码在边出现方向中。
pub(crate) struct CanonicalEdgeDirection {
    pub(crate) start_vertex: VertexId,
    pub(crate) end_vertex: VertexId,
    pub(crate) parameter_range: (f32, f32),
    profile_orientation: EdgeOrientation,
}

impl CanonicalEdgeDirection {
    pub(crate) fn from_profile(
        profile_start: VertexId,
        profile_end: VertexId,
        parameter_range: (f32, f32),
    ) -> Self {
        if parameter_range.0 < parameter_range.1 {
            Self {
                start_vertex: profile_start,
                end_vertex: profile_end,
                parameter_range,
                profile_orientation: EdgeOrientation::Forward,
            }
        } else {
            Self {
                start_vertex: profile_end,
                end_vertex: profile_start,
                parameter_range: (parameter_range.1, parameter_range.0),
                profile_orientation: EdgeOrientation::Reversed,
            }
        }
    }

    pub(crate) fn along_profile(&self, edge_id: EdgeId) -> OrientedEdge {
        OrientedEdge {
            edge_id,
            orientation: self.profile_orientation,
        }
    }

    pub(crate) fn against_profile(&self, edge_id: EdgeId) -> OrientedEdge {
        OrientedEdge {
            edge_id,
            orientation: match self.profile_orientation {
                EdgeOrientation::Forward => EdgeOrientation::Reversed,
                EdgeOrientation::Reversed => EdgeOrientation::Forward,
            },
        }
    }
}
