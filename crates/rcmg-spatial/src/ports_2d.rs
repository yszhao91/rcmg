//! 二维范围与点定位能力端口。

use alloc::vec::Vec;
use rcmg_geometry::{Box2, Point2};

use crate::{
    QuadtreeIndex, SpatialStructureDescriptor, SpatialStructureView, spatial_structure_descriptor,
};

/// 草图、工程图和二维投影共用的范围查询语义。
pub trait RangeQueryIndex2D<I>: SpatialStructureView {
    /// 查询与二维包围盒相交的稳定 ID。
    fn query_range_2d(&self, bounds: &Box2) -> Vec<&I>;

    /// 查询包含二维点的稳定 ID。
    fn locate_point_2d(&self, point: Point2) -> Vec<&I>;
}

impl<I> SpatialStructureView for QuadtreeIndex<I> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor("range.loose_quadtree")
            .expect("内建 Quadtree 必须登记空间结构目录")
    }
}

impl<I: Ord + Clone> RangeQueryIndex2D<I> for QuadtreeIndex<I> {
    fn query_range_2d(&self, bounds: &Box2) -> Vec<&I> {
        self.query_box(bounds)
    }

    fn locate_point_2d(&self, point: Point2) -> Vec<&I> {
        self.query_point(point)
    }
}

/// 二维线段集的最近平方距离；与范围/包含/命中身份查询分开。
/// 使用原Point2，坐标m时结果m²。空集None，失败Err；后端必须明确错误合同。
pub trait NearestSegmentDistance2D<T: rcmg_core::FloatScalar>: SpatialStructureView {
    /// 后端输入、资源或数值范围错误。
    type Error;
    /// 查询闭线段集合的最近平方距离，不返回未经合同定义的图元ID。
    fn nearest_distance_squared(&self, point: Point2<T>) -> Result<Option<T>, Self::Error>;
}
