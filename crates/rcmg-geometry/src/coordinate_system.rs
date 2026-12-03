//! 坐标系（CoordinateSystem）- 原点 + 轴
//!
//! 在 CAD 和工程几何中，坐标系定义了一个局部参考框架。

use rcmg_core::{FloatScalar, Mat3, Mat4, XY, XYZ};

/// 二维空间中的坐标系
///
/// 由原点和两个正交的单位向量（X轴、Y轴）定义。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::CoordinateSystem2;
/// use rcmg_core::XY;
///
/// // 创建标准坐标系
/// let cs = CoordinateSystem2::<f32>::identity();
///
/// // 将局部坐标转换为全局坐标
/// let local_point = XY::new(1.0, 2.0);
/// let global_point = cs.to_global(local_point);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateSystem2<T: FloatScalar = f32> {
    /// 坐标系原点
    pub origin: XY<T>,

    /// X 轴方向（单位向量）
    pub x_axis: XY<T>,

    /// Y 轴方向（单位向量）
    pub y_axis: XY<T>,
}

impl<T: FloatScalar> CoordinateSystem2<T> {
    /// 创建新的坐标系
    ///
    /// # 参数
    ///
    /// - `origin` - 坐标系原点
    /// - `x_axis` - X 轴方向（会自动归一化）
    ///
    /// Y 轴会自动计算以形成右手坐标系。
    #[inline]
    pub fn new(origin: XY<T>, x_axis: XY<T>) -> Self {
        let x = x_axis.normalize();
        let y = XY::new(T::from_f32(-1.0) * x.y, x.x); // 逆时针旋转 90 度
        Self {
            origin,
            x_axis: x,
            y_axis: y,
        }
    }

    /// 从两个轴创建坐标系
    ///
    /// # 参数
    ///
    /// - `origin` - 坐标系原点
    /// - `x_axis` - X 轴方向（会自动归一化）
    /// - `y_axis` - Y 轴方向（会自动归一化）
    ///
    /// 注意：不会自动正交化，调用者需要确保两个轴相互正交。
    #[inline]
    pub fn from_axes(origin: XY<T>, x_axis: XY<T>, y_axis: XY<T>) -> Self {
        Self {
            origin,
            x_axis: x_axis.normalize(),
            y_axis: y_axis.normalize(),
        }
    }

    /// 创建标准坐标系（世界坐标系）
    #[inline]
    pub fn identity() -> Self {
        Self {
            origin: XY::new(T::ZERO, T::ZERO),
            x_axis: XY::new(T::ONE, T::ZERO),
            y_axis: XY::new(T::ZERO, T::ONE),
        }
    }

    /// 将局部坐标转换为全局坐标
    #[inline]
    pub fn to_global(&self, local: XY<T>) -> XY<T> {
        self.origin + self.x_axis * local.x + self.y_axis * local.y
    }

    /// 将全局坐标转换为局部坐标
    #[inline]
    pub fn to_local(&self, global: XY<T>) -> XY<T> {
        let v = global - self.origin;
        XY::new(v.dot(self.x_axis), v.dot(self.y_axis))
    }

    /// 转换为 3x3 变换矩阵
    #[inline]
    pub fn to_matrix(&self) -> Mat3<T> {
        Mat3::from_cols(
            XYZ::new(self.x_axis.x, self.x_axis.y, T::ZERO),
            XYZ::new(self.y_axis.x, self.y_axis.y, T::ZERO),
            XYZ::new(self.origin.x, self.origin.y, T::ONE),
        )
    }

    /// 平移坐标系
    #[inline]
    pub fn translated(&self, offset: XY<T>) -> Self {
        Self {
            origin: self.origin + offset,
            x_axis: self.x_axis,
            y_axis: self.y_axis,
        }
    }

