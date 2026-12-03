//! 持有 f32 数据的 CPU 张量计算。
//!
//! [`Tensor`] 保存行主序数据、形状和步幅，提供索引、同形算术、
//! 轴归约、二维转置/矩阵乘法及分配型广播。
//! reshape、转置和广播返回拥有数据的新对象，不是零拷贝视图。
//! `gpu` 当前为空 feature，没有设备执行后端；形状/分配及非法轴
//! 也没有统一 Result 合同，不能假定完整 NumPy 语义。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;
use alloc::vec::Vec;

/// 张量形状
pub type Shape = Vec<usize>;

/// 张量数据结构
#[derive(Debug, Clone)]
pub struct Tensor {
    /// 数据（一维数组）
    pub data: Vec<f32>,
    /// 形状（各维度大小）
    pub shape: Shape,
    /// 步幅（用于索引计算）
    pub strides: Vec<usize>,
}

impl Tensor {
    /// 创建全零张量
    pub fn zeros(shape: Shape) -> Self {
        let size = shape.iter().product();
        let strides = Self::compute_strides(&shape);
        Self {
            data: alloc::vec![0.0; size],
            shape,
            strides,
        }
    }

    /// 创建全一张量
    pub fn ones(shape: Shape) -> Self {
        let size = shape.iter().product();
        let strides = Self::compute_strides(&shape);
        Self {
            data: alloc::vec![1.0; size],
            shape,
            strides,
        }
    }

    /// 从切片创建张量
    pub fn from_slice(data: &[f32], shape: Shape) -> Option<Self> {
        let size: usize = shape.iter().product();
        if data.len() != size {
            return None;
        }
        let strides = Self::compute_strides(&shape);
        Some(Self {
            data: data.to_vec(),
            shape,
            strides,
        })
    }

    /// 创建标量张量
    pub fn scalar(value: f32) -> Self {
        Self {
            data: alloc::vec![value],
            shape: alloc::vec![],
            strides: alloc::vec![],
        }
    }

    /// 计算步幅（行主序）
    fn compute_strides(shape: &[usize]) -> Vec<usize> {
        let mut strides = Vec::with_capacity(shape.len());
        let mut stride = 1;
        for &dim in shape.iter().rev() {
            strides.push(stride);
            stride *= dim;
        }
        strides.reverse();
        strides
    }

    /// 获取张量的秩（维度数）
    pub fn rank(&self) -> usize {
        self.shape.len()
    }

    /// 获取张量的元素总数
    pub fn size(&self) -> usize {
        self.data.len()
    }

    /// 多维索引转换为一维索引
    fn index_to_offset(&self, indices: &[usize]) -> Option<usize> {
        if indices.len() != self.shape.len() {
            return None;
        }

        let mut offset = 0;
        for (i, &idx) in indices.iter().enumerate() {
            if idx >= self.shape[i] {
                return None;
            }
            offset += idx * self.strides[i];
        }
        Some(offset)
    }

    /// 获取元素
    pub fn get(&self, indices: &[usize]) -> Option<f32> {
        self.index_to_offset(indices)
            .map(|offset| self.data[offset])
    }

    /// 设置元素
    pub fn set(&mut self, indices: &[usize], value: f32) -> bool {
        if let Some(offset) = self.index_to_offset(indices) {
            self.data[offset] = value;
            true
        } else {
            false
        }
    }

    /// 重塑张量（不改变数据）
    pub fn reshape(&self, new_shape: Shape) -> Option<Self> {
        let new_size: usize = new_shape.iter().product();
        if new_size != self.size() {
            return None;
        }

        Some(Self {
            data: self.data.clone(),
            shape: new_shape.clone(),
            strides: Self::compute_strides(&new_shape),
        })
    }

    /// 转置（仅支持 2D 张量）
    pub fn transpose(&self) -> Option<Self> {
        if self.rank() != 2 {
            return None;
        }

        let rows = self.shape[0];
        let cols = self.shape[1];
        let mut result = Self::zeros(alloc::vec![cols, rows]);

        for i in 0..rows {
            for j in 0..cols {
                if let Some(value) = self.get(&[i, j]) {
                    result.set(&[j, i], value);
                }
            }
        }

        Some(result)
    }

    /// 元素级加法
    pub fn add(&self, other: &Self) -> Option<Self> {
        if self.shape != other.shape {
            return None;
        }

        let mut result = self.clone();
        for i in 0..result.data.len() {
            result.data[i] += other.data[i];
        }
        Some(result)
    }

