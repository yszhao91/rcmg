//! 原Tensor同一实现按职责分文件，公开类型/方法路径不变。
use crate::Tensor;

impl Tensor {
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
}
