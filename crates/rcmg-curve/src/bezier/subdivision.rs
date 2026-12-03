//! 调用者提供工作区与插值策略的唯一控制多边形分割遍历。

/// 分割工作区的结构前置错误；任何错误返回前均不修改输出或scratch。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BezierSplitError {
    /// 控制多边形为空。
    EmptyControlPolygon,
    /// 左/右输出必须与输入等长，scratch至少同长。
    WorkspaceSize,
}

/// 按同一De Casteljau遍历分割控制多边形，不分配、不拥有几何或参数政策。
///
/// 调用者提供同一参数的插值算子，负责有限值/数值域与工作量预算。
/// 两端输入原值原样保留；只写scratch前n项，其尾部保持。
/// Result只报告先验slice错误；算子panic/进程终止不在错误原子合同内。
pub fn split_control_polygon_into<P: Copy>(
    points: &[P],
    left: &mut [P],
    right: &mut [P],
    scratch: &mut [P],
    interpolate: impl Fn(P, P) -> P,
) -> Result<(), BezierSplitError> {
    let count = points.len();
    if count == 0 {
        return Err(BezierSplitError::EmptyControlPolygon);
    }
    if left.len() != count || right.len() != count || scratch.len() < count {
        return Err(BezierSplitError::WorkspaceSize);
    }
    scratch[..count].copy_from_slice(points);
    left[0] = points[0];
    right[count - 1] = points[count - 1];
    for level in 1..count {
        for index in 0..count - level {
            scratch[index] = interpolate(scratch[index], scratch[index + 1]);
        }
        left[level] = scratch[0];
        right[count - 1 - level] = scratch[count - 1 - level];
    }
    Ok(())
}

pub(super) fn fixed_split<P: Copy, const N: usize>(
    points: [P; N],
    interpolate: impl Fn(P, P) -> P,
) -> ([P; N], [P; N]) {
    let mut left = points;
    let mut right = points;
    let mut scratch = points;
    split_control_polygon_into(&points, &mut left, &mut right, &mut scratch, interpolate)
        .expect("内置固定次数分割的slice长度一致且非空");
    (left, right)
}

#[cfg(test)]
mod tests;