    /// 元素级乘法
    pub fn mul(&self, other: &Self) -> Option<Self> {
        if self.shape != other.shape {
            return None;
        }

        let mut result = self.clone();
        for i in 0..result.data.len() {
            result.data[i] *= other.data[i];
        }
        Some(result)
    }

    /// 标量乘法
    pub fn scale(&self, scalar: f32) -> Self {
        let mut result = self.clone();
        for value in &mut result.data {
            *value *= scalar;
        }
        result
    }

    /// 求和（沿指定轴）
    pub fn sum(&self, axis: Option<usize>) -> Self {
        match axis {
            None => {
                // 全局求和
                let sum: f32 = self.data.iter().sum();
                Self::scalar(sum)
            }
            Some(ax) if ax < self.rank() => {
                // 沿指定轴求和
                let mut new_shape = self.shape.clone();
                new_shape.remove(ax);
                if new_shape.is_empty() {
                    new_shape.push(1);
                }

                let mut result = Self::zeros(new_shape.clone());
                self.reduce_axis(ax, &mut result, |acc, val| acc + val);
                result
            }
            _ => Self::scalar(0.0),
        }
    }

    /// 平均值（沿指定轴）
    pub fn mean(&self, axis: Option<usize>) -> Self {
        match axis {
            None => {
                let sum: f32 = self.data.iter().sum();
                Self::scalar(sum / self.size() as f32)
            }
            Some(ax) if ax < self.rank() => {
                let sum_tensor = self.sum(Some(ax));
                let count = self.shape[ax] as f32;
                sum_tensor.scale(1.0 / count)
            }
            _ => Self::scalar(0.0),
        }
    }

    /// 最大值（沿指定轴）
    pub fn max(&self, axis: Option<usize>) -> Self {
        match axis {
            None => {
                let max = self.data.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
                Self::scalar(max)
            }
            Some(ax) if ax < self.rank() => {
                let mut new_shape = self.shape.clone();
                new_shape.remove(ax);
                if new_shape.is_empty() {
                    new_shape.push(1);
                }

                let mut result = Self::zeros(new_shape.clone());
                for i in 0..result.data.len() {
                    result.data[i] = f32::NEG_INFINITY;
                }
                self.reduce_axis(ax, &mut result, |acc, val| acc.max(val));
                result
            }
            _ => Self::scalar(f32::NEG_INFINITY),
        }
    }

    /// 最小值（沿指定轴）
    pub fn min(&self, axis: Option<usize>) -> Self {
        match axis {
            None => {
                let min = self.data.iter().fold(f32::INFINITY, |a, &b| a.min(b));
                Self::scalar(min)
            }
            Some(ax) if ax < self.rank() => {
                let mut new_shape = self.shape.clone();
                new_shape.remove(ax);
                if new_shape.is_empty() {
                    new_shape.push(1);
                }

                let mut result = Self::zeros(new_shape.clone());
                for i in 0..result.data.len() {
                    result.data[i] = f32::INFINITY;
                }
                self.reduce_axis(ax, &mut result, |acc, val| acc.min(val));
                result
            }
            _ => Self::scalar(f32::INFINITY),
        }
    }

    /// 沿指定轴归约的辅助函数
    fn reduce_axis<F>(&self, axis: usize, result: &mut Self, op: F)
    where
        F: Fn(f32, f32) -> f32,
    {
        let axis_size = self.shape[axis];
        let outer_size: usize = self.shape[..axis].iter().product();
        let inner_size: usize = self.shape[axis + 1..].iter().product();

        for outer in 0..outer_size {
            for inner in 0..inner_size {
                let result_idx = outer * inner_size + inner;
                for ax_idx in 0..axis_size {
                    let src_idx = outer * axis_size * inner_size + ax_idx * inner_size + inner;
                    result.data[result_idx] = op(result.data[result_idx], self.data[src_idx]);
                }
            }
        }
    }

    /// 矩阵乘法（仅支持 2D 张量）
    pub fn matmul(&self, other: &Self) -> Option<Self> {
        if self.rank() != 2 || other.rank() != 2 {
            return None;
        }

        let m = self.shape[0];
        let k = self.shape[1];
        let n = other.shape[1];

        if k != other.shape[0] {
            return None;
        }

        let mut result = Self::zeros(alloc::vec![m, n]);

        for i in 0..m {
            for j in 0..n {
                let mut sum = 0.0;
                for p in 0..k {
                    if let (Some(a), Some(b)) = (self.get(&[i, p]), other.get(&[p, j])) {
                        sum += a * b;
                    }
                }
                result.set(&[i, j], sum);
            }
        }

        Some(result)
    }

