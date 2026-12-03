use alloc::vec::Vec;
use rcmg_geometry::AABB;

#[derive(Debug, Clone)]
pub(super) enum RStarNode<I> {
    Leaf {
        parent: Option<usize>,
        bounds: AABB,
        entries: Vec<I>,
    },
    Branch {
        parent: Option<usize>,
        bounds: AABB,
        children: Vec<usize>,
    },
}

impl<I> RStarNode<I> {
    pub fn empty_leaf() -> Self {
        Self::Leaf {
            parent: None,
            bounds: AABB::EMPTY,
            entries: Vec::new(),
        }
    }
    pub fn leaf(parent: Option<usize>, bounds: AABB, entries: Vec<I>) -> Self {
        Self::Leaf {
            parent,
            bounds,
            entries,
        }
    }
    pub fn branch(parent: Option<usize>, bounds: AABB, children: Vec<usize>) -> Self {
        Self::Branch {
            parent,
            bounds,
            children,
        }
    }
    pub const fn parent(&self) -> Option<usize> {
        match self {
            Self::Leaf { parent, .. } | Self::Branch { parent, .. } => *parent,
        }
    }
    pub fn set_parent(&mut self, value: Option<usize>) {
        match self {
            Self::Leaf { parent, .. } | Self::Branch { parent, .. } => *parent = value,
        }
    }
    pub const fn bounds(&self) -> &AABB {
        match self {
            Self::Leaf { bounds, .. } | Self::Branch { bounds, .. } => bounds,
        }
    }
    pub fn set_bounds(&mut self, value: AABB) {
        match self {
            Self::Leaf { bounds, .. } | Self::Branch { bounds, .. } => *bounds = value,
        }
    }
    pub fn len(&self) -> usize {
        match self {
            Self::Leaf { entries, .. } => entries.len(),
            Self::Branch { children, .. } => children.len(),
        }
    }
    pub const fn is_leaf(&self) -> bool {
        matches!(self, Self::Leaf { .. })
    }
}
