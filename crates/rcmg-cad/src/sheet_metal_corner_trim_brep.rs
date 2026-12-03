//! 钣金转角闭合的解析 B-Rep 半空间裁切事务。
//!
//! 制造语义由 `sheet_metal_corner_closure` 计算，本模块通过任意解析 B-Rep 平面
//! 分裂事务保留指定半空间并生成解析封盖。搭接类型的操作数
//! 必须在进入本模块前按布局中的负退距预先延伸，本模块不会凭空补造材料。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

use crate::exact_brep_plane_split::{ExactBRepPlaneSplitOptions, split_exact_brep_solid_by_plane};
use crate::sheet_metal_corner_closure::{CornerClosureLayout, CornerTrimPlane};

/// 单个操作数裁切后的拓扑和原始面演化关系。
#[derive(Debug, Clone)]
pub struct HalfspaceTrimResult {
    #[doc = "半空间修剪后的拓扑。"]
    pub topology: BRepTopology,
    /// 原始操作数面到结果面的映射；未受影响的旁路结果保持同号映射。
    pub face_map: Vec<(FaceId, FaceId)>,
    #[doc = "修剪是否实际改变了输入实体。"]
    pub changed: bool,
}

/// 一对相邻法兰完成转角闭合后的独立结果。
#[derive(Debug, Clone)]
pub struct CornerClosureBRepResult {
    #[doc = "第一张法兰的修剪结果。"]
    pub first: HalfspaceTrimResult,
    #[doc = "第二张法兰的修剪结果。"]
    pub second: HalfspaceTrimResult,
    #[doc = "闭合角缝上的基准点。"]
    pub seam_point: XYZ<f32>,
    #[doc = "闭合角缝的单位方向。"]
    pub seam_direction: XYZ<f32>,
}

/// 单一钣金实体连续经过两张转角修剪面后的结果。
#[derive(Debug, Clone)]
pub struct ClosedCornerSolidResult {
    #[doc = "闭合转角组合后的实体拓扑。"]
    pub topology: BRepTopology,
    /// 原始输入面到最终结果面的组合映射。
    pub face_map: Vec<(FaceId, FaceId)>,
    #[doc = "闭合操作是否实际改变了输入实体。"]
    pub changed: bool,
    #[doc = "闭合角缝上的基准点。"]
    pub seam_point: XYZ<f32>,
    #[doc = "闭合角缝的单位方向。"]
    pub seam_direction: XYZ<f32>,
}

/// 转角半空间修剪或实体闭合失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerTrimBRepError {
    #[doc = "几何容差不是有限正数。"]
    InvalidTolerance,
    #[doc = "输入拓扑未通过有效性校验。"]
    InvalidTopology,
    #[doc = "修剪平面退化或包含非有限数值。"]
    InvalidTrimPlane,
    #[doc = "指定实体不存在或不满足修剪条件。"]
    InvalidSolid,
    #[doc = "无法确定修剪后应保留的材料侧。"]
    MissingRetainedMaterial,
    #[doc = "实体与修剪平面的精确分割失败。"]
    PlaneSplit,
    #[doc = "修剪或闭合后没有保留有效实体。"]
    EmptyResult,
}

impl fmt::Display for CornerTrimBRepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidTolerance => "转角裁切容差必须为有限正数",
            Self::InvalidTopology => "转角裁切输入不是有效 B-Rep",
            Self::InvalidTrimPlane => "转角裁切平面退化或包含非有限值",
            Self::InvalidSolid => "转角裁切实体索引无效",
            Self::MissingRetainedMaterial => "操作数没有覆盖转角要求的保留半空间",
            Self::PlaneSplit => "转角解析 B-Rep 平面分裂失败",
            Self::EmptyResult => "转角裁切移除了整个操作数",
        })
    }
}

impl std::error::Error for CornerTrimBRepError {}

