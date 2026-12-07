//! 曲线参数与RCMG求值统一校验；不将任意参数默默夹成合法值。
use crate::scalar::is_finite;
use alloc::{format, string::String, vec::Vec};
use rcmg_core::{FloatScalar, XYZ};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// 控制数组：Linear为起终点；Bezier为四控制点；Hermite为起点/起切线/终点/终切线；
/// CatmullRomUniform为前邻点/起点/终点/后邻点，采样区间是中间两点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum CurveKind {
    /// 两个控制点之间的线性段。
    Linear,
    /// 四个控制点定义的三次Bezier段。
    CubicBezier,
    /// 起点、起切线、终点、终切线定义的三次Hermite段。
    CubicHermite,
    /// 四邻点中间两点间的均匀Catmull–Rom段。
    CatmullRomUniform,
}

/// 已验证的只读曲线段；复用同一实例无需反复分配控制数组。
#[derive(Debug, Clone)]
pub struct CurveSegment<T: FloatScalar = f32> {
    kind: CurveKind,
    controls: [XYZ<T>; 4],
}

impl<T: FloatScalar> CurveSegment<T> {
    /// 严格检查控制点数量和有限坐标。零长度曲线合法，非有限结果仍报错。
    pub fn new(kind: CurveKind, controls: &[XYZ<T>]) -> Result<Self, String> {
        let required = if kind == CurveKind::Linear { 2 } else { 4 };
        if controls.len() != required || controls.iter().any(|p| !finite(*p)) {
            return Err(format!("曲线必须有{required}个有限三维控制向量"));
        }
        let mut stored = [XYZ::<T>::ZERO; 4];
        stored[..required].copy_from_slice(controls);
        Ok(Self {
            kind,
            controls: stored,
        })
    }

    /// t必须在`[0,1]`；参数采样不是等弧长、等速运动或避障路径。
    /// 均匀Catmull–Rom允许过冲/自交，不能宣称具有向心参数化保证。
    pub fn evaluate(&self, t: T) -> Result<XYZ<T>, String> {
        if !is_finite(t) || !(T::ZERO..=T::ONE).contains(&t) {
            return Err("曲线参数必须是[0,1]内有限数".into());
        }
        let [p0, p1, p2, p3] = self.controls;
        // 端点直接取权威控制值，避免多项式消减导致端点漂移。
        let point = if t == T::ZERO {
            if self.kind == CurveKind::CatmullRomUniform {
                p1
            } else {
                p0
            }
        } else if t == T::ONE {
            match self.kind {
                CurveKind::Linear => p1,
                CurveKind::CubicBezier => p3,
                CurveKind::CubicHermite | CurveKind::CatmullRomUniform => p2,
            }
        } else {
            match self.kind {
                CurveKind::Linear => crate::interpolation::linear(p0, p1, t),
                CurveKind::CubicBezier => crate::interpolation::bezier_cubic(p0, p1, p2, p3, t),
                CurveKind::CubicHermite => crate::interpolation::hermite(p0, p1, p2, p3, t),
                CurveKind::CatmullRomUniform => {
                    crate::interpolation::catmull_rom(p0, p1, p2, p3, t)
                }
            }
        };
        if !finite(point) {
            return Err(format!(
                "曲线求值超出{}有限范围",
                core::any::type_name::<T>()
            ));
        }
        Ok(point)
    }

    /// 按调用方明确参数顺序批量求值；先验证全数组，失败不返回部分结果。
    pub fn sample(&self, parameters: &[T]) -> Result<Vec<XYZ<T>>, String> {
        if parameters.is_empty() || parameters.len() > 1_048_576 {
            return Err("曲线采样数量必须是1..=1048576".into());
        }
        parameters.iter().map(|t| self.evaluate(*t)).collect()
    }
}

fn finite<T: FloatScalar>(v: XYZ<T>) -> bool {
    is_finite(v.x) && is_finite(v.y) && is_finite(v.z)
}

#[cfg(test)]
mod tests;
