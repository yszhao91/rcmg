//! 原浮点坐标运算；checked归一化复用Core缩放范数，不把世界尺度当作零阈值。
use super::XYZ;
use crate::scalar::FloatScalar;
// 浮点数专用方法
impl<T: FloatScalar> XYZ<T> {
    /// 长度
    #[inline]
    pub fn length(self) -> T {
        self.length_squared().sqrt()
    }

    /// 按原平方范数直接归一化；调用方保证非零有限且中间量可表示。
    /// 非法/超范围输入按IEEE算术传播，不承诺panic；需要检查时用try_normalize。
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        Self {
            x: self.x / len,
            y: self.y / len,
            z: self.z / len,
        }
    }

    /// 检查并归一化：零或非有限向量返回None；非零不使用固定长度阈值。
    /// 先消除输入尺度，再复用Core范数，避免平方下溢或真实长度溢出。
    /// 结果为原标量的近似单位向量，不提供各分量方向误差证书。
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        let [x, y, z] = crate::reduction::unit_array([self.x, self.y, self.z])?;
        Some(Self::new(x, y, z))
    }

    /// 检查归一化；零或非有限输入显式回退零向量。需要区分失败时使用try_normalize。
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
