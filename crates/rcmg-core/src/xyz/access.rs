//! 坐标访问及原累加合同；索引合法域为0..3。
use super::XYZ;
use crate::scalar::Scalar;
use core::{
    iter::Sum,
    ops::{Index, IndexMut},
};

impl<T> IntoIterator for XYZ<T> {
    type Item = T;
    type IntoIter = core::array::IntoIter<T, 3>;

    /// 按x/y/z顺序消费原分量，不克隆或分配；收集残差由调用方负责。
    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        [self.x, self.y, self.z].into_iter()
    }
}
// 索引操作
impl<T> Index<usize> for XYZ<T> {
    type Output = T;
    #[inline]
    fn index(&self, index: usize) -> &T {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => {
                // XYZ只有三个分量；非法索引不能静默映射到z并伪装成有效计算。
                panic!("XYZ index out of bounds: {index}")
            }
        }
    }
}

impl<T> IndexMut<usize> for XYZ<T> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut T {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            _ => {
                // 与标准数组一致，非法写入必须失败，不能覆盖z分量。
                panic!("XYZ index out of bounds: {index}")
            }
        }
    }
}

// Sum trait 实现（用于 .sum()）
impl<T: Scalar> Sum for XYZ<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |acc, x| acc + x)
    }
}

impl<'a, T: Scalar> Sum<&'a XYZ<T>> for XYZ<T> {
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |acc, x| acc + *x)
    }
}
