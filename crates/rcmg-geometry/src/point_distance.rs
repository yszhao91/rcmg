//! 有限f32坐标点距与长度阈值的保守关系；复用唯一Interval64算术。
use core::fmt;
use rcmg_core::XYZ;
use rcmg_scalar::Interval64;

/// 闭球距离资格；不确定不能当作相等或准入成功。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointDistanceRelation {
    /// 平方距离上界不超过阈值平方下界。
    Within,
    /// 平方距离下界严格大于阈值平方上界。
    Outside,
    /// 两个保守区间重叠，当前算术不能签发前两种关系。
    Uncertain,
}

/// 点距资格无法接受输入或数值表示。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointDistanceError {
    /// 坐标不是有限f32。
    NonFiniteInput,
    /// 长度阈值不是有限非负f32。
    InvalidLimit,
    /// 区间结果不可表示，明确拒绝而非放宽阈值。
    NumericRange,
}

impl fmt::Display for PointDistanceError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::NonFiniteInput => "点距坐标必须是有限f32",
            Self::InvalidLimit => "点距长度阈值必须有限且非负",
            Self::NumericRange => "点距保守区间不可表示",
        })
    }
}

/// 比较两个实际存储f32点的欧氏距离与绝对长度阈值，无平方根/堆分配。
///
/// 各坐标先精确扩宽为f64，再由原Interval64减、平方、加向外包围；不先做f32差。
/// 有限f32非零坐标差至少2^-149，差的平方至多约2^258，处于f64正常数域。
/// 这只约束所给浮点点，不认证曲线求值相对真实曲线的误差、参数或拓扑相交。
/// 等于阈值附近可返回Uncertain；不另加绝对epsilon或放宽单位。
pub fn classify_point_distance_f32(
    first: XYZ<f32>,
    second: XYZ<f32>,
    limit: f32,
) -> Result<PointDistanceRelation, PointDistanceError> {
    if !limit.is_finite() || limit < 0.0 {
        return Err(PointDistanceError::InvalidLimit);
    }
    let a = [first.x, first.y, first.z];
    let b = [second.x, second.y, second.z];
    if a.into_iter().chain(b).any(|value| !value.is_finite()) {
        return Err(PointDistanceError::NonFiniteInput);
    }
    if a == b {
        return Ok(PointDistanceRelation::Within);
    }
    if limit == 0.0 {
        return Ok(PointDistanceRelation::Outside);
    }
    let mut squared: Option<Interval64> = None;
    for (x, y) in a.into_iter().zip(b) {
        if x == y {
            continue;
        }
        let delta = point(f64::from(x)) - point(f64::from(y));
        let term = delta.square();
        squared = Some(squared.map(|sum| sum + term).unwrap_or(term));
    }
    let distance = squared.expect("不同有限点至少有一个非零坐标差");
    classify_squared(distance, limit)
}

fn classify_squared(
    distance: Interval64,
    limit: f32,
) -> Result<PointDistanceRelation, PointDistanceError> {
    let threshold = point(f64::from(limit)).square();
    if [
        distance.lower(),
        distance.upper(),
        threshold.lower(),
        threshold.upper(),
    ]
    .into_iter()
    .any(|value| !value.is_finite())
    {
        return Err(PointDistanceError::NumericRange);
    }
    Ok(if distance.upper() <= threshold.lower() {
        PointDistanceRelation::Within
    } else if distance.lower() > threshold.upper() {
        PointDistanceRelation::Outside
    } else {
        PointDistanceRelation::Uncertain
    })
}

fn point(value: f64) -> Interval64 {
    Interval64::point(value).expect("已验证有限f32精确扩宽")
}

/// 比较数学点的保守三坐标区间与实际f32存储点；区间不确定不能授权写入。
/// 仅点距资格，不证明曲线相交、身份或参数唯一性；阈值仍是原绝对长度单位。
pub fn classify_interval_point_distance(
    first: [Interval64; 3],
    second: XYZ<f32>,
    limit: f32,
) -> Result<PointDistanceRelation, PointDistanceError> {
    if !limit.is_finite() || limit < 0. {
        return Err(PointDistanceError::InvalidLimit);
    }
    let actual = [second.x, second.y, second.z];
    if actual.iter().any(|x| !x.is_finite()) {
        return Err(PointDistanceError::NonFiniteInput);
    }
    finite_intervals(first)?;
    if first
        .iter()
        .zip(actual)
        .all(|(x, y)| x.lower() == f64::from(y) && x.upper() == f64::from(y))
    {
        return Ok(PointDistanceRelation::Within);
    }
    let terms =
        core::array::from_fn::<_, 3, _>(|i| (first[i] - point(f64::from(actual[i]))).square());
    classify_squared(terms[0] + terms[1] + terms[2], limit)
}

/// 原Line表达式start+(end-start)*t的数学区间，不先以f32计算差。
pub fn line_point_interval_f32(
    start: XYZ<f32>,
    end: XYZ<f32>,
    parameter: Interval64,
) -> Result<[Interval64; 3], PointDistanceError> {
    finite_intervals([parameter])?;
    let a = [start.x, start.y, start.z];
    let b = [end.x, end.y, end.z];
    if a.into_iter().chain(b).any(|x| !x.is_finite()) {
        return Err(PointDistanceError::NonFiniteInput);
    }
    // 精确端点身份保旧，并避免无意义的相消使零容差端点失去证书。
    if parameter.lower() == parameter.upper() {
        if parameter.lower() == 0. {
            return Ok(a.map(|x| point(f64::from(x))));
        }
        if parameter.lower() == 1. {
            return Ok(b.map(|x| point(f64::from(x))));
        }
    }
    let result = core::array::from_fn(|i| {
        let x = point(f64::from(a[i]));
        x + (point(f64::from(b[i])) - x) * parameter
    });
    finite_intervals(result)?;
    Ok(result)
}

/// 原Plane表达式`origin+u*uv[0]+v*uv[1]`的数学区间；不提供几何相交资格。
pub fn plane_point_interval_f32(
    origin: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
    uv: [Interval64; 2],
) -> Result<[Interval64; 3], PointDistanceError> {
    finite_intervals(uv)?;
    let o = [origin.x, origin.y, origin.z];
    let a = [u.x, u.y, u.z];
    let b = [v.x, v.y, v.z];
    if o.into_iter().chain(a).chain(b).any(|x| !x.is_finite()) {
        return Err(PointDistanceError::NonFiniteInput);
    }
    let result = core::array::from_fn(|i| {
        point(f64::from(o[i])) + point(f64::from(a[i])) * uv[0] + point(f64::from(b[i])) * uv[1]
    });
    finite_intervals(result)?;
    Ok(result)
}

fn finite_intervals<const N: usize>(values: [Interval64; N]) -> Result<(), PointDistanceError> {
    if values
        .iter()
        .any(|v| !v.lower().is_finite() || !v.upper().is_finite())
    {
        Err(PointDistanceError::NumericRange)
    } else {
        Ok(())
    }
}
