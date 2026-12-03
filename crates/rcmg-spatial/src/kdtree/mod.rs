//! 通用 KD-tree 空间索引。
//!
//! 点表示、距离度量、构建和查询相互独立；三维 `XYZ<f32>` 只是默认适配。

mod builder;
mod metric;
mod query;
mod types;

use alloc::{boxed::Box, vec::Vec};
use rcmg_core::XYZ;

pub use metric::{EuclideanMetric, KdMetric};
pub use types::{KdEntry, KdPoint, KdTreeError};

use types::KDNode;

/// 支持动态插入和平衡批量构建的通用 KD-tree。
#[derive(Debug, Clone)]
pub struct KDTree<T, P = XYZ<f32>> {
    root: Option<Box<KDNode<T, P>>>,
    len: usize,
}

/// 符合 Rust 命名习惯的别名；`KDTree` 保留现有公共 API。
pub type KdTree<T, P = XYZ<f32>> = KDTree<T, P>;

impl<T, P: KdPoint> KDTree<T, P> {
    /// 创建空树。
    pub const fn new() -> Self {
        Self { root: None, len: 0 }
    }

    /// 从条目批量构建平衡树。
    pub fn from_entries(entries: Vec<KdEntry<T, P>>) -> Result<Self, KdTreeError> {
        validate_entries(&entries)?;
        let len = entries.len();
        Ok(Self {
            root: builder::build_balanced(entries, 0),
            len,
        })
    }

    /// 动态插入点。兼容旧 API，非法点会触发明确断言。
    pub fn insert(&mut self, point: P, data: T) {
        assert!(P::DIMENSIONS > 0, "KD-tree 点维度必须大于零");
        assert!(point.is_finite(), "KD-tree 点坐标必须为有限数");
        builder::insert(&mut self.root, KdEntry::new(point, data), 0);
        self.len += 1;
    }

    /// 可恢复错误的动态插入接口。
    pub fn try_insert(&mut self, point: P, data: T) -> Result<(), KdTreeError> {
        validate_point(&point)?;
        builder::insert(&mut self.root, KdEntry::new(point, data), 0);
        self.len += 1;
        Ok(())
    }

    /// 重新平衡现有树，不要求点或载荷实现 `Clone`。
    pub fn rebalance(&mut self) {
        let mut entries = Vec::with_capacity(self.len);
        builder::drain(self.root.take(), &mut entries);
        self.root = builder::build_balanced(entries, 0);
    }

    /// 使用欧氏距离查询最近点。
    pub fn nearest(&self, target: &P) -> Option<(&P, &T)> {
        self.nearest_by(target, &EuclideanMetric)
            .map(|(point, data, _)| (point, data))
    }

    /// 使用指定距离度量查询最近点和距离平方。
    pub fn nearest_by<M: KdMetric<P>>(&self, target: &P, metric: &M) -> Option<(&P, &T, f32)> {
        query::nearest(self.root.as_deref(), target, metric)
    }

    /// 查询欧氏距离下最近的 `count` 个点。
    pub fn k_nearest(&self, target: &P, count: usize) -> Vec<(&P, &T, f32)> {
        query::k_nearest(self.root.as_deref(), target, count, &EuclideanMetric)
    }

    /// 查询欧氏半径内的全部点，并按距离排序。
    pub fn radius_search(&self, target: &P, radius: f32) -> Vec<(&P, &T, f32)> {
        query::radius(self.root.as_deref(), target, radius, &EuclideanMetric)
    }

    /// 查询轴对齐范围内的全部点。
    pub fn range_search(&self, minimum: &P, maximum: &P) -> Vec<(&P, &T)> {
        query::range(self.root.as_deref(), minimum, maximum)
    }

    /// 清空索引。
    pub fn clear(&mut self) {
        self.root = None;
        self.len = 0;
    }

    /// 条目数量。
    pub const fn len(&self) -> usize {
        self.len
    }

    /// 是否为空。
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<T, P: KdPoint> Default for KDTree<T, P> {
    fn default() -> Self {
        Self::new()
    }
}

fn validate_entries<T, P: KdPoint>(entries: &[KdEntry<T, P>]) -> Result<(), KdTreeError> {
    if P::DIMENSIONS == 0 {
        return Err(KdTreeError::ZeroDimension);
    }
    if entries.iter().any(|entry| !entry.point.is_finite()) {
        return Err(KdTreeError::NonFiniteCoordinate);
    }
    Ok(())
}

fn validate_point<P: KdPoint>(point: &P) -> Result<(), KdTreeError> {
    if P::DIMENSIONS == 0 {
        Err(KdTreeError::ZeroDimension)
    } else if !point.is_finite() {
        Err(KdTreeError::NonFiniteCoordinate)
    } else {
        Ok(())
    }
}
