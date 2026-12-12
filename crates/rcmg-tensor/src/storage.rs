//! 原Tensor同一实现按职责分文件，公开类型/方法路径不变。
use crate::{Shape, Tensor};
use alloc::vec::Vec;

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
}
