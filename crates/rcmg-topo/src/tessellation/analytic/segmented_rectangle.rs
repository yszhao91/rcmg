//! 分段轴对齐矩形的精确参数边界资格；不近似化真实裁剪、不改变作者环。

/// 必须沿四条边同向恰绕一圈；自交、回退、重复点、斜边和重复绕行均不认证。
/// 这里只证明给定有限UV折线是矩形，后续曲率/误差仍由原curve采样Owner负责。
pub(super) fn ranges(points: &[[f32; 2]]) -> Option<((f32, f32), (f32, f32))> {
    if points.len() < 4 || points.iter().flatten().any(|value| !value.is_finite()) {
        return None;
    }
    let mut minimum = [f32::INFINITY; 2];
    let mut maximum = [f32::NEG_INFINITY; 2];
    for point in points {
        for axis in 0..2 {
            minimum[axis] = minimum[axis].min(point[axis]);
            maximum[axis] = maximum[axis].max(point[axis]);
        }
    }
    if minimum[0] >= maximum[0] || minimum[1] >= maximum[1] {
        return None;
    }
    let classify = |a: [f32; 2], b: [f32; 2]| -> Option<(u8, bool)> {
        if a == b {
            return None;
        }
        if a[1] == b[1] {
            if a[1] == minimum[1] {
                Some((0, b[0] > a[0]))
            } else if a[1] == maximum[1] {
                Some((2, b[0] < a[0]))
            } else {
                None
            }
        } else if a[0] == b[0] {
            if a[0] == maximum[0] {
                Some((1, b[1] > a[1]))
            } else if a[0] == minimum[0] {
                Some((3, b[1] < a[1]))
            } else {
                None
            }
        } else {
            None
        }
    };
    let (first_side, forward) = classify(points[0], points[1])?;
    let mut previous = first_side;
    let mut turns = 0;
    for index in 1..=points.len() {
        let (side, sense) = classify(
            points[index % points.len()],
            points[(index + 1) % points.len()],
        )?;
        if sense != forward {
            return None;
        }
        if side != previous {
            let expected = (previous + if forward { 1 } else { 3 }) % 4;
            if side != expected {
                return None;
            }
            turns += 1;
            previous = side;
        }
    }
    (turns == 4).then_some(((minimum[0], maximum[0]), (minimum[1], maximum[1])))
}

impl crate::TessellatedParameterFace {
    /// 认证所给离散UV域是否为无孔、轴对齐、恰绕一次的严格矩形。
    /// 仅认证这些有限坐标；调用者仍须另证原曲线为对应Line边，不以采样盒证明曲面/裁剪域。
    pub fn exact_axis_aligned_rectangle(&self) -> Option<((f32, f32), (f32, f32))> {
        if self.hole_points().next().is_some() {
            return None;
        }
        ranges(self.outer_points())
    }
}
