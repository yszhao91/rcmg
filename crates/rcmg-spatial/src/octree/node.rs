use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

#[derive(Debug, Clone)]
pub(crate) struct OctreeNode<I> {
    pub(crate) tight_bounds: AABB,
    pub(crate) loose_bounds: AABB,
    pub(crate) entries: Vec<I>,
    pub(crate) children: Option<[usize; 8]>,
    pub(crate) depth: u32,
}

impl<I> OctreeNode<I> {
    pub(crate) fn root(bounds: AABB, looseness: f32) -> Self {
        Self::new(bounds, looseness, 0)
    }

    fn new(tight_bounds: AABB, looseness: f32, depth: u32) -> Self {
        let loose_bounds = AABB::from_center_half_extents(
            tight_bounds.center(),
            tight_bounds.half_extents() * looseness,
        );
        Self {
            tight_bounds,
            loose_bounds,
            entries: Vec::new(),
            children: None,
            depth,
        }
    }
}

pub(crate) fn append_children<I>(
    nodes: &mut Vec<OctreeNode<I>>,
    parent: usize,
    looseness: f32,
) -> [usize; 8] {
    let bounds = nodes[parent].tight_bounds;
    let depth = nodes[parent].depth + 1;
    let center = bounds.center();
    let child_half = bounds.half_extents() * 0.5;
    core::array::from_fn(|octant| {
        let offset = XYZ::new(
            if octant & 1 == 0 {
                -child_half.x
            } else {
                child_half.x
            },
            if octant & 2 == 0 {
                -child_half.y
            } else {
                child_half.y
            },
            if octant & 4 == 0 {
                -child_half.z
            } else {
                child_half.z
            },
        );
        let index = nodes.len();
        nodes.push(OctreeNode::new(
            AABB::from_center_half_extents(center + offset, child_half),
            looseness,
            depth,
        ));
        index
    })
}

pub(crate) fn child_octant(parent: &AABB, bounds: &AABB) -> usize {
    let parent_center = parent.center();
    let center = bounds.center();
    usize::from(center.x >= parent_center.x)
        | (usize::from(center.y >= parent_center.y) << 1)
        | (usize::from(center.z >= parent_center.z) << 2)
}
