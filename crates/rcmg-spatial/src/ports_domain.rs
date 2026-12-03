//! 一维区间和曲线曲面参数域查询端口。

use alloc::vec::Vec;
use rcmg_scalar::Interval64;

use crate::{
    CurveParameterIndex, IntervalTree, SpatialStructureDescriptor, SpatialStructureView,
    SurfaceParameterIndex, spatial_structure_descriptor,
};

/// 一维坐标包含和区间重叠查询。
pub trait IntervalQueryIndex<I>: SpatialStructureView {
    fn locate_coordinate(&self, coordinate: f64) -> Vec<&I>;
    fn overlap_interval(&self, interval: Interval64) -> Vec<&I>;
}

/// 曲面 U/V 参数域查询。
pub trait SurfaceParameterQueryIndex<I>: SpatialStructureView {
    fn locate_parameter(&self, u: f64, v: f64) -> Vec<&I>;
    fn overlap_parameter_domain(&self, u: Interval64, v: Interval64) -> Vec<&I>;
}

impl<I> SpatialStructureView for IntervalTree<I> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor("location.interval_tree")
            .expect("内建 Interval Tree 必须登记空间结构目录")
    }
}

impl<I: Ord + Clone> IntervalQueryIndex<I> for IntervalTree<I> {
    fn locate_coordinate(&self, coordinate: f64) -> Vec<&I> {
        self.query_parameter(coordinate)
    }

    fn overlap_interval(&self, interval: Interval64) -> Vec<&I> {
        self.query_interval(interval)
    }
}

impl<I> SpatialStructureView for CurveParameterIndex<I> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor("parameter.curve_interval")
            .expect("内建曲线参数索引必须登记空间结构目录")
    }
}

impl<I: Ord + Clone> IntervalQueryIndex<I> for CurveParameterIndex<I> {
    fn locate_coordinate(&self, coordinate: f64) -> Vec<&I> {
        self.query_parameter(coordinate)
    }

    fn overlap_interval(&self, interval: Interval64) -> Vec<&I> {
        self.query_range(interval)
    }
}

impl<I> SpatialStructureView for SurfaceParameterIndex<I> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor("parameter.surface_patch")
            .expect("内建曲面参数索引必须登记空间结构目录")
    }
}

impl<I: Ord + Clone> SurfaceParameterQueryIndex<I> for SurfaceParameterIndex<I> {
    fn locate_parameter(&self, u: f64, v: f64) -> Vec<&I> {
        self.query_parameter(u, v)
    }

    fn overlap_parameter_domain(&self, u: Interval64, v: Interval64) -> Vec<&I> {
        self.query_domain(u, v)
    }
}
