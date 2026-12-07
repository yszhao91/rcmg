//! 借值轮廓的有向绕数；复用唯一认证方向谓词，不拥有曲线或领域数据。
use crate::{PredicateError, PredicateSign, orient2d_sign};

/// 绕数无法在原谓词的机器检查域内认证。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindingError {
    /// 原认证方向谓词拒绝输入；包括非有限值及不支持的动态范围。
    Predicate(PredicateError),
    /// 有向穿越次数或轮廓合计超过 i64 可表示范围。
    CountOverflow,
}

impl core::fmt::Display for WindingError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Predicate(error) => write!(f, "轮廓绕数无法认证：{error}"),
            Self::CountOverflow => f.write_str("轮廓有向绕数超出 i64 范围"),
        }
    }
}
#[cfg(feature = "std")]
impl std::error::Error for WindingError {}

/// 一个闭合轮廓的有向绕数与几何边界标记。
///
/// `count` 保留原水平射线半开规则；调用方自行选择 NonZero、EvenOdd，
/// 或像 SVG 填充一样把 `boundary` 包含在内。错误不是外部或内部分类。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SignedWinding {
    /// 右侧向上穿越为正、向下穿越为负的代数合计。
    pub count: i64,
    /// 查询点是否位于至少一条非零长度几何边的闭区间上。
    pub boundary: bool,
}
impl SignedWinding {
    /// 有界合并多个轮廓；不因相反方向抵消而丢掉边界事实。
    pub fn checked_add(self, other: Self) -> Result<Self, WindingError> {
        Ok(Self {
            count: self
                .count
                .checked_add(other.count)
                .ok_or(WindingError::CountOverflow)?,
            boundary: self.boundary || other.boundary,
        })
    }
}

/// 单遍计算按序顶点的闭合绕数，不收集顶点、不复制调用方 payload。
///
/// 末点隐式连接首点；空、单点、重复零长度边不贡献绕数或几何边界。
/// 查询及每个顶点必须有限。所有实际方向查询都经过唯一 `orient2d_sign`
/// 的数值准入；超出其保证域返回 `Err`，不把不确定当作共线或外部。
/// 工作量为 O(n)，额外状态 O(1)；原谓词的精确后备可能分配展开式。
pub fn winding_number(
    point: [f64; 2],
    vertices: impl IntoIterator<Item = [f64; 2]>,
) -> Result<SignedWinding, WindingError> {
    finite(point)?;
    let mut vertices = vertices.into_iter();
    let Some(first) = vertices.next() else {
        return Ok(SignedWinding::default());
    };
    finite(first)?;
    let mut previous = first;
    let mut result = SignedWinding::default();
    for next in vertices {
        finite(next)?;
        result = result.checked_add(edge(point, previous, next)?)?;
        previous = next;
    }
    result.checked_add(edge(point, previous, first)?)
}
/// 对借用的有向边集合累计同一半开射线绕数，可消费空间索引筛出的水平候选。
/// 未提供的边必须不跨查询水平线且不含查询点；本函数不替调用方证明候选完整性。
/// 点与端点为同一坐标系的有限f64；工作O(E)，不复制/排序边，不引入第二套谓词。
pub fn winding_edges(
    point: [f64; 2],
    edges: impl IntoIterator<Item = ([f64; 2], [f64; 2])>,
) -> Result<SignedWinding, WindingError> {
    finite(point)?;
    let mut result = SignedWinding::default();
    for (a, b) in edges {
        finite(a)?;
        finite(b)?;
        result = result.checked_add(edge(point, a, b)?)?;
    }
    Ok(result)
}
fn finite(point: [f64; 2]) -> Result<(), WindingError> {
    if point.into_iter().all(f64::is_finite) {
        Ok(())
    } else {
        Err(WindingError::Predicate(PredicateError::NonFiniteInput))
    }
}
fn edge(point: [f64; 2], a: [f64; 2], b: [f64; 2]) -> Result<SignedWinding, WindingError> {
    if a == b {
        return Ok(SignedWinding::default());
    }
    // 不跨查询水平线、且包围盒不含查询点的边，无需调用方向谓词。
    // 这里只比较原有限坐标，不引入除法、epsilon 或第二套几何判号。
    let rising = a[1] <= point[1] && b[1] > point[1];
    let falling = a[1] > point[1] && b[1] <= point[1];
    let in_bounds = (0..2)
        .all(|axis| point[axis] >= a[axis].min(b[axis]) && point[axis] <= a[axis].max(b[axis]));
    if !rising && !falling && !in_bounds {
        return Ok(SignedWinding::default());
    }
    let sign = orient2d_sign(a, b, point)
        .map_err(WindingError::Predicate)?
        .sign;
    let boundary = sign == PredicateSign::Zero && in_bounds;
    let count = if rising && sign == PredicateSign::Positive {
        1
    } else if falling && sign == PredicateSign::Negative {
        -1
    } else {
        0
    };
    Ok(SignedWinding { count, boundary })
}
