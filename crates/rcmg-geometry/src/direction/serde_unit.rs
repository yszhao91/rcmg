//! 原inner字段的serde边界：检查单位不变量，通过者保留原始坐标位模式。
#[derive(serde::Deserialize)]
pub(super) struct Wire<V> {
    pub(super) inner: V,
}
macro_rules! impl_unit_direction_serde {
    ($direction:ident, $coordinate:ident, $($axis:ident),+) => {
        impl<'de, T> serde::Deserialize<'de> for $direction<T>
        where T: rcmg_core::FloatScalar + serde::Deserialize<'de> {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self,D::Error> {
                let raw = <super::serde_unit::Wire<rcmg_core::$coordinate<T>> as serde::Deserialize>::deserialize(deserializer)?;
                let normalized = raw.inner.try_normalize().ok_or_else(||
                    serde::de::Error::custom(concat!(stringify!($direction),"必须是有限非零单位方向")))?;
                // 无量纲每分量容差，直接使用原标量精度；不重写历史/协议里的合法单位数据。
                let tolerance = T::EPSILON * T::from_f32(32.);
                if [$((raw.inner.$axis-normalized.$axis).abs() > tolerance),+].contains(&true) {
                    return Err(serde::de::Error::custom(concat!(stringify!($direction),"不是单位方向")));
                }
                Ok(Self{inner:raw.inner})
            }
        }
    };
}
