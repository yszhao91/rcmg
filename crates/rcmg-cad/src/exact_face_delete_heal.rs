//! 删除外壳面后的精确解析 healing。
//!
//! 当前 Provider 处理可由保留平面半空间重新证明的闭合实体。它不会把开放壳
//! 或非平面支撑面静默降级为三角网格补洞。

mod analysis;
mod axis_geometry;
mod conical_envelope;
mod cylindrical_envelope;
mod diagnostics;
mod inner_trim;
mod material_proof;
mod provider;
mod spherical_envelope;
mod support_geometry;
mod toroidal_envelope;
pub use analysis::*;
pub use diagnostics::*;
pub use provider::*;

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use rcmg_topo::{BRepTopology, FaceId, FaceOrientation, SurfaceGeometry};

use crate::{
    ConvexBRepError, ExactConvexError, ExactConvexHalfspace, ExactConvexIntersection, ExactPlane,
    brep_from_convex_solid, rebuild_convex_solid_from_halfspaces,
};

/// 删除面 healing 的几何选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactDeleteFaceHealOptions {
    /// 几何比较、平面求交和缝合容差。
    pub tolerance: f32,
}

impl Default for ExactDeleteFaceHealOptions {
    fn default() -> Self {
        Self { tolerance: 1.0e-6 }
    }
}

/// 删除外壳面并重建闭合实体的结果。
#[derive(Debug, Clone)]
pub struct ExactDeleteFaceHealResult {
    /// 重建后的权威 B-Rep。
    pub topology: BRepTopology,
    /// 与结果面顺序一致的来源面集合。
    pub face_sources: Vec<Vec<String>>,
    /// 被消费的源外壳面。
    pub deleted_faces: Vec<FaceId>,
}

/// 删除外壳面 healing 失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactDeleteFaceHealError {
    /// 来源名、容差、实体或选择为空。
    InvalidInput,
    /// 输入 B-Rep 引用或壳状态无效。
    InvalidTopology,
    /// 当前 Provider 只处理一个无内壳实体。
    UnsupportedSolidStructure,
    /// 选择包含不属于目标外壳的面。
    FaceOutsideTargetShell(FaceId),
    /// 选择中包含重复面。
    DuplicateFace(FaceId),
    /// 保留面不是解析平面，必须交给一般曲面延伸 Provider。
    NonPlanarRetainedFace(FaceId),
    /// 保留平面参数架退化。
    DegenerateRetainedPlane(FaceId),
    /// 删除后保留半空间不足以形成三维闭合实体。
    OpenOrDegenerateResult,
    /// 半空间重建失败。
    HalfspaceRebuild(ExactConvexError),
    /// 凸实体转回标准 B-Rep 失败。
    BRepRebuild(ConvexBRepError),
    /// 某个保留边界在重建结果中消失，证明条件不成立。
    RetainedBoundaryLost(String),
    /// 解析布尔无法完成局部材料变化证明。
    MaterialProofFailed(String),
    /// 材料变化超出选中 patch 的局部影响域。
    NonLocalMaterialChange,
    /// patch 边界没有与保留面的全部内裁剪环精确对应。
    InnerTrimBoundaryMismatch,
    /// 内裁剪填充、缝合或实体装配失败。
    InnerTrimRebuild(String),
    /// 解析圆柱包络恢复或 B-Rep 重建失败。
    CylindricalEnvelopeRebuild(String),
    /// 解析圆锥台包络恢复或 B-Rep 重建失败。
    ConicalEnvelopeRebuild(String),
    /// 解析球面包络恢复或 B-Rep 重建失败。
    SphericalEnvelopeRebuild(String),
    /// 解析环面包络恢复或 B-Rep 重建失败。
    ToroidalEnvelopeRebuild(String),
}

impl core::fmt::Display for ExactDeleteFaceHealError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("删除面 healing 输入无效"),
            Self::InvalidTopology => formatter.write_str("删除面 healing 拓扑无效"),
            Self::UnsupportedSolidStructure => {
                formatter.write_str("平面半空间 healing 当前要求单实体、单闭合外壳且无内壳")
            }
            Self::FaceOutsideTargetShell(face) => {
                write!(formatter, "删除面不属于目标外壳: {}", face.0)
            }
            Self::DuplicateFace(face) => write!(formatter, "删除面重复: {}", face.0),
            Self::NonPlanarRetainedFace(face) => {
                write!(formatter, "保留面不是解析平面: {}", face.0)
            }
            Self::DegenerateRetainedPlane(face) => {
                write!(formatter, "保留面参数架退化: {}", face.0)
            }
            Self::OpenOrDegenerateResult => {
                formatter.write_str("删除后保留半空间不能形成闭合三维实体")
            }
            Self::HalfspaceRebuild(error) => write!(formatter, "半空间重建失败: {error}"),
            Self::BRepRebuild(error) => write!(formatter, "B-Rep 重建失败: {error}"),
            Self::RetainedBoundaryLost(source) => {
                write!(formatter, "保留边界没有出现在 healing 结果中: {source}")
            }
            Self::MaterialProofFailed(error) => {
                write!(formatter, "healing 局部材料变化证明失败: {error}")
            }
            Self::NonLocalMaterialChange => {
                formatter.write_str("healing 材料变化超出选中 patch 的局部影响域")
            }
            Self::InnerTrimBoundaryMismatch => {
                formatter.write_str("删除面 patch 与保留面的内裁剪环不完全对应")
            }
            Self::InnerTrimRebuild(error) => {
                write!(formatter, "内裁剪填充重建失败: {error}")
            }
            Self::CylindricalEnvelopeRebuild(error) => {
                write!(formatter, "圆柱包络 healing 失败: {error}")
            }
            Self::ConicalEnvelopeRebuild(error) => {
                write!(formatter, "圆锥台包络 healing 失败: {error}")
            }
            Self::SphericalEnvelopeRebuild(error) => {
                write!(formatter, "球面包络 healing 失败: {error}")
            }
            Self::ToroidalEnvelopeRebuild(error) => {
                write!(formatter, "环面包络 healing 失败: {error}")
            }
        }
    }
}

