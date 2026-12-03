use rcmg_geometry::AABB;

#[derive(Debug, Clone)]
pub(super) struct DynamicAabbNode<I> {
    pub bounds: AABB,
    pub parent: Option<usize>,
    pub left: Option<usize>,
    pub right: Option<usize>,
    pub height: i32,
    pub id: Option<I>,
}

impl<I> DynamicAabbNode<I> {
    pub fn leaf(id: I, bounds: AABB) -> Self {
        Self {
            bounds,
            parent: None,
            left: None,
            right: None,
            height: 0,
            id: Some(id),
        }
    }

    pub fn branch(left: usize, right: usize, bounds: AABB, height: i32) -> Self {
        Self {
            bounds,
            parent: None,
            left: Some(left),
            right: Some(right),
            height,
            id: None,
        }
    }

    pub const fn is_leaf(&self) -> bool {
        self.left.is_none()
    }
}
