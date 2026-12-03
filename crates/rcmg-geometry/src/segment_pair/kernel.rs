//! 端点截断后重新求另一参数的单一执行体。

use rcmg_core::{FloatScalar, XYZ};

use super::SegmentClosestPair;

/// 计算两条闭线段的近似最近点对，无分配、迭代、文档状态或单位猜测。
///
/// 支持 `f32/f64` 与精确零长度线段。共同尺度归一后计算，非零短线不按固定
/// 长度 epsilon 折叠。输入须有限，差向量、归一比例和返回距离须在对应标量
/// 的可表示域内；极端动态范围、近乎平行及非法输入不提供精度或有限输出保证。
/// 原兼容入口遵守此合同；可靠消费者用 checked 入口取得显式错误及区间。
///
/// 该核采用受约束二次距离的端点重求；不把两条无限线的参数分别 clamp。
/// 平行或重叠时可返回任意一组最近点，不保证交换或反向后的非唯一参数相同。
#[inline]
pub fn closest_segment_pair<T: FloatScalar>(
    first_start: XYZ<T>,
    first_end: XYZ<T>,
    second_start: XYZ<T>,
    second_end: XYZ<T>,
) -> SegmentClosestPair<T> {
    let first = first_end - first_start;
    let second = second_end - second_start;
    let offset = first_start - second_start;
    let scale = magnitude(first)
        .max(magnitude(second))
        .max(magnitude(offset));
    let [s, t] = if scale == T::ZERO {
        [T::ZERO, T::ZERO]
    } else {
        parameters(first / scale, second / scale, offset / scale)
    };
    // 采用凸组合，避免 start + (end-start)*t 的多一次大偏移相消。
    let points = [
        first_start * (T::ONE - s) + first_end * s,
        second_start * (T::ONE - t) + second_end * t,
    ];
    let delta = points[0] - points[1];
    SegmentClosestPair {
        parameters: [s, t],
        points,
        squared_distance: delta.dot(delta),
    }
}

fn parameters<T: FloatScalar>(first: XYZ<T>, second: XYZ<T>, offset: XYZ<T>) -> [T; 2] {
    let a = first.dot(first);
    let e = second.dot(second);
    let f = second.dot(offset);
    if a == T::ZERO && e == T::ZERO {
        return [T::ZERO, T::ZERO];
    }
    if a == T::ZERO {
        return [T::ZERO, unit(f / e)];
    }
    let c = first.dot(offset);
    if e == T::ZERO {
        return [unit((T::ZERO - c) / a), T::ZERO];
    }
    let b = first.dot(second);
    // |u×v|² 避免 a*e-b*b 的近乎平行相消；checked 仍需验证精度。
    let cross = first.cross(second);
    let denominator = cross.dot(cross);
    let mut s = if denominator > T::ZERO {
        unit((T::ZERO - offset.cross(second).dot(cross)) / denominator)
    } else {
        T::ZERO
    };
    let mut t = (b * s + f) / e;
    if t < T::ZERO {
        t = T::ZERO;
        s = unit((T::ZERO - c) / a);
    } else if t > T::ONE {
        t = T::ONE;
        s = unit((b - c) / a);
    }
    [s, t]
}

fn unit<T: FloatScalar>(value: T) -> T {
    value.max(T::ZERO).min(T::ONE)
}

fn magnitude<T: FloatScalar>(value: XYZ<T>) -> T {
    value.x.abs().max(value.y.abs()).max(value.z.abs())
}