    /// 旋转坐标系（逆时针）
    ///
    /// # 参数
    ///
    /// - `angle` - 旋转角度（弧度）
    #[inline]
    pub fn rotated(&self, angle: T) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        let new_x = XY::new(
            self.x_axis.x * cos - self.x_axis.y * sin,
            self.x_axis.x * sin + self.x_axis.y * cos,
        );
        let new_y = XY::new(
            self.y_axis.x * cos - self.y_axis.y * sin,
            self.y_axis.x * sin + self.y_axis.y * cos,
        );
        Self {
            origin: self.origin,
            x_axis: new_x,
            y_axis: new_y,
        }
    }

    /// 组合两个坐标系变换（self * other）
    ///
    /// 相当于先应用 other，再应用 self。
    #[inline]
    pub fn compose(&self, other: &Self) -> Self {
        let new_origin = self.to_global(other.origin);
        let new_x = self.x_axis * other.x_axis.x + self.y_axis * other.x_axis.y;
        let new_y = self.x_axis * other.y_axis.x + self.y_axis * other.y_axis.y;
        Self {
            origin: new_origin,
            x_axis: new_x,
            y_axis: new_y,
        }
    }

    /// 计算逆变换
    #[inline]
    pub fn inverse(&self) -> Self {
        let neg_origin = XY::new(
            T::from_f32(-1.0) * self.origin.x,
            T::from_f32(-1.0) * self.origin.y,
        );
        let new_origin = XY::new(
            self.x_axis.x * neg_origin.x + self.x_axis.y * neg_origin.y,
            self.y_axis.x * neg_origin.x + self.y_axis.y * neg_origin.y,
        );
        Self {
            origin: new_origin,
            x_axis: XY::new(self.x_axis.x, self.y_axis.x),
            y_axis: XY::new(self.x_axis.y, self.y_axis.y),
        }
    }

    /// 变换点（应用平移和旋转）
    #[inline]
    pub fn transform_point(&self, point: XY<T>) -> XY<T> {
        self.to_global(point)
    }

    /// 变换向量（仅应用旋转，不应用平移）
    #[inline]
    pub fn transform_vector(&self, vec: XY<T>) -> XY<T> {
        self.x_axis * vec.x + self.y_axis * vec.y
    }

    /// 变换方向（应用旋转并归一化）
    #[inline]
    pub fn transform_direction(&self, dir: XY<T>) -> XY<T> {
        self.transform_vector(dir).normalize()
    }
}

/// 三维空间中的坐标系
///
/// 由原点和三个正交的单位向量（X轴、Y轴、Z轴）定义。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::CoordinateSystem;
/// use rcmg_core::XYZ;
///
/// // 创建标准坐标系
/// let cs = CoordinateSystem::<f32>::identity();
///
/// // 将局部坐标转换为全局坐标
/// let local_point = XYZ::new(1.0, 2.0, 3.0);
/// let global_point = cs.to_global(local_point);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CoordinateSystem<T: FloatScalar = f32> {
    /// 坐标系原点
    pub origin: XYZ<T>,

    /// X 轴方向（单位向量）
    pub x_axis: XYZ<T>,

    /// Y 轴方向（单位向量）
    pub y_axis: XYZ<T>,

    /// Z 轴方向（单位向量）
    pub z_axis: XYZ<T>,
}

impl<T: FloatScalar> CoordinateSystem<T> {
    /// 创建新的坐标系
    ///
    /// # 参数
    ///
    /// - `origin` - 坐标系原点
    /// - `x_axis` - X 轴方向（会自动归一化）
    /// - `y_axis` - Y 轴方向（会自动归一化）
    /// - `z_axis` - Z 轴方向（会自动归一化）
    ///
    /// 注意：不会自动正交化，调用者需要确保三个轴相互正交。
    #[inline]
    pub fn new(origin: XYZ<T>, x_axis: XYZ<T>, y_axis: XYZ<T>, z_axis: XYZ<T>) -> Self {
        Self {
            origin,
            x_axis: x_axis.normalize(),
            y_axis: y_axis.normalize(),
            z_axis: z_axis.normalize(),
        }
    }

    /// 创建标准坐标系（世界坐标系）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    /// use rcmg_core::XYZ;
    ///
    /// let cs = CoordinateSystem::<f32>::identity();
    /// assert_eq!(cs.origin, XYZ::new(0.0, 0.0, 0.0));
    /// assert_eq!(cs.x_axis, XYZ::new(1.0, 0.0, 0.0));
    /// ```
    #[inline]
    pub fn identity() -> Self {
        Self {
            origin: XYZ::new(T::ZERO, T::ZERO, T::ZERO),
            x_axis: XYZ::new(T::ONE, T::ZERO, T::ZERO),
            y_axis: XYZ::new(T::ZERO, T::ONE, T::ZERO),
            z_axis: XYZ::new(T::ZERO, T::ZERO, T::ONE),
        }
    }

