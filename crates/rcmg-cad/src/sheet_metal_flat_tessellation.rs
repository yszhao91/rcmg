//! 基于统一网格内核的钣金展开面板三角化。

use alloc::vec::Vec;
use core::fmt;
use rcmg_mesh::{
    PlanarConstraintError, PlanarPolygonVertex, PolygonTriangulationError,
    PolygonTriangulationOptions, triangulate_planar_polygon,
};

const FLAT_PANEL_TOLERANCE: f64 = 1.0e-8;

/// 展开面板三角化失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlatPanelTessellationError {
    /// 不存在外轮廓。
    EmptyOuterLoop,
    /// 环发生长度或面积退化。
    DegenerateLoop,
    /// 孔洞无法建立可见桥。
    InvisibleHoleBridge,
    /// 环自交或耳切失败。
    InvalidPolygon,
    /// 唯一数学内核拒绝本次数值域，不能当作几何退化。
    NumericalFailure,
    /// 原约束三角化的明确失败；不丢失容量、分配及材料域错误身份。
    Constrained(PlanarConstraintError),
}

impl fmt::Display for FlatPanelTessellationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyOuterLoop => "展开面板没有外轮廓",
            Self::DegenerateLoop => "展开面板包含退化环",
            Self::InvisibleHoleBridge => "展开面板孔洞无法建立可见桥",
            Self::InvalidPolygon => "展开面板轮廓自交或三角化失败",
            Self::NumericalFailure => "展开面板数值范围无法通过认证",
            Self::Constrained(reason) => {
                return write!(formatter, "展开面板约束三角化失败：{reason:?}");
            }
        };
        formatter.write_str(message)
    }
}

/// 对外环及任意数量孔环进行保持边界的确定性三角化。
pub fn triangulate_flat_panel(
    loops: &[Vec<[f32; 2]>],
) -> Result<Vec<[[f32; 2]; 3]>, FlatPanelTessellationError> {
    let Some(outer) = loops.first() else {
        return Err(FlatPanelTessellationError::EmptyOuterLoop);
    };
    let outer = convert(outer);
    let holes = loops[1..]
        .iter()
        .map(|hole| convert(hole))
        .collect::<Vec<_>>();
    triangulate_planar_polygon(
        &outer,
        &holes,
        PolygonTriangulationOptions {
            distance_tolerance: FLAT_PANEL_TOLERANCE,
        },
    )
    .map_err(map_error)
}

fn convert(points: &[[f32; 2]]) -> Vec<PlanarPolygonVertex<[f32; 2]>> {
    points
        .iter()
        .map(|point| PlanarPolygonVertex {
            point: [point[0] as f64, point[1] as f64],
            payload: *point,
        })
        .collect()
}

fn map_error(error: PolygonTriangulationError) -> FlatPanelTessellationError {
    match error {
        PolygonTriangulationError::EmptyOuterLoop => FlatPanelTessellationError::EmptyOuterLoop,
        PolygonTriangulationError::DegenerateLoop
        | PolygonTriangulationError::NonFiniteInput
        | PolygonTriangulationError::NonPlanarPolygon => FlatPanelTessellationError::DegenerateLoop,
        PolygonTriangulationError::InvisibleHoleBridge => {
            FlatPanelTessellationError::InvisibleHoleBridge
        }
        PolygonTriangulationError::InvalidPolygon => FlatPanelTessellationError::InvalidPolygon,
        PolygonTriangulationError::NumericalFailure => FlatPanelTessellationError::NumericalFailure,
        PolygonTriangulationError::Constrained(reason) => {
            FlatPanelTessellationError::Constrained(reason)
        }
    }
}