/// 根据同一制造布局分别裁切两张预延伸法兰。
pub fn apply_corner_closure_brep(
    first: &BRepTopology,
    first_solid_index: usize,
    second: &BRepTopology,
    second_solid_index: usize,
    layout: CornerClosureLayout,
    tolerance: f32,
) -> Result<CornerClosureBRepResult, CornerTrimBRepError> {
    let first = trim_brep_to_halfspace(first, first_solid_index, layout.first_trim, tolerance)?;
    let second = trim_brep_to_halfspace(second, second_solid_index, layout.second_trim, tolerance)?;
    Ok(CornerClosureBRepResult {
        first,
        second,
        seam_point: layout.seam_point,
        seam_direction: layout.seam_direction,
    })
}

/// 在同一单实体上连续执行两侧修剪，适用于已装配为连续钣金体的转角。
pub fn close_corner_on_solid(
    topology: &BRepTopology,
    layout: CornerClosureLayout,
    tolerance: f32,
) -> Result<ClosedCornerSolidResult, CornerTrimBRepError> {
    let first = trim_brep_to_halfspace(topology, 0, layout.first_trim, tolerance)?;
    let second = trim_brep_to_halfspace(&first.topology, 0, layout.second_trim, tolerance)?;
    let mut face_map = Vec::new();
    for (original, intermediate) in first.face_map {
        for (_, final_face) in second
            .face_map
            .iter()
            .filter(|(source, _)| *source == intermediate)
        {
            face_map.push((original, *final_face));
        }
    }
    Ok(ClosedCornerSolidResult {
        topology: second.topology,
        face_map,
        changed: first.changed || second.changed,
        seam_point: layout.seam_point,
        seam_direction: layout.seam_direction,
    })
}

/// 保留 `dot(point - origin, inward_normal) >= 0` 的解析实体部分。
pub fn trim_brep_to_halfspace(
    topology: &BRepTopology,
    solid_index: usize,
    trim: CornerTrimPlane,
    tolerance: f32,
) -> Result<HalfspaceTrimResult, CornerTrimBRepError> {
    validate(topology, solid_index, trim, tolerance)?;
    let normal = unit(trim.inward_normal).ok_or(CornerTrimBRepError::InvalidTrimPlane)?;
    let distances = topology
        .vertices
        .iter()
        .map(|vertex| (vertex.point - trim.origin).dot(normal))
        .collect::<Vec<_>>();
    let maximum = distances.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let minimum = distances.iter().copied().fold(f32::INFINITY, f32::min);
    if maximum < -tolerance {
        return Err(CornerTrimBRepError::MissingRetainedMaterial);
    }
    if minimum >= -tolerance {
        return Ok(identity_result(topology));
    }
    let options = ExactBRepPlaneSplitOptions {
        keep_positive: true,
        geometric_tolerance: tolerance,
        ..Default::default()
    };
    let result = split_exact_brep_solid_by_plane(topology, trim.origin, normal, options)
        .map_err(|_| CornerTrimBRepError::PlaneSplit)?;
    Ok(HalfspaceTrimResult {
        topology: result.topology,
        face_map: result.face_map,
        changed: result.changed,
    })
}

fn validate(
    topology: &BRepTopology,
    solid_index: usize,
    trim: CornerTrimPlane,
    tolerance: f32,
) -> Result<(), CornerTrimBRepError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(CornerTrimBRepError::InvalidTolerance);
    }
    if topology.validate().is_err() || topology.vertices.is_empty() {
        return Err(CornerTrimBRepError::InvalidTopology);
    }
    if topology.solids.len() != 1 || solid_index != 0 {
        return Err(CornerTrimBRepError::InvalidSolid);
    }
    if !finite(trim.origin) || !finite(trim.inward_normal) || unit(trim.inward_normal).is_none() {
        return Err(CornerTrimBRepError::InvalidTrimPlane);
    }
    Ok(())
}

fn identity_result(topology: &BRepTopology) -> HalfspaceTrimResult {
    HalfspaceTrimResult {
        topology: topology.clone(),
        face_map: (0..topology.faces.len())
            .map(|index| (FaceId(index), FaceId(index)))
            .collect(),
        changed: false,
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > 1.0e-8).then(|| value / length)
}
