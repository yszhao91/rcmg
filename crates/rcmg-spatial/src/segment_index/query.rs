//! 最近距离剪枝；叶上只调用Geometry公共度量，失败不伪装未命中。
use super::model::{NodeKind, finite};
use super::{SegmentIndex2, SegmentIndexError};
use crate::ports_2d::NearestSegmentDistance2D;
use crate::{SpatialStructureDescriptor, SpatialStructureView, spatial_structure_descriptor};
use rcmg_core::FloatScalar;
use rcmg_geometry::Point2;

impl<T: FloatScalar> SpatialStructureView for SegmentIndex2<T> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor("bounds.segment_bvh_2d").expect("线段BVH必须在原结构目录登记")
    }
}

impl<T: FloatScalar> NearestSegmentDistance2D<T> for SegmentIndex2<T> {
    type Error = SegmentIndexError;

    fn nearest_distance_squared(&self, point: Point2<T>) -> Result<Option<T>, Self::Error> {
        if !finite(point.x()) || !finite(point.y()) {
            return Err(SegmentIndexError::NonFiniteQuery);
        }
        let Some(root) = self.root else {
            return Ok(None);
        };
        // B覆盖端点范数平方，Q为查询范数平方。差/点积/受限投影的平方量
        // 有32(B+Q)的保守余量时，所有中间值均可表示，热路径不逐值重查。
        // 未获证书仍走原检查路径；这不是输入上限，也不改变范围失败语义。
        let budget = (self.coordinate_bound_squared + point.distance_squared(&Point2::ORIGIN))
            * T::from_f32(32.0);
        let lower = self.nodes[root].bounds.distance_squared_to_point(&point);
        if finite(budget) {
            self.nearest_node::<false>(root, point, lower, T::ONE / T::ZERO)
                .map(Some)
        } else {
            self.nearest_node::<true>(root, point, lower, T::ONE / T::ZERO)
                .map(Some)
        }
    }
}

impl<T: FloatScalar> SegmentIndex2<T> {
    fn nearest_node<const CHECK_RANGE: bool>(
        &self,
        index: usize,
        point: Point2<T>,
        lower: T,
        mut best: T,
    ) -> Result<T, SegmentIndexError> {
        let node = &self.nodes[index];
        if CHECK_RANGE && !finite(lower) {
            return Err(SegmentIndexError::NumericRange);
        }
        if lower >= best {
            return Ok(best);
        }
        match node.kind {
            NodeKind::Leaf { start, len } => {
                for segment in &self.segments[start..start + len] {
                    // 输入有限不代表点积/长度平方可表示；原核范围失败必须显式传播。
                    if CHECK_RANGE && !finite(segment.length_squared()) {
                        return Err(SegmentIndexError::NumericRange);
                    }
                    let distance = segment.distance_squared_to_point_with_degeneracy(
                        &point,
                        self.options.degenerate_length_squared,
                    );
                    if CHECK_RANGE && !finite(distance) {
                        return Err(SegmentIndexError::NumericRange);
                    }
                    best = best.min(distance);
                }
                Ok(best)
            }
            NodeKind::Branch { left, right } => {
                let ld = self.nodes[left].bounds.distance_squared_to_point(&point);
                let rd = self.nodes[right].bounds.distance_squared_to_point(&point);
                if CHECK_RANGE && (!finite(ld) || !finite(rd)) {
                    return Err(SegmentIndexError::NumericRange);
                }
                let (near, near_lower, far, far_lower) = if ld <= rd {
                    (left, ld, right, rd)
                } else {
                    (right, rd, left, ld)
                };
                // 父节点已求出的下界随递归传递，不对同一子盒重复计算。
                best = self.nearest_node::<CHECK_RANGE>(near, point, near_lower, best)?;
                self.nearest_node::<CHECK_RANGE>(far, point, far_lower, best)
            }
        }
    }
}
