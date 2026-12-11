//! 原浮点向量度量正文。
use super::*;

// 浮点数专用方法
impl<T: FloatScalar> Vec2<T> {
    /// 叉积（2D 返回标量）
    ///
    /// cross(a, b) = aₓbᵧ - aᵧbₓ
    ///
    /// 返回值的符号表示旋转方向：
    /// - 正值：b 在 a 的逆时针方向
    /// - 负值：b 在 a 的顺时针方向
    /// - 零：a 和 b 平行
    #[inline]
    pub fn cross(self, other: Self) -> T {
        self.inner.cross(other.inner)
    }

    /// 长度
    #[inline]
    pub fn length(self) -> T {
        self.inner.length()
    }

    /// 归一化（返回单位向量）
    ///
    /// 未检查运算；零/非有限/极端尺度可能产生非有限值，需拒绝时使用try_normalize。
    #[inline]
    pub fn normalize(self) -> Self {
        Self {
            inner: self.inner.normalize(),
        }
    }

    /// 检查归一化（零或非有限向量返回 None，有限非零按缩放核处理）
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        self.inner.try_normalize().map(|inner| Self { inner })
    }

    /// 归一化；零或非有限输入显式回退为零向量
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        Self {
            inner: self.inner.normalize_or_zero(),
        }
    }

    /// 线性插值
    ///
    /// lerp(a, b, t) = (1-t)a + tb
    #[inline]
    pub fn lerp(self, other: Self, t: T) -> Self {
        Self {
            inner: self.inner.lerp(other.inner, t),
        }
    }

    /// 距离的平方
    #[inline]
    pub fn distance_squared(self, other: Self) -> T {
        self.inner.distance_squared(other.inner)
    }

    /// 距离
    #[inline]
    pub fn distance(self, other: Self) -> T {
        self.inner.distance(other.inner)
    }

    /// 判断是否接近零向量
    #[inline]
    pub fn is_near_zero(self, epsilon: T) -> bool {
        self.length_squared() < epsilon * epsilon
    }

    /// 判断是否为单位向量
    #[inline]
    pub fn is_normalized(self, epsilon: T) -> bool {
        let len_sq = self.length_squared();
        (len_sq - T::ONE).abs() < epsilon
    }

    /// 旋转向量（逆时针）
    ///
    /// # 参数
    ///
    /// - `angle`: 旋转角度（弧度）
    #[inline]
    pub fn rotate(self, angle: T) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        Self::new(
            self.inner.x * cos - self.inner.y * sin,
            self.inner.x * sin + self.inner.y * cos,
        )
    }

    /// 垂直向量（逆时针旋转 90 度）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::Vec2;
    ///
    /// let v = Vec2::new(1.0, 0.0);
    /// let perp = v.perp();
    /// assert_eq!(perp, Vec2::new(0.0, 1.0));
    /// ```
    #[inline]
    pub fn perp(self) -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self {
            inner: self.inner.perp(),
        }
    }

    /// 计算与另一个向量的夹角（弧度）
    ///
    /// 返回值范围：[0, π]
    #[inline]
    pub fn angle(self, other: Self) -> T {
        let dot = self.dot(other);
        let len_product = self.length() * other.length();
        (dot / len_product).acos()
    }
}