    /// 从原点和 Z 轴创建坐标系
    ///
    /// X 轴和 Y 轴会自动计算以形成右手坐标系。
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    /// use rcmg_core::XYZ;
    ///
    /// let origin = XYZ::new(0.0, 0.0, 0.0);
    /// let z_axis = XYZ::new(0.0, 0.0, 1.0);
    /// let cs = CoordinateSystem::from_origin_and_z(origin, z_axis);
    /// ```
    #[inline]
    pub fn from_origin_and_z(origin: XYZ<T>, z_axis: XYZ<T>) -> Self {
        let z = z_axis.normalize();

        // 选择一个不平行于 Z 轴的向量
        let up = if z.y.abs() < T::from_f32(0.9) {
            XYZ::new(T::ZERO, T::ONE, T::ZERO)
        } else {
            XYZ::new(T::ONE, T::ZERO, T::ZERO)
        };

        let x = up.cross(z).normalize();
        let y = z.cross(x).normalize();

        Self {
            origin,
            x_axis: x,
            y_axis: y,
            z_axis: z,
        }
    }

    /// 将局部坐标转换为全局坐标
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    /// use rcmg_core::XYZ;
    ///
    /// let cs = CoordinateSystem::identity();
    /// let local = XYZ::new(1.0, 2.0, 3.0);
    /// let global = cs.to_global(local);
    /// assert_eq!(global, XYZ::new(1.0, 2.0, 3.0));
    /// ```
    #[inline]
    pub fn to_global(&self, local: XYZ<T>) -> XYZ<T> {
        self.origin + self.x_axis * local.x + self.y_axis * local.y + self.z_axis * local.z
    }

    /// 将全局坐标转换为局部坐标
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    /// use rcmg_core::XYZ;
    ///
    /// let cs = CoordinateSystem::identity();
    /// let global = XYZ::new(1.0, 2.0, 3.0);
    /// let local = cs.to_local(global);
    /// assert_eq!(local, XYZ::new(1.0, 2.0, 3.0));
    /// ```
    #[inline]
    pub fn to_local(&self, global: XYZ<T>) -> XYZ<T> {
        let v = global - self.origin;
        XYZ::new(v.dot(self.x_axis), v.dot(self.y_axis), v.dot(self.z_axis))
    }

    /// 转换为 4x4 变换矩阵
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    ///
    /// let cs = CoordinateSystem::<f32>::identity();
    /// let matrix = cs.to_matrix();
    /// ```
    #[inline]
    pub fn to_matrix(&self) -> Mat4<T> {
        Mat4::from_cols(
            self.x_axis.extend(T::ZERO),
            self.y_axis.extend(T::ZERO),
            self.z_axis.extend(T::ZERO),
            self.origin.extend(T::ONE),
        )
    }

    /// 平移坐标系
    #[inline]
    pub fn translated(&self, offset: XYZ<T>) -> Self {
        Self {
            origin: self.origin + offset,
            x_axis: self.x_axis,
            y_axis: self.y_axis,
            z_axis: self.z_axis,
        }
    }

    /// 组合两个坐标系变换（self * other）
    ///
    /// 相当于先应用 other，再应用 self。
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    /// use rcmg_core::XYZ;
    ///
    /// let cs1 = CoordinateSystem::identity().translated(XYZ::new(10.0, 0.0, 0.0));
    /// let cs2 = CoordinateSystem::identity().translated(XYZ::new(0.0, 5.0, 0.0));
    /// let composed = cs1.compose(&cs2);
    ///
    /// let point = XYZ::new(1.0, 1.0, 1.0);
    /// let result = composed.to_global(point);
    /// // 先应用 cs2: (1,1,1) -> (1,6,1)
    /// // 再应用 cs1: (1,6,1) -> (11,6,1)
    /// ```
    #[inline]
    pub fn compose(&self, other: &Self) -> Self {
        // 新的原点 = self.to_global(other.origin)
        let new_origin = self.to_global(other.origin);

        // 新的轴 = self 旋转 other 的轴
        let new_x = self.x_axis * other.x_axis.x
            + self.y_axis * other.x_axis.y
            + self.z_axis * other.x_axis.z;
        let new_y = self.x_axis * other.y_axis.x
            + self.y_axis * other.y_axis.y
            + self.z_axis * other.y_axis.z;
        let new_z = self.x_axis * other.z_axis.x
            + self.y_axis * other.z_axis.y
            + self.z_axis * other.z_axis.z;

        Self {
            origin: new_origin,
            x_axis: new_x,
            y_axis: new_y,
            z_axis: new_z,
        }
    }

