//! 借用工作检查点的错误边界；不拥有线程、预算策略或几何算法。

use core::convert::Infallible;

use super::TessellationError;
use crate::FaceId;

/// 受控网格化保留原几何错误，调用方停止不得伪装成几何退化。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TessellationWorkError<E> {
    /// 原网格化失败分类与证据。
    Geometry(TessellationError),
    /// 调用方停止；不会返回部分网格。
    Stopped {
        /// 停止所属面；尚未进入面时为空。
        face_id: Option<FaceId>,
        /// 原样交还调用方的原因，不要求可复制。
        cause: E,
    },
}

impl<E> From<TessellationError> for TessellationWorkError<E> {
    fn from(error: TessellationError) -> Self {
        Self::Geometry(error)
    }
}

impl<E> TessellationWorkError<E> {
    pub(super) fn stopped_in_face(self, face_id: FaceId) -> Self {
        match self {
            Self::Stopped { cause, .. } => Self::Stopped {
                face_id: Some(face_id),
                cause,
            },
            error => error,
        }
    }

    pub(super) fn brep_face(self, face_id: FaceId) -> Self {
        match self {
            Self::Geometry(source) => Self::Geometry(TessellationError::Face {
                face_id,
                source: alloc::boxed::Box::new(source),
            }),
            error => error.stopped_in_face(face_id),
        }
    }
}

pub(super) fn charge<E>(
    work: &mut impl FnMut(usize) -> Result<(), E>,
    face_id: Option<FaceId>,
    amount: usize,
) -> Result<(), TessellationWorkError<E>> {
    work(amount).map_err(|cause| TessellationWorkError::Stopped { face_id, cause })
}

pub(super) fn without_stop<T>(
    result: Result<T, TessellationWorkError<Infallible>>,
) -> Result<T, TessellationError> {
    match result {
        Ok(output) => Ok(output),
        Err(TessellationWorkError::Geometry(error)) => Err(error),
        Err(TessellationWorkError::Stopped { cause, .. }) => match cause {},
    }
}
