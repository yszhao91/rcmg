//! 原Tensor同一实现按职责分文件，公开类型/方法路径不变。
use crate::Tensor;
use alloc::vec::Vec;

impl Tensor {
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
