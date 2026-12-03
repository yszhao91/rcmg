//! 精确裁剪面的全部内部环移除兼容门面。

use alloc::string::String;
use alloc::vec::Vec;

use rcmg_topo::{BRepTopology, EdgeId, FaceId, ShellId};

use crate::exact_surface_selective_untrim::{
    ExactSelectiveUntrimError, ExactSurfaceInnerTrimSelection, remove_selected_inner_trims,
};

/// 反裁剪结果中的拓扑元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceUntrimElement {
    /// 重建边。
    Edge(EdgeId),
    /// 重建面。
    Face(FaceId),
    /// 重建开放壳。
    Shell(ShellId),
}

/// 反裁剪后的稳定来源记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSurfaceUntrimProvenance {
    /// 稳定来源路径。
    pub source_name: String,
    /// 元素在反裁剪中的语义角色。
    pub role: String,
    /// 结果拓扑元素。
    pub element: ExactSurfaceUntrimElement,
}

/// 移除内部裁剪的精确结果。
#[derive(Debug, Clone)]
pub struct ExactSurfaceUntrimResult {
    /// 独立开放面的拓扑集合。
    pub topology: BRepTopology,
    /// 稳定来源记录。
    pub provenance: Vec<ExactSurfaceUntrimProvenance>,
}

/// 全部内部反裁剪兼容接口的失败类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceUntrimError {
    /// 输入来源名、拓扑或面集合无效。
    InvalidInput,
    /// 来源面不存在。
    MissingFace,
    /// 来源环不存在或不属于面。
    MissingLoop,
    /// 来源边或顶点不存在。
    MissingEdge,
    /// 来源环缺少 p-curve。
    MissingPCurve,
    /// 所选面均没有内部裁剪环。
    NoInnerTrim,
    /// 结果拓扑无效。
    InvalidResult,
}

impl core::fmt::Display for ExactSurfaceUntrimError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "内部反裁剪输入无效",
            Self::MissingFace => "反裁剪来源面不存在",
            Self::MissingLoop => "反裁剪来源内环不存在",
            Self::MissingEdge => "反裁剪来源边或顶点不存在",
            Self::MissingPCurve => "反裁剪来源环缺少 p-curve",
            Self::NoInnerTrim => "选中的面均不包含内部裁剪环",
            Self::InvalidResult => "反裁剪结果拓扑无效",
        })
    }
}

/// 删除所选面的全部内部裁剪环，并分别生成独立开放壳。
pub fn remove_inner_trims(
    source_name: &str,
    source: &BRepTopology,
    faces: &[FaceId],
) -> Result<ExactSurfaceUntrimResult, ExactSurfaceUntrimError> {
    if faces.is_empty() {
        return Err(ExactSurfaceUntrimError::InvalidInput);
    }
    let selections = faces
        .iter()
        .map(|face_id| {
            let face = source
                .faces
                .get(face_id.0)
                .ok_or(ExactSurfaceUntrimError::MissingFace)?;
            Ok(ExactSurfaceInnerTrimSelection {
                face: *face_id,
                removed_inner_loops: face.inner_loops.clone(),
            })
        })
        .collect::<Result<Vec<_>, ExactSurfaceUntrimError>>()?;
    if selections
        .iter()
        .all(|selection| selection.removed_inner_loops.is_empty())
    {
        return Err(ExactSurfaceUntrimError::NoInnerTrim);
    }
    remove_selected_inner_trims(source_name, source, &selections).map_err(map_error)
}

fn map_error(error: ExactSelectiveUntrimError) -> ExactSurfaceUntrimError {
    match error {
        ExactSelectiveUntrimError::InvalidInput
        | ExactSelectiveUntrimError::DuplicateFace(_)
        | ExactSelectiveUntrimError::DuplicateLoop(_) => ExactSurfaceUntrimError::InvalidInput,
        ExactSelectiveUntrimError::MissingFace(_) => ExactSurfaceUntrimError::MissingFace,
        ExactSelectiveUntrimError::MissingLoop(_)
        | ExactSelectiveUntrimError::LoopOutsideFace { .. } => ExactSurfaceUntrimError::MissingLoop,
        ExactSelectiveUntrimError::MissingEdge(_) => ExactSurfaceUntrimError::MissingEdge,
        ExactSelectiveUntrimError::MissingVertex(_) => ExactSurfaceUntrimError::MissingEdge,
        ExactSelectiveUntrimError::MissingPCurve { .. } => ExactSurfaceUntrimError::MissingPCurve,
        ExactSelectiveUntrimError::NoLoopSelected => ExactSurfaceUntrimError::NoInnerTrim,
        ExactSelectiveUntrimError::InvalidResult => ExactSurfaceUntrimError::InvalidResult,
    }
}