    /// 计算逆变换
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    /// use rcmg_core::XYZ;
    ///
    /// let cs = CoordinateSystem::identity().translated(XYZ::new(10.0, 20.0, 30.0));
    /// let inv = cs.inverse();
    ///
    /// let point = XYZ::new(15.0, 25.0, 35.0);
    /// let local = inv.to_global(point);
    /// assert!((local.x - 5.0_f32).abs() < 1e-6_f32);
    /// assert!((local.y - 5.0_f32).abs() < 1e-6_f32);
    /// assert!((local.z - 5.0_f32).abs() < 1e-6_f32);
    /// ```
    #[inline]
    pub fn inverse(&self) -> Self {
        // 旋转矩阵的逆 = 转置（因为是正交矩阵）
        // 新的原点 = -R^T * origin
        let neg_origin = XYZ::new(
            T::from_f32(-1.0) * self.origin.x,
            T::from_f32(-1.0) * self.origin.y,
            T::from_f32(-1.0) * self.origin.z,
        );

        let new_origin = XYZ::new(
            self.x_axis.x * neg_origin.x
                + self.x_axis.y * neg_origin.y
                + self.x_axis.z * neg_origin.z,
            self.y_axis.x * neg_origin.x
                + self.y_axis.y * neg_origin.y
                + self.y_axis.z * neg_origin.z,
            self.z_axis.x * neg_origin.x
                + self.z_axis.y * neg_origin.y
                + self.z_axis.z * neg_origin.z,
        );

        Self {
            origin: new_origin,
            x_axis: XYZ::new(self.x_axis.x, self.y_axis.x, self.z_axis.x),
            y_axis: XYZ::new(self.x_axis.y, self.y_axis.y, self.z_axis.y),
            z_axis: XYZ::new(self.x_axis.z, self.y_axis.z, self.z_axis.z),
        }
    }

    /// 变换点（应用平移和旋转）
    ///
    /// 这是 `to_global` 的别名，提供更直观的 API。
    #[inline]
    pub fn transform_point(&self, point: XYZ<T>) -> XYZ<T> {
        self.to_global(point)
    }

    /// 变换向量（仅应用旋转，不应用平移）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    /// use rcmg_core::XYZ;
    ///
    /// let cs = CoordinateSystem::identity().translated(XYZ::new(100.0, 100.0, 100.0));
    /// let vec = XYZ::new(1.0, 0.0, 0.0);
    /// let transformed = cs.transform_vector(vec);
    /// // 向量不受平移影响
    /// assert_eq!(transformed, XYZ::new(1.0, 0.0, 0.0));
    /// ```
    #[inline]
    pub fn transform_vector(&self, vec: XYZ<T>) -> XYZ<T> {
        self.x_axis * vec.x + self.y_axis * vec.y + self.z_axis * vec.z
    }

