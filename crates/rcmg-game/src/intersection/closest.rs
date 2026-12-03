//! 线段之间的最近点查询。

use crate::Vec3;

/// 线段-线段最近点
///
/// 计算两条线段之间的最近点对
///
/// # 返回
///
/// (点1在线段1上, 点2在线段2上, 距离)
pub fn segment_segment_closest_points(a0: Vec3, a1: Vec3, b0: Vec3, b1: Vec3) -> (Vec3, Vec3, f32) {
    let d1 = a1 - a0;
    let d2 = b1 - b0;
    let r = a0 - b0;

    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);

    let mut s;
    let mut t;

    if a <= 1e-8 && e <= 1e-8 {
        s = 0.0;
        t = 0.0;
    } else if a <= 1e-8 {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= 1e-8 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;

            if denom != 0.0 {
                s = ((b * f - c * e) / denom).clamp(0.0, 1.0);
            } else {
                s = 0.0;
            }

            t = (b * s + f) / e;

            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
        }
    }

    let p1 = a0 + d1 * s;
    let p2 = b0 + d2 * t;
    let dist = (p1 - p2).length();

    (p1, p2, dist)
}
