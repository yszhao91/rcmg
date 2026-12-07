//! 依指定旋向选择最近射线；改编自iOverlay NearestVector的半平面/叉积增量选择。
//! 上游88895f195236a07a501cc6ef0e5abf67e4dc6c7d，core/nearest_vector.rs。
//! Copyright (c) 2023 iShape-Rust，采用MIT；原许可见本包licenses/iOverlay-MIT.txt。
//! 本适配复用RCMG认证方向谓词，保原f64点而非整数化；补零角和同方向稳定语义。
use crate::{PredicateError, PredicateSign, orient2d_sign};
use rcmg_core::XY;

/// 角方向查询不能完成；错误不会被当作相等方向或未命中。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngularQueryError {
    /// 原点/参考/候选非有限，或射线端点等于原点。
    InvalidRay,
    /// 原认证方向谓词未取得数值资格。
    Predicate(PredicateError),
}
impl core::fmt::Display for AngularQueryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidRay => f.write_str("角方向查询包含非有限点或零方向"),
            Self::Predicate(error) => write!(f, "角方向查询无法认证：{error}"),
        }
    }
}
#[cfg(feature = "std")]
impl std::error::Error for AngularQueryError {}

/// 固定原点/参考射线后，按顺/逆时针角距选择最近候选；不计算atan2或归一化。
/// 坐标沿同一笛卡尔系、Xor用m，角比较无量纲。I由调用方提供，不解释作者/场景身份。
/// 不分配、不克隆payload；等角保持先到的I。无合法初值时不能构造假成功状态。
pub struct AngularNearest2<I> {
    origin: XY<f64>,
    reference: XY<f64>,
    best: XY<f64>,
    best_id: I,
    half: u8,
    clockwise: bool,
}
impl<I> AngularNearest2<I> {
    /// 三条点定义非零射线，参数为原点、参考端点、首候选端点、调用方ID及旋向。
    pub fn new(
        origin: XY<f64>,
        reference: XY<f64>,
        first: XY<f64>,
        id: I,
        clockwise: bool,
    ) -> Result<Self, AngularQueryError> {
        valid(origin, reference)?;
        valid(origin, first)?;
        let half = sector(origin, reference, first, clockwise)?;
        Ok(Self {
            origin,
            reference,
            best: first,
            best_id: id,
            half,
            clockwise,
        })
    }
    /// 加入同一快照的候选。失败保留已有最佳射线和ID；等角不按长度/ID重新排序。
    pub fn consider(&mut self, point: XY<f64>, id: I) -> Result<(), AngularQueryError> {
        valid(self.origin, point)?;
        let half = sector(self.origin, self.reference, point, self.clockwise)?;
        let replace = if half != self.half {
            half < self.half
        } else {
            let turn = orientation(self.origin, self.best, point)?;
            if self.clockwise {
                turn == PredicateSign::Positive
            } else {
                turn == PredicateSign::Negative
            }
        };
        if replace {
            self.best = point;
            self.best_id = id;
            self.half = half;
        }
        Ok(())
    }
    /// 借用当前最佳ID；寿命绑定查询状态。
    pub fn best_id(&self) -> &I {
        &self.best_id
    }
    /// 消费查询并移交原调用方ID，不创建另一份永久身份。
    pub fn into_best(self) -> I {
        self.best_id
    }
}
fn valid(origin: XY<f64>, point: XY<f64>) -> Result<(), AngularQueryError> {
    if [origin.x, origin.y, point.x, point.y]
        .into_iter()
        .any(|v| !v.is_finite())
        || origin == point
    {
        Err(AngularQueryError::InvalidRay)
    } else {
        Ok(())
    }
}
fn orientation(o: XY<f64>, a: XY<f64>, b: XY<f64>) -> Result<PredicateSign, AngularQueryError> {
    orient2d_sign([o.x, o.y], [a.x, a.y], [b.x, b.y])
        .map(|r| r.sign)
        .map_err(AngularQueryError::Predicate)
}
fn sector(o: XY<f64>, a: XY<f64>, p: XY<f64>, clockwise: bool) -> Result<u8, AngularQueryError> {
    let side = orientation(o, a, p)?;
    if side == PredicateSign::Zero {
        // 真共线时仅比较一个非零坐标的方向，不用会溢出的点积或舍入后的角。
        let same = if a.x != o.x {
            (a.x > o.x) == (p.x > o.x)
        } else {
            (a.y > o.y) == (p.y > o.y)
        };
        return Ok(u8::from(!same));
    }
    Ok(u8::from(if clockwise {
        side != PredicateSign::Negative
    } else {
        side != PredicateSign::Positive
    }))
}
