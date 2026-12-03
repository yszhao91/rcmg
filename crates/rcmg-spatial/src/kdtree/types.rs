use alloc::boxed::Box;
use core::fmt;
use rcmg_core::XYZ;

/// 可被 KD-tree 索引的点。
pub trait KdPoint {
    /// 空间维数。
    const DIMENSIONS: usize;

    /// 返回指定轴坐标。
    fn coordinate(&self, axis: usize) -> f32;

    /// 所有坐标是否为有限数。
    fn is_finite(&self) -> bool {
        (0..Self::DIMENSIONS).all(|axis| self.coordinate(axis).is_finite())
    }
}

impl KdPoint for XYZ<f32> {
    const DIMENSIONS: usize = 3;

    fn coordinate(&self, axis: usize) -> f32 {
        match axis {
            0 => self.x,
            1 => self.y,
            2 => self.z,
            _ => unreachable!("XYZ 仅有三个坐标轴"),
        }
    }
}

impl<const D: usize> KdPoint for [f32; D] {
    const DIMENSIONS: usize = D;

    fn coordinate(&self, axis: usize) -> f32 {
        self[axis]
    }
}

/// KD-tree 条目，点和领域载荷保持解耦。
#[derive(Debug, Clone)]
pub struct KdEntry<T, P = XYZ<f32>> {
    pub point: P,
    pub data: T,
}

impl<T, P> KdEntry<T, P> {
    pub const fn new(point: P, data: T) -> Self {
        Self { point, data }
    }
}

/// KD-tree 输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdTreeError {
    ZeroDimension,
    NonFiniteCoordinate,
}

impl fmt::Display for KdTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimension => formatter.write_str("KD-tree 点维度必须大于零"),
            Self::NonFiniteCoordinate => formatter.write_str("KD-tree 点坐标必须为有限数"),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct KDNode<T, P> {
    pub(crate) entry: KdEntry<T, P>,
    pub(crate) axis: usize,
    pub(crate) left: Option<Box<KDNode<T, P>>>,
    pub(crate) right: Option<Box<KDNode<T, P>>>,
}

impl<T, P> KDNode<T, P> {
    pub(crate) fn new(entry: KdEntry<T, P>, axis: usize) -> Self {
        Self {
            entry,
            axis,
            left: None,
            right: None,
        }
    }
}
