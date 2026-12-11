//! 借用采样点行与位移场；保持原标量/行结构，不声称参数曲面等距偏移。
use alloc::vec::Vec;
use core::{cmp::Ordering, fmt};
use rcmg_core::{FloatScalar, XYZ};

/// 采样点位移的形状、数值或资源错误；失败不返回部分点网格。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleDisplacementError {
    /// 行数不同为None，某行点数不同为该行下标；绝不zip截断。
    ShapeMismatch {
        /// 具体错位行；外层行数不同时为None。
        row: Option<usize>,
    },
    /// 原点或位移不是有限原标量。
    InvalidSample {
        /// 原输入行。
        row: usize,
        /// 原输入列。
        column: usize,
    },
    /// 两个有限值相加超出原标量范围。
    NumericRange {
        /// 原输入行。
        row: usize,
        /// 原输入列。
        column: usize,
    },
    /// 非零位移在原坐标处被完全舍入为无变化。
    NumericResolution {
        /// 原输入行。
        row: usize,
        /// 原输入列。
        column: usize,
    },
    /// 行记录与样本记录的全局总预算不足或计数溢出。
    RecordBudget,
    /// 调用方取消。
    Cancelled,
    /// 输出分配失败。
    Allocation,
}
impl fmt::Display for SampleDisplacementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShapeMismatch { row } => write!(f, "采样点与位移场形状不同：行{row:?}"),
            Self::InvalidSample { row, column } => {
                write!(f, "采样点或位移非有限：({row},{column})")
            }
            Self::NumericRange { row, column } => {
                write!(f, "采样位移超出原标量范围：({row},{column})")
            }
            Self::NumericResolution { row, column } => {
                write!(f, "原标量不能表示所请求的采样位移：({row},{column})")
            }
            Self::RecordBudget => f.write_str("采样位移记录总预算不足"),
            Self::Cancelled => f.write_str("采样位移已取消"),
            Self::Allocation => f.write_str("采样位移输出分配失败"),
        }
    }
}
impl core::error::Error for SampleDisplacementError {}

/// 按逐点位移场移动采样点；点与位移均为同一坐标系/长度单位（Xor为m）。
///
/// 行数及每行点数必须相同；行可以不等长，空行/空集合法。不修改输入。
/// 返回原行/点顺序的Vec，不发明另一参数曲面、法向、权重或网格作者类型。
/// 位移向量自带长度，不被当作单位法向；调用者需要法向位移时显式准备normal*distance。
/// max_records累计行记录和点记录，包含空行；不是字节/毫秒或峰值内存上限。
/// control接收单调累计已处理记录数，false取消；分配前校验全部形状/预算，校验与计算均可取消。
/// 逐分量零位移保持原值位模式；非零位移完全被舍入掉会拒绝，不提供全误差证书。
/// 本操作只移动点，不修改面/邻接、不保证等距曲面或合法实体壳。
pub fn displace_sample_rows<T: FloatScalar>(
    positions: &[Vec<XYZ<T>>],
    displacements: &[Vec<XYZ<T>>],
    max_records: usize,
    mut control: impl FnMut(usize) -> bool,
) -> Result<Vec<Vec<XYZ<T>>>, SampleDisplacementError> {
    use SampleDisplacementError as Error;
    if positions.len() != displacements.len() {
        return Err(Error::ShapeMismatch { row: None });
    }
    let mut work = 0usize;
    if !control(work) {
        return Err(Error::Cancelled);
    }
    let mut records = positions.len();
    if records > max_records {
        return Err(Error::RecordBudget);
    }
    for (row, (points, deltas)) in positions.iter().zip(displacements).enumerate() {
        if points.len() != deltas.len() {
            return Err(Error::ShapeMismatch { row: Some(row) });
        }
        records = records
            .checked_add(points.len())
            .ok_or(Error::RecordBudget)?;
        if records > max_records {
            return Err(Error::RecordBudget);
        }
        work += 1;
        if !control(work) {
            return Err(Error::Cancelled);
        }
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(positions.len())
        .map_err(|_| Error::Allocation)?;
    for (row, (points, deltas)) in positions.iter().zip(displacements).enumerate() {
        let mut moved = Vec::new();
        moved
            .try_reserve_exact(points.len())
            .map_err(|_| Error::Allocation)?;
        for (column, (&point, &delta)) in points.iter().zip(deltas).enumerate() {
            work += 1;
            if !control(work) {
                return Err(Error::Cancelled);
            }
            if !finite(point) || !finite(delta) {
                return Err(Error::InvalidSample { row, column });
            }
            let shifted = [(point.x, delta.x), (point.y, delta.y), (point.z, delta.z)]
                .map(|(p, d)| if d == T::ZERO { p } else { p + d });
            let value = XYZ::new(shifted[0], shifted[1], shifted[2]);
            if !finite(value) {
                return Err(Error::NumericRange { row, column });
            }
            if [
                (point.x, delta.x, value.x),
                (point.y, delta.y, value.y),
                (point.z, delta.z, value.z),
            ]
            .into_iter()
            .any(|(p, d, v)| d != T::ZERO && v == p)
            {
                return Err(Error::NumericResolution { row, column });
            }
            moved.push(value);
        }
        output.push(moved);
    }
    Ok(output)
}
fn finite<T: FloatScalar>(p: XYZ<T>) -> bool {
    let infinity = T::ONE / T::ZERO;
    [p.x, p.y, p.z]
        .into_iter()
        .all(|v| v.abs().partial_cmp(&infinity) == Some(Ordering::Less))
}
