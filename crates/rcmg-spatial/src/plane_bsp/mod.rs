//! 通用平面二叉空间分区树。

mod build;
mod query;
mod types;

use alloc::boxed::Box;
use rcmg_core::{FloatScalar, XYZ};

pub use types::{
    PlaneBspBuildError, PlaneBspBuildReport, PlaneBspOptions, PlanePartitionPrimitive,
    PlaneRelation, PlaneSplit,
};

/// 通用平面 BSP 节点。
#[derive(Debug, Clone)]
pub struct PlaneBspNode<P, T: FloatScalar> {
    pub plane: rcmg_geometry::Plane<T>,
    pub coplanar: alloc::vec::Vec<P>,
    pub front: Option<Box<Self>>,
    pub back: Option<Box<Self>>,
}

/// 与 primitive 类型解耦的平面 BSP 树。
#[derive(Debug, Clone)]
pub struct PlaneBspTree<P, T: FloatScalar> {
    pub root: Option<Box<PlaneBspNode<P, T>>>,
    options: PlaneBspOptions<T>,
    report: PlaneBspBuildReport,
}

impl<P: PlanePartitionPrimitive<T>, T: FloatScalar> PlaneBspTree<P, T> {
    /// 创建空树。
    pub fn empty(options: PlaneBspOptions<T>) -> Result<Self, PlaneBspBuildError> {
        Ok(Self {
            root: None,
            options: options.validate()?,
            report: PlaneBspBuildReport::default(),
        })
    }

    /// 在显式资源预算内构建 BSP。
    pub fn try_build(
        primitives: alloc::vec::Vec<P>,
        options: PlaneBspOptions<T>,
    ) -> Result<Self, PlaneBspBuildError> {
        let options = options.validate()?;
        // 原输入全量资格先于建树；不能让非首个共面primitive绕过退化/数值门。
        for primitive in &primitives {
            types::validate_plane(&primitive.partition_plane()?)?;
        }
        let mut report = PlaneBspBuildReport {
            input_primitives: primitives.len(),
            ..Default::default()
        };
        let root = build::build_node(primitives, 0, options, &mut report)?;
        Ok(Self {
            root,
            options,
            report,
        })
    }

    /// 对点进行层次分类。
    pub fn classify_point(&self, point: XYZ<T>) -> Result<PlaneRelation, PlaneBspBuildError> {
        if ![point.x, point.y, point.z].into_iter().all(types::finite) {
            return Err(PlaneBspBuildError::InvalidPrimitive);
        }
        query::point(self.root.as_deref(), point, self.options.tolerance)
    }

    /// 对领域 primitive 进行层次分类。
    pub fn classify_primitive(&self, primitive: &P) -> Result<PlaneRelation, PlaneBspBuildError> {
        types::validate_plane(&primitive.partition_plane()?)?;
        query::primitive(self.root.as_deref(), primitive, self.options.tolerance)
    }

    pub fn options(&self) -> PlaneBspOptions<T> {
        self.options
    }

    pub fn report(&self) -> PlaneBspBuildReport {
        self.report
    }
}
