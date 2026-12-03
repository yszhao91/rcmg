use alloc::vec::Vec;
use core::ops::Range;
use rcmg_geometry::AABB;

#[derive(Debug, Clone)]
pub(super) enum PackedRTreeNode {
    Leaf { bounds: AABB, entries: Range<usize> },
    Branch { bounds: AABB, children: Vec<usize> },
}

impl PackedRTreeNode {
    pub const fn bounds(&self) -> &AABB {
        match self {
            Self::Leaf { bounds, .. } | Self::Branch { bounds, .. } => bounds,
        }
    }
}
