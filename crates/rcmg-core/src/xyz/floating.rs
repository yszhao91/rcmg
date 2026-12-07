//! 原浮点几何运算；保f32/f64算序和既有准入策略。
use super::XYZ;
use crate::scalar::FloatScalar;
// 浮点数专用方法
impl<T: FloatScalar> XYZ<T> {
    /// 长度
    #[inline]
    pub fn length(self) -> T {
        self.length_squared().sqrt()
    }

    /// 归一化（返回单位坐标）
    ///
    /// # Panics
    ///
    /// 如果长度为 0，则 panic
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        Self {
            x: self.x / len,
            y: self.y / len,
            z: self.z / len,
        }
    }

    /// 安全归一化（如果长度为 0，返回 None）
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        let len_sq = self.length_squared();
        let epsilon = T::from_f32(1e-10);
        if len_sq > epsilon {
            let len = len_sq.sqrt();
            Some(Self {
                x: self.x / len,
                y: self.y / len,
                z: self.z / len,
            })
        } else {
            None
        }
    }

    /// 归一化，如果长度为 0 则返回零向量
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        self.try_normalize().unwrap_or(Self::ZERO)
    }

    /// 线性插值
    ///
    /// lerp(a, b, t) = (1-t)a + tb
    #[inline]
    pub fn lerp(self, other: Self, t: T) -> Self {
        self + (other - self) * t
    }

    /// 距离的平方
    #[inline]
    pub fn distance_squared(self, other: Self) -> T {
        (other - self).length_squared()
    }

    /// 距离
    #[inline]
    pub fn distance(self, other: Self) -> T {
        (other - self).length()
    }

    /// 反射向量
    ///
    /// reflect(v, n) = v - 2(v·n)n
    ///
    /// 其中 n 必须是单位向量
    #[inline]
    pub fn reflect(self, normal: Self) -> Self {
        let two = T::from_f32(2.0);
        self - normal * (self.dot(normal) * two)
    }

    /// 折射向量
    ///
    /// refract(v, n, eta) 根据 Snell 定律计算折射向量
    ///
    /// 其中：
    /// - v: 入射向量（单位向量）
    /// - n: 法向量（单位向量）
    /// - eta: 折射率比值（eta = eta_incident / eta_transmitted）
    #[inline]
    pub fn refract(self, normal: Self, eta: T) -> Option<Self> {
        let dot = self.dot(normal);
        let one = T::from_f32(1.0);
        let k = one - eta * eta * (one - dot * dot);
        if k >= T::from_f32(0.0) {
            Some(self * eta - normal * (eta * dot + k.sqrt()))
        } else {
            None
        }
    }

    /// 平方根（逐分量）
    #[inline]
    pub fn sqrt(self) -> Self {
        Self::new(self.x.sqrt(), self.y.sqrt(), self.z.sqrt())
    }
}
