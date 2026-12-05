//! 确定性二维中位划分；复用Geometry原Box2与Segment2，不复制输入坐标模型。
use super::model::{Node, NodeKind, finite};
use super::{SegmentIndex2, SegmentIndexError, SegmentIndexOptions};
use alloc::vec::Vec;
use core::cmp::Ordering;
use rcmg_core::FloatScalar;
use rcmg_geometry::{Box2, Point2, Segment2};

impl<T: FloatScalar> SegmentIndex2<T> {
    /// 消费线段数组并验证有限坐标；不再保存另一份源图元或宿主投影。
    pub fn new(
        mut segments: Vec<Segment2<T>>,
        options: SegmentIndexOptions<T>,
    ) -> Result<Self, SegmentIndexError> {
        if options.leaf_capacity == 0 {
            return Err(SegmentIndexError::InvalidLeafCapacity);
        }
        if !finite(options.degenerate_length_squared) || options.degenerate_length_squared < T::ZERO
        {
            return Err(SegmentIndexError::InvalidDegeneracyThreshold);
        }
        for (index, segment) in segments.iter().enumerate() {
            if [
                segment.start.x(),
                segment.start.y(),
                segment.end.x(),
                segment.end.y(),
            ]
            .into_iter()
            .any(|v| !finite(v))
            {
                return Err(SegmentIndexError::NonFiniteSegment(index));
            }
        }
        let mut nodes = Vec::new();
        nodes
            .try_reserve(
                segments
                    .len()
                    .checked_mul(2)
                    .ok_or(SegmentIndexError::Capacity)?,
            )
            .map_err(|_| SegmentIndexError::Capacity)?;
        let len = segments.len();
        let root =
            (len > 0).then(|| build_node(&mut segments, 0, len, options.leaf_capacity, &mut nodes));
        let coordinate_bound_squared = root.map_or(T::ZERO, |index| {
            let bounds = &nodes[index].bounds;
            bounds.min.distance_squared(&Point2::ORIGIN)
                + bounds.max.distance_squared(&Point2::ORIGIN)
        });
        Ok(Self {
            segments,
            nodes,
            root,
            options,
            coordinate_bound_squared,
        })
    }

    /// 图元数量；索引内部重排不改变计数。
    pub fn len(&self) -> usize {
        self.segments.len()
    }

    /// 是否为空索引。
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }
}

fn bounds<T: FloatScalar>(s: &Segment2<T>) -> Box2<T> {
    Box2::new(
        Point2::new(s.start.x().min(s.end.x()), s.start.y().min(s.end.y())),
        Point2::new(s.start.x().max(s.end.x()), s.start.y().max(s.end.y())),
    )
}

fn compare<T: FloatScalar>(a: T, b: T) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

fn centroid<T: FloatScalar>(s: &Segment2<T>, y: bool) -> T {
    let (a, b) = if y {
        (s.start.y(), s.end.y())
    } else {
        (s.start.x(), s.end.x())
    };
    (a + b) * T::from_f32(0.5)
}

fn build_node<T: FloatScalar>(
    segments: &mut [Segment2<T>],
    start: usize,
    len: usize,
    leaf: usize,
    nodes: &mut Vec<Node<T>>,
) -> usize {
    let extent = segments[start + 1..start + len]
        .iter()
        .fold(bounds(&segments[start]), |b, s| b.union(&bounds(s)));
    let kind = if len <= leaf {
        NodeKind::Leaf { start, len }
    } else {
        let y = extent.max.y() - extent.min.y() > extent.max.x() - extent.min.x();
        segments[start..start + len].sort_by(|a, b| {
            compare(centroid(a, y), centroid(b, y))
                .then_with(|| compare(a.start.x(), b.start.x()))
                .then_with(|| compare(a.start.y(), b.start.y()))
                .then_with(|| compare(a.end.x(), b.end.x()))
                .then_with(|| compare(a.end.y(), b.end.y()))
        });
        let half = len / 2;
        let left = build_node(segments, start, half, leaf, nodes);
        let right = build_node(segments, start + half, len - half, leaf, nodes);
        NodeKind::Branch { left, right }
    };
    nodes.push(Node {
        bounds: extent,
        kind,
    });
    nodes.len() - 1
}
