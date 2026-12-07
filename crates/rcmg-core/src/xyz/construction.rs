//! 无标量语义的坐标构造与映射，不引入Copy或宿主数据模型。
use super::XYZ;

impl<T> XYZ<T> {
    /// 按值构造原坐标，允许拥有梯度存储的非Copy标量。
    #[inline]
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }

    /// 借用各分量并映射到新标量；不克隆源分量，不改变单位或维数。
    #[inline]
    pub fn map_ref<U>(&self, mut map: impl FnMut(&T) -> U) -> XYZ<U> {
        XYZ::new(map(&self.x), map(&self.y), map(&self.z))
    }
}

impl<T: Clone> XYZ<T> {
    /// 创建相同分量的坐标；前两项克隆，最后一项移动原值。
    #[inline]
    pub fn splat(value: T) -> Self {
        Self::new(value.clone(), value.clone(), value)
    }
}