/// 删除目标外壳面，并通过保留解析平面的半空间交重建闭合实体。
pub fn heal_deleted_planar_faces(
    source_name: &str,
    source: &BRepTopology,
    solid_index: usize,
    deleted_faces: &[FaceId],
    options: ExactDeleteFaceHealOptions,
) -> Result<ExactDeleteFaceHealResult, ExactDeleteFaceHealError> {
    if source_name.is_empty()
        || deleted_faces.is_empty()
        || !options.tolerance.is_finite()
        || options.tolerance <= 0.0
    {
        return Err(ExactDeleteFaceHealError::InvalidInput);
    }
    source
        .validate()
        .map_err(|_| ExactDeleteFaceHealError::InvalidTopology)?;
    let solid = source
        .solids
        .get(solid_index)
        .ok_or(ExactDeleteFaceHealError::InvalidInput)?;
    let shell = source
        .shells
        .get(solid.outer_shell.0)
        .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
    if source.solids.len() != 1 || !solid.inner_shells.is_empty() || !shell.closed {
        return Err(ExactDeleteFaceHealError::UnsupportedSolidStructure);
    }

    let outer_faces = shell.faces.iter().copied().collect::<BTreeSet<_>>();
    let mut deleted = BTreeSet::new();
    for face_id in deleted_faces {
        if !outer_faces.contains(face_id) {
            return Err(ExactDeleteFaceHealError::FaceOutsideTargetShell(*face_id));
        }
        if !deleted.insert(*face_id) {
            return Err(ExactDeleteFaceHealError::DuplicateFace(*face_id));
        }
    }

    let mut halfspaces = Vec::new();
    let mut retained_sources = BTreeSet::new();
    for face_id in shell
        .faces
        .iter()
        .copied()
        .filter(|face| !deleted.contains(face))
    {
        let face = source
            .faces
            .get(face_id.0)
            .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
        let SurfaceGeometry::Plane(surface) = &face.surface else {
            return Err(ExactDeleteFaceHealError::NonPlanarRetainedFace(face_id));
        };
        let mut plane = ExactPlane::from_frame(
            surface.origin,
            surface.u_axis,
            surface.v_axis,
            options.tolerance,
        )
        .map_err(|_| ExactDeleteFaceHealError::DegenerateRetainedPlane(face_id))?;
        if face.orientation == FaceOrientation::Reversed {
            plane.normal *= -1.0;
            plane.offset = -plane.offset;
        }
        let source = alloc::format!("{source_name}/face/{}", face_id.0);
        retained_sources.insert(source.clone());
        halfspaces.push(ExactConvexHalfspace {
            source_names: alloc::vec![source],
            plane,
        });
    }

    let solid = match rebuild_convex_solid_from_halfspaces(&halfspaces, options.tolerance)
        .map_err(ExactDeleteFaceHealError::HalfspaceRebuild)?
    {
        ExactConvexIntersection::Solid(solid) => solid,
        ExactConvexIntersection::Empty | ExactConvexIntersection::LowerDimensional => {
            return Err(ExactDeleteFaceHealError::OpenOrDegenerateResult);
        }
    };
    let rebuilt = brep_from_convex_solid(&solid, options.tolerance)
        .map_err(ExactDeleteFaceHealError::BRepRebuild)?;
    let result_sources = rebuilt
        .face_sources
        .iter()
        .flatten()
        .cloned()
        .collect::<BTreeSet<_>>();
    if let Some(missing) = retained_sources.difference(&result_sources).next() {
        return Err(ExactDeleteFaceHealError::RetainedBoundaryLost(
            missing.clone(),
        ));
    }
    rebuilt
        .topology
        .validate()
        .map_err(|_| ExactDeleteFaceHealError::InvalidTopology)?;
    Ok(ExactDeleteFaceHealResult {
        topology: rebuilt.topology,
        face_sources: rebuilt.face_sources,
        deleted_faces: deleted.into_iter().collect(),
    })
}
