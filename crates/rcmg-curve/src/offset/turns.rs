//! 已验证折线样本的转角加权位移；不是连续曲率或净轮廓偏移。
use super::{OffsetDirection, OffsetError, evaluate};
use crate::PolylinePath;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ, reduction::norm};

/// 按原顶点的转角量加权位移，保留原序号/重复闭合端点，不修改Path作者。
///
/// 位移距离为base_distance*(1+turn_gain*||出段单位切向-入段单位切向||)。
/// 距离/坐标同单位（Xor为m），turn_gain与参考方向无量纲；这不是弧长曲率。
/// Path显式重复首点才闭合；开端/末端使用单侧切向、转角量为0。
/// 非零位移处的自返尖点/未定义法向明确拒绝；零位移保原值，不自动闭合/净化自交。
/// 输入/Path容量沿原准备合同；本调用输出按max_output_points累计限制。O(n)，只有输出分配。
pub fn displace_polyline_turns<T: FloatScalar>(
    path: &PolylinePath<'_, T>,
    base_distance: T,
    turn_gain: T,
    direction: OffsetDirection<T>,
    max_output_points: usize,
    mut control: impl FnMut(usize) -> bool,
) -> Result<Vec<XYZ<T>>, OffsetError> {
    use OffsetError as Error;
    if !crate::scalar::is_finite(base_distance) || !crate::scalar::is_finite(turn_gain) {
        return Err(Error::InvalidOptions);
    }
    let points = path.points_m();
    if points.len() > max_output_points {
        return Err(Error::PointBudget);
    }
    if !control(0) {
        return Err(Error::Cancelled);
    }
    let direction = evaluate::prepare_direction(direction)?;
    let closed = points.len() > 2 && points.first() == points.last();
    let unique = if closed {
        points.len() - 1
    } else {
        points.len()
    };
    let mut result = Vec::new();
    result
        .try_reserve_exact(points.len())
        .map_err(|_| Error::Allocation)?;
    for (i, &point) in points.iter().enumerate() {
        if !control(i + 1) {
            return Err(Error::Cancelled);
        }
        let current = if closed { i % unique } else { i };
        let (incoming, outgoing) = if !closed && current == 0 {
            let tangent = evaluate::unit(points[1] - points[0])?;
            (tangent, tangent)
        } else if !closed && current == unique - 1 {
            let tangent = evaluate::unit(points[current] - points[current - 1])?;
            (tangent, tangent)
        } else {
            let previous = if current == 0 {
                unique - 1
            } else {
                current - 1
            };
            let next = (current + 1) % unique;
            (
                evaluate::unit(points[current] - points[previous])?,
                evaluate::unit(points[next] - points[current])?,
            )
        };
        let delta = outgoing - incoming;
        let turn = norm([delta.x, delta.y, delta.z].into_iter());
        let distance = base_distance * (T::ONE + turn_gain * turn);
        if !crate::scalar::is_finite(distance) {
            return Err(Error::NumericRange);
        }
        if distance == T::ZERO {
            result.push(point);
            continue;
        }
        let tangent = evaluate::unit(incoming + outgoing)?;
        let normal = evaluate::normal_from_unit_tangent(direction, tangent)?;
        let shift = normal * distance;
        let moved = XYZ::new(
            if shift.x == T::ZERO {
                point.x
            } else {
                point.x + shift.x
            },
            if shift.y == T::ZERO {
                point.y
            } else {
                point.y + shift.y
            },
            if shift.z == T::ZERO {
                point.z
            } else {
                point.z + shift.z
            },
        );
        if !evaluate::finite_point(moved) {
            return Err(Error::NumericRange);
        }
        if moved == point {
            return Err(Error::NumericResolution);
        }
        result.push(moved);
    }
    Ok(result)
}
