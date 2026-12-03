//! 借用工作检查点的停止原因；不拥有预算、线程或业务状态。

use super::PolygonTriangulationError;

/// 原几何失败与调用方停止分开，停止不能参与耳切的几何恢复重试。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolygonWorkError<E> {
    /// 原算法的错误分类保持不变。
    Geometry(PolygonTriangulationError),
    /// 原样保留调用方预算/取消等原因；不把它变成几何退化。
    Stopped(E),
}

impl<E> From<PolygonTriangulationError> for PolygonWorkError<E> {
    fn from(error: PolygonTriangulationError) -> Self {
        Self::Geometry(error)
    }
}

impl<E: core::fmt::Display> core::fmt::Display for PolygonWorkError<E> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Geometry(error) => core::fmt::Display::fmt(error, formatter),
            Self::Stopped(error) => write!(formatter, "多边形工作被调用方停止：{error}"),
        }
    }
}

#[cfg(feature = "std")]
impl<E: std::error::Error + 'static> std::error::Error for PolygonWorkError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Geometry(error) => Some(error),
            Self::Stopped(error) => Some(error),
        }
    }
}

pub(super) fn charge<E>(
    work: &mut impl FnMut(usize) -> Result<(), E>,
    amount: usize,
) -> Result<(), PolygonWorkError<E>> {
    work(amount).map_err(PolygonWorkError::Stopped)
}