    /// 广播到目标形状
    pub fn broadcast_to(&self, target_shape: &[usize]) -> Option<Self> {
        if !Self::can_broadcast(&self.shape, target_shape) {
            return None;
        }

        let mut result = Self::zeros(target_shape.to_vec());
        let rank_diff = target_shape.len() - self.shape.len();

        // 遍历目标张量的所有索引
        let size: usize = target_shape.iter().product();
        for i in 0..size {
            let target_indices = Self::flat_to_indices(i, target_shape);

            // 映射到源张量的索引
            let mut src_indices = Vec::new();
            for (j, &idx) in target_indices.iter().enumerate() {
                if j < rank_diff {
                    continue; // 跳过新增的维度
                }
                let src_dim = j - rank_diff;
                if self.shape[src_dim] == 1 {
                    src_indices.push(0); // 广播维度
                } else {
                    src_indices.push(idx);
                }
            }

            if let Some(value) = self.get(&src_indices) {
                result.data[i] = value;
            }
        }

        Some(result)
    }

    /// 检查是否可以广播
    fn can_broadcast(shape1: &[usize], shape2: &[usize]) -> bool {
        let len1 = shape1.len();
        let len2 = shape2.len();
        let min_len = len1.min(len2);

        for i in 0..min_len {
            let dim1 = shape1[len1 - 1 - i];
            let dim2 = shape2[len2 - 1 - i];
            if dim1 != dim2 && dim1 != 1 && dim2 != 1 {
                return false;
            }
        }
        true
    }