    /// 变换方向（应用旋转并归一化）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_geometry::CoordinateSystem;
    /// use rcmg_core::XYZ;
    ///
    /// let cs = CoordinateSystem::identity();
    /// let dir = XYZ::new(2.0, 0.0, 0.0);
    /// let transformed = cs.transform_direction(dir);
    /// assert_eq!(transformed, XYZ::new(1.0, 0.0, 0.0)); // 归一化
    /// ```
    #[inline]
    pub fn transform_direction(&self, dir: XYZ<T>) -> XYZ<T> {
        self.transform_vector(dir).normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // CoordinateSystem2 测试
    #[test]
    fn test_cs2_identity() {
        let cs = CoordinateSystem2::<f32>::identity();
        assert_eq!(cs.origin, XY::new(0.0, 0.0));
        assert_eq!(cs.x_axis, XY::new(1.0, 0.0));
        assert_eq!(cs.y_axis, XY::new(0.0, 1.0));
    }

    #[test]
    fn test_cs2_new() {
        let cs = CoordinateSystem2::new(XY::new(0.0_f32, 0.0), XY::new(1.0, 0.0));
        assert_eq!(cs.x_axis, XY::new(1.0, 0.0));
        assert_eq!(cs.y_axis, XY::new(0.0, 1.0));
    }

    #[test]
    fn test_cs2_to_global() {
        let cs = CoordinateSystem2::<f32>::identity();
        let local = XY::new(1.0, 2.0);
        let global = cs.to_global(local);
        assert_eq!(global, XY::new(1.0, 2.0));
    }

    #[test]
    fn test_cs2_to_local() {
        let cs = CoordinateSystem2::<f32>::identity();
        let global = XY::new(1.0, 2.0);
        let local = cs.to_local(global);
        assert_eq!(local, XY::new(1.0, 2.0));
    }

    #[test]
    fn test_cs2_round_trip() {
        let cs = CoordinateSystem2::identity().translated(XY::new(10.0_f32, 20.0));
        let local = XY::new(1.0_f32, 2.0);
        let global = cs.to_global(local);
        let back_to_local = cs.to_local(global);

        assert!((back_to_local.x - local.x).abs() < 1e-6_f32);
        assert!((back_to_local.y - local.y).abs() < 1e-6_f32);
    }

    #[test]
    fn test_cs2_translated() {
        let cs = CoordinateSystem2::identity().translated(XY::new(5.0_f32, 10.0));
        assert_eq!(cs.origin, XY::new(5.0, 10.0));
    }

    #[test]
    fn test_cs2_rotated() {
        let cs = CoordinateSystem2::<f32>::identity().rotated(std::f32::consts::FRAC_PI_2);
        // 旋转 90 度后，X 轴应该指向 Y 方向
        assert!((cs.x_axis.x).abs() < 1e-6);
        assert!((cs.x_axis.y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_cs2_compose() {
        let cs1 = CoordinateSystem2::identity().translated(XY::new(10.0_f32, 0.0));
        let cs2 = CoordinateSystem2::identity().translated(XY::new(0.0_f32, 5.0));
        let composed = cs1.compose(&cs2);

        let point = XY::new(1.0_f32, 1.0);
        let result = composed.to_global(point);

        assert!((result.x - 11.0_f32).abs() < 1e-6_f32);
        assert!((result.y - 6.0_f32).abs() < 1e-6_f32);
    }

    #[test]
    fn test_cs2_inverse() {
        let cs = CoordinateSystem2::identity().translated(XY::new(10.0_f32, 20.0));
        let inv = cs.inverse();

        let point = XY::new(15.0_f32, 25.0);
        let result = inv.to_global(point);

        assert!((result.x - 5.0_f32).abs() < 1e-6_f32);
        assert!((result.y - 5.0_f32).abs() < 1e-6_f32);
    }

    #[test]
    fn test_cs2_transform_vector() {
        let cs = CoordinateSystem2::identity().translated(XY::new(100.0_f32, 100.0));
        let vec = XY::new(1.0_f32, 0.0);
        let transformed = cs.transform_vector(vec);

        // 向量不受平移影响
        assert!((transformed.x - 1.0_f32).abs() < 1e-6_f32);
        assert!((transformed.y - 0.0_f32).abs() < 1e-6_f32);
    }

    // CoordinateSystem (3D) 测试
    #[test]
    fn test_identity() {
        let cs = CoordinateSystem::<f32>::identity();
        assert_eq!(cs.origin, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(cs.x_axis, XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(cs.y_axis, XYZ::new(0.0, 1.0, 0.0));
        assert_eq!(cs.z_axis, XYZ::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_from_origin_and_z() {
        let origin = XYZ::new(0.0_f32, 0.0, 0.0);
        let z_axis = XYZ::new(0.0_f32, 0.0, 1.0);
        let cs = CoordinateSystem::from_origin_and_z(origin, z_axis);

        // 验证 Z 轴
        assert_eq!(cs.z_axis, XYZ::new(0.0, 0.0, 1.0));

        // 验证正交性
        assert!((cs.x_axis.dot(cs.y_axis)).abs() < 1e-6_f32);
        assert!((cs.y_axis.dot(cs.z_axis)).abs() < 1e-6_f32);
        assert!((cs.z_axis.dot(cs.x_axis)).abs() < 1e-6_f32);
    }

    #[test]
    fn test_to_global() {
        let cs = CoordinateSystem::identity();
        let local = XYZ::new(1.0, 2.0, 3.0);
        let global = cs.to_global(local);
        assert_eq!(global, XYZ::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_to_local() {
        let cs = CoordinateSystem::identity();
        let global = XYZ::new(1.0, 2.0, 3.0);
        let local = cs.to_local(global);
        assert_eq!(local, XYZ::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_round_trip() {
        let cs = CoordinateSystem::identity().translated(XYZ::new(10.0_f32, 20.0, 30.0));
        let local = XYZ::new(1.0_f32, 2.0, 3.0);
        let global = cs.to_global(local);
        let back_to_local = cs.to_local(global);

        assert!((back_to_local.x - local.x).abs() < 1e-6_f32);
        assert!((back_to_local.y - local.y).abs() < 1e-6_f32);
        assert!((back_to_local.z - local.z).abs() < 1e-6_f32);
    }

    #[test]
    fn test_compose() {
        let cs1 = CoordinateSystem::identity().translated(XYZ::new(10.0_f32, 0.0, 0.0));
        let cs2 = CoordinateSystem::identity().translated(XYZ::new(0.0_f32, 5.0, 0.0));
        let composed = cs1.compose(&cs2);

        let point = XYZ::new(1.0_f32, 1.0, 1.0);
        let result = composed.to_global(point);

        // 先应用 cs2: (1,1,1) -> (1,6,1)
        // 再应用 cs1: (1,6,1) -> (11,6,1)
        assert!((result.x - 11.0_f32).abs() < 1e-6_f32);
        assert!((result.y - 6.0_f32).abs() < 1e-6_f32);
        assert!((result.z - 1.0_f32).abs() < 1e-6_f32);
    }

    #[test]
    fn test_inverse() {
        let cs = CoordinateSystem::identity().translated(XYZ::new(10.0_f32, 20.0, 30.0));
        let inv = cs.inverse();

        let point = XYZ::new(15.0_f32, 25.0, 35.0);
        let result = inv.to_global(point);

        assert!((result.x - 5.0_f32).abs() < 1e-6_f32);
        assert!((result.y - 5.0_f32).abs() < 1e-6_f32);
        assert!((result.z - 5.0_f32).abs() < 1e-6_f32);
    }

    #[test]
    fn test_inverse_compose() {
        let cs = CoordinateSystem::identity().translated(XYZ::new(10.0_f32, 20.0, 30.0));
        let inv = cs.inverse();
        let identity = cs.compose(&inv);

        let point = XYZ::new(5.0_f32, 6.0, 7.0);
        let result = identity.to_global(point);

        assert!((result.x - point.x).abs() < 1e-5_f32);
        assert!((result.y - point.y).abs() < 1e-5_f32);
        assert!((result.z - point.z).abs() < 1e-5_f32);
    }

    #[test]
    fn test_transform_vector() {
        let cs = CoordinateSystem::identity().translated(XYZ::new(100.0_f32, 100.0, 100.0));
        let vec = XYZ::new(1.0_f32, 0.0, 0.0);
        let transformed = cs.transform_vector(vec);

        // 向量不受平移影响
        assert!((transformed.x - 1.0_f32).abs() < 1e-6_f32);
        assert!((transformed.y - 0.0_f32).abs() < 1e-6_f32);
        assert!((transformed.z - 0.0_f32).abs() < 1e-6_f32);
    }

    #[test]
    fn test_transform_direction() {
        let cs = CoordinateSystem::identity();
        let dir = XYZ::new(2.0_f32, 0.0, 0.0);
        let transformed = cs.transform_direction(dir);

        // 应该归一化
        assert!((transformed.x - 1.0_f32).abs() < 1e-6_f32);
        assert!((transformed.y - 0.0_f32).abs() < 1e-6_f32);
        assert!((transformed.z - 0.0_f32).abs() < 1e-6_f32);
    }
}
