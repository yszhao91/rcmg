//! 凸多边形严格正面积交集的顶点，可供仿射场极值、投影范围等计算。
use crate::certified_predicates::paired_orientations;
use crate::{PredicateError, PredicateSign, orient2d_sign};
use alloc::{vec, vec::Vec};

/// 输入或输出的几何资格诊断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvexClipError {
    /// 顶点太少、重复、共线或没有按凸边界绕行。
    InvalidPolygon,
    /// 有限性或算术域超出方向谓词的合同。
    Predicate(PredicateError),
    /// 严格交点不能表示为彼此可区分的有限 binary64 顶点。
    UnrepresentableIntersection,
}

impl From<PredicateError> for ConvexClipError {
    fn from(value: PredicateError) -> Self {
        Self::Predicate(value)
    }
}

type Point = [f64; 2];

/// 轴对齐盒相对于凸边界的宽相结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvexBoxClass {
    /// 盒的开内部与多边形分离。
    Outside,
    /// 整个闭盒在多边形内。
    Inside,
    /// 边缘候选，交集应继续裁剪。
    Candidate,
}

/// 批量查询同一凸边界时只校验一次其严格凸性，顶点由调用者持有。
pub struct ConvexClipRegion<'a> {
    points: &'a [Point],
    inside: PredicateSign,
}

impl<'a> ConvexClipRegion<'a> {
    /// 借用沿凸边界排列、无重复首点的顶点；支持两个绕向。
    pub fn new(points: &'a [Point]) -> Result<Self, ConvexClipError> {
        Ok(Self {
            points,
            inside: winding(points)?,
        })
    }

    /// 沿用已校验边界求与另一个严格凸多边形的交集；返回合同见独立裁剪入口。
    pub fn intersection_vertices(&self, subject: &[Point]) -> Result<Vec<Point>, ConvexClipError> {
        intersect(subject, winding(subject)?, self.points, self.inside)
    }

    /// 只检查每条边上矩形的两个支撑角，线性于边数。盒须有限、具有正面积。
    pub fn classify_box(&self, low: Point, high: Point) -> Result<ConvexBoxClass, ConvexClipError> {
        if !(0..2).all(|i| low[i].is_finite() && high[i].is_finite() && low[i] < high[i]) {
            return Err(ConvexClipError::InvalidPolygon);
        }
        let mut full = true;
        for (a, b) in edges(self.points) {
            let ccw = self.inside == PredicateSign::Positive;
            let increasing = [(a[1] >= b[1]) == ccw, (b[0] >= a[0]) == ccw];
            let far = core::array::from_fn(|i| if increasing[i] { high[i] } else { low[i] });
            if orient2d_sign(a, b, far)?.sign != self.inside {
                return Ok(ConvexBoxClass::Outside);
            }
            if full {
                let near = core::array::from_fn(|i| if increasing[i] { low[i] } else { high[i] });
                full = !opposite(orient2d_sign(a, b, near)?.sign, self.inside);
            }
        }
        Ok(if full {
            ConvexBoxClass::Inside
        } else {
            ConvexBoxClass::Candidate
        })
    }
}

/// 输入为沿边界排列、不重复首点的两个严格凸多边形，可顺时针或逆时针。
/// 返回无序的交集顶点；仅共点、共边或分离时为空。交点坐标为 f64 近似，
/// 正面积资格由原输入的认证方向判定。不得将输出顺序用作有向环或拓扑谱系。
/// 工作量 O(n² + m² + nm)，不构造 n×m 表；退化和动态范围错误显式返回。
pub fn convex_intersection_vertices(
    first: &[Point],
    second: &[Point],
) -> Result<Vec<Point>, ConvexClipError> {
    ConvexClipRegion::new(second)?.intersection_vertices(first)
}

fn intersect(
    first: &[Point],
    first_inside: PredicateSign,
    second: &[Point],
    second_inside: PredicateSign,
) -> Result<Vec<Point>, ConvexClipError> {
    let mut result = Vec::new();
    if !collect_contained(first, first_inside, second, &mut result)?
        || !collect_contained(second, second_inside, first, &mut result)?
    {
        return Ok(Vec::new());
    }
    for (p, q) in edges(first) {
        for (a, b) in edges(second) {
            if !opposite(orient2d_sign(a, b, p)?.sign, orient2d_sign(a, b, q)?.sign)
                || !opposite(orient2d_sign(p, q, a)?.sign, orient2d_sign(p, q, b)?.sign)
            {
                continue;
            }
            let [sp, sq] = paired_orientations(a, b, p, q)?;
            // 从较近端点插值，避免先求接近 1 的参数，再用其补数定位。
            let (start, end, near, far) = if sp.estimate.abs() <= sq.estimate.abs() {
                (p, q, sp.estimate.abs(), sq.estimate.abs())
            } else {
                (q, p, sq.estimate.abs(), sp.estimate.abs())
            };
            let weight = near / (near + far);
            let point = core::array::from_fn(|i| start[i] + (end[i] - start[i]) * weight);
            if point.iter().any(|x: &f64| !x.is_finite())
                || [p, q, a, b].contains(&point)
                || result.contains(&point)
            {
                return Err(ConvexClipError::UnrepresentableIntersection);
            }
            result.push(point);
        }
    }
    // 已由原顶点确认开内部相交；舍入后的结果也必须仍能张成二维。
    if result.len() >= 3 {
        for &point in &result[2..] {
            if orient2d_sign(result[0], result[1], point)?.sign != PredicateSign::Zero {
                return Ok(result);
            }
        }
    }
    Err(ConvexClipError::UnrepresentableIntersection)
}

fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

fn opposite(a: PredicateSign, b: PredicateSign) -> bool {
    a != PredicateSign::Zero && b != PredicateSign::Zero && a != b
}

fn winding(points: &[Point]) -> Result<PredicateSign, ConvexClipError> {
    if points.len() < 3 {
        return Err(ConvexClipError::InvalidPolygon);
    }
    let inside = orient2d_sign(points[0], points[1], points[2])?.sign;
    if inside == PredicateSign::Zero {
        return Err(ConvexClipError::InvalidPolygon);
    }
    for (i, (a, b)) in edges(points).enumerate() {
        for (j, &point) in points.iter().enumerate() {
            if j != i && j != (i + 1) % points.len() && orient2d_sign(a, b, point)?.sign != inside {
                return Err(ConvexClipError::InvalidPolygon);
            }
        }
    }
    Ok(inside)
}

fn collect_contained(
    boundary: &[Point],
    inside: PredicateSign,
    other: &[Point],
    result: &mut Vec<Point>,
) -> Result<bool, ConvexClipError> {
    let mut contained = vec![true; other.len()];
    for (a, b) in edges(boundary) {
        let mut strictly_inside = false;
        for (i, &point) in other.iter().enumerate() {
            let side = orient2d_sign(a, b, point)?.sign;
            strictly_inside |= side == inside;
            contained[i] &= side == inside || side == PredicateSign::Zero;
        }
        if !strictly_inside {
            return Ok(false);
        }
    }
    for (&point, keep) in other.iter().zip(contained) {
        if keep && !result.contains(&point) {
            result.push(point);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