    /// 一维索引转多维索引
    fn flat_to_indices(mut flat: usize, shape: &[usize]) -> Vec<usize> {
        let mut indices = Vec::with_capacity(shape.len());
        for &dim in shape.iter().rev() {
            indices.push(flat % dim);
            flat /= dim;
        }
        indices.reverse();
        indices
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zeros() {
        let tensor = Tensor::zeros(alloc::vec![2, 3]);
        assert_eq!(tensor.shape, alloc::vec![2, 3]);
        assert_eq!(tensor.size(), 6);
        assert_eq!(tensor.data, alloc::vec![0.0; 6]);
    }

    #[test]
    fn test_ones() {
        let tensor = Tensor::ones(alloc::vec![2, 2]);
        assert_eq!(tensor.shape, alloc::vec![2, 2]);
        assert_eq!(tensor.data, alloc::vec![1.0; 4]);
    }

    #[test]
    fn test_from_slice() {
        let data = [1.0, 2.0, 3.0, 4.0];
        let tensor = Tensor::from_slice(&data, alloc::vec![2, 2]).unwrap();
        assert_eq!(tensor.shape, alloc::vec![2, 2]);
        assert_eq!(tensor.data, alloc::vec![1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn test_from_slice_invalid() {
        let data = [1.0, 2.0, 3.0];
        let tensor = Tensor::from_slice(&data, alloc::vec![2, 2]);
        assert!(tensor.is_none());
    }

    #[test]
    fn test_scalar() {
        let tensor = Tensor::scalar(42.0);
        assert_eq!(tensor.rank(), 0);
        assert_eq!(tensor.size(), 1);
        assert_eq!(tensor.data[0], 42.0);
    }

    #[test]
    fn test_rank() {
        let tensor = Tensor::zeros(alloc::vec![2, 3, 4]);
        assert_eq!(tensor.rank(), 3);
    }

    #[test]
    fn test_get_set() {
        let mut tensor = Tensor::zeros(alloc::vec![2, 3]);
        assert!(tensor.set(&[1, 2], 5.0));
        assert_eq!(tensor.get(&[1, 2]), Some(5.0));
    }

    #[test]
    fn test_get_out_of_bounds() {
        let tensor = Tensor::zeros(alloc::vec![2, 3]);
        assert_eq!(tensor.get(&[2, 0]), None);
        assert_eq!(tensor.get(&[0, 3]), None);
    }

    #[test]
    fn test_reshape() {
        let tensor =
            Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], alloc::vec![2, 3]).unwrap();
        let reshaped = tensor.reshape(alloc::vec![3, 2]).unwrap();
        assert_eq!(reshaped.shape, alloc::vec![3, 2]);
        assert_eq!(reshaped.data, tensor.data);
    }

    #[test]
    fn test_reshape_invalid() {
        let tensor = Tensor::zeros(alloc::vec![2, 3]);
        let reshaped = tensor.reshape(alloc::vec![2, 2]);
        assert!(reshaped.is_none());
    }

    #[test]
    fn test_transpose() {
        let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let transposed = tensor.transpose().unwrap();
        assert_eq!(transposed.shape, alloc::vec![2, 2]);
        assert_eq!(transposed.get(&[0, 0]), Some(1.0));
        assert_eq!(transposed.get(&[0, 1]), Some(3.0));
        assert_eq!(transposed.get(&[1, 0]), Some(2.0));
        assert_eq!(transposed.get(&[1, 1]), Some(4.0));
    }

    #[test]
    fn test_add() {
        let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let b = Tensor::from_slice(&[5.0, 6.0, 7.0, 8.0], alloc::vec![2, 2]).unwrap();
        let c = a.add(&b).unwrap();
        assert_eq!(c.data, alloc::vec![6.0, 8.0, 10.0, 12.0]);
    }

    #[test]
    fn test_mul() {
        let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let b = Tensor::from_slice(&[2.0, 2.0, 2.0, 2.0], alloc::vec![2, 2]).unwrap();
        let c = a.mul(&b).unwrap();
        assert_eq!(c.data, alloc::vec![2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn test_scale() {
        let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let b = a.scale(2.0);
        assert_eq!(b.data, alloc::vec![2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn test_sum_all() {
        let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let sum = tensor.sum(None);
        assert_eq!(sum.data[0], 10.0);
    }

    #[test]
    fn test_sum_axis() {
        let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let sum = tensor.sum(Some(0));
        assert_eq!(sum.shape, alloc::vec![2]);
        assert_eq!(sum.data, alloc::vec![4.0, 6.0]);
    }

    #[test]
    fn test_mean_all() {
        let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let mean = tensor.mean(None);
        assert_eq!(mean.data[0], 2.5);
    }

    #[test]
    fn test_mean_axis() {
        let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let mean = tensor.mean(Some(0));
        assert_eq!(mean.shape, alloc::vec![2]);
        assert_eq!(mean.data, alloc::vec![2.0, 3.0]);
    }

    #[test]
    fn test_max_all() {
        let tensor = Tensor::from_slice(&[1.0, 4.0, 2.0, 3.0], alloc::vec![2, 2]).unwrap();
        let max = tensor.max(None);
        assert_eq!(max.data[0], 4.0);
    }

    #[test]
    fn test_min_all() {
        let tensor = Tensor::from_slice(&[1.0, 4.0, 2.0, 3.0], alloc::vec![2, 2]).unwrap();
        let min = tensor.min(None);
        assert_eq!(min.data[0], 1.0);
    }

    #[test]
    fn test_matmul() {
        let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let b = Tensor::from_slice(&[2.0, 0.0, 1.0, 2.0], alloc::vec![2, 2]).unwrap();
        let c = a.matmul(&b).unwrap();
        assert_eq!(c.shape, alloc::vec![2, 2]);
        assert_eq!(c.get(&[0, 0]), Some(4.0));
        assert_eq!(c.get(&[0, 1]), Some(4.0));
        assert_eq!(c.get(&[1, 0]), Some(10.0));
        assert_eq!(c.get(&[1, 1]), Some(8.0));
    }

    #[test]
    fn test_matmul_invalid() {
        let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
        let b = Tensor::from_slice(&[1.0, 2.0, 3.0], alloc::vec![3, 1]).unwrap();
        let c = a.matmul(&b);
        assert!(c.is_none());
    }

    #[test]
    fn test_broadcast_to() {
        let tensor = Tensor::from_slice(&[1.0, 2.0], alloc::vec![2, 1]).unwrap();
        let broadcasted = tensor.broadcast_to(&[2, 3]).unwrap();
        assert_eq!(broadcasted.shape, alloc::vec![2, 3]);
        assert_eq!(broadcasted.get(&[0, 0]), Some(1.0));
        assert_eq!(broadcasted.get(&[0, 1]), Some(1.0));
        assert_eq!(broadcasted.get(&[0, 2]), Some(1.0));
        assert_eq!(broadcasted.get(&[1, 0]), Some(2.0));
    }

    #[test]
    fn test_can_broadcast() {
        assert!(Tensor::can_broadcast(&[2, 1], &[2, 3]));
        assert!(Tensor::can_broadcast(&[1, 3], &[2, 3]));
        assert!(!Tensor::can_broadcast(&[2, 3], &[2, 4]));
    }
}
