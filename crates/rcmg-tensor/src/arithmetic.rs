//! 原Tensor同一实现按职责分文件，公开类型/方法路径不变。
use crate::Tensor;

impl Tensor {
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

    /// 同形张量相减；形状不同返回None，来源均保持不变。
    pub fn sub(&self, other: &Self) -> Option<Self> {
        if self.shape != other.shape {
            return None;
        }
        let mut result = self.clone();
        for (value, rhs) in result.data.iter_mut().zip(&other.data) {
            *value -= rhs;
        }
        Some(result)
    }
}
