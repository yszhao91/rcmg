//! 中性层面板分区、刚体折叠与解析折弯带的连续精确 B-Rep 装配。

mod profile;

use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

use crate::exact_face_join::join_brep_on_coincident_faces;
use crate::sheet_metal::SheetMetalRule;
use crate::sheet_metal_bend::{
    SketchedBendDefinition, SketchedBendInput, SketchedBendLayout, calculate_sketched_bend,
};
use crate::sheet_metal_bend_brep::build_sketched_bend_brep;
use crate::sheet_metal_panel_partition::{
    FlatBendStrip, FlatPanelRegion, partition_flat_panel_by_bend_strip,
    partition_flat_panel_by_bend_strip_with_cutouts,
};
use crate::sheet_metal_relief::{BendReliefInput, calculate_bend_reliefs};
use crate::{ExactExtrudeResult, extrude_exact_regions};

const TOLERANCE: f32 = 1.0e-5;

/// 中性层面板及折弯意图。
#[derive(Debug, Clone, PartialEq)]
pub struct SketchedBentPanelInput {
    /// 中性层平面内的外轮廓与孔洞轮廓。
    pub neutral_loops: Vec<Vec<[f32; 2]>>,
    /// 中性层局部坐标系原点。
    pub plane_origin: XYZ<f32>,
    /// 中性层局部坐标系 U 轴。
    pub plane_u: XYZ<f32>,
    /// 中性层局部坐标系 V 轴。
    pub plane_v: XYZ<f32>,
    /// 局部二维折弯线起点。
    pub bend_line_start: [f32; 2],
    /// 局部二维折弯线终点。
    pub bend_line_end: [f32; 2],
    /// 指向移动面板一侧的局部二维方向。
    pub moving_side_direction: [f32; 2],
    /// 折弯角度、半径及方向定义。
    pub definition: SketchedBendDefinition,
    /// 板厚、中性层及释放槽制造规则。
    pub rule: SheetMetalRule,
}

/// 一个存活面的稳定来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BentPanelFaceProvenance {
    /// 生成该面的稳定语义来源名称。
    pub source_name: String,
    /// 当前结果拓扑中的面标识。
    pub face_id: FaceId,
}

/// 连续成形实体及其拓扑命名种子。
#[derive(Debug, Clone)]
pub struct SketchedBentPanelBRep {
    /// 固定面板、折弯带和移动面板焊接后的连续拓扑。
    pub topology: BRepTopology,
    /// 存活面的稳定来源映射。
    pub faces: Vec<BentPanelFaceProvenance>,
    /// 本次成形采用的解析折弯布局。
    pub layout: SketchedBendLayout,
}

/// 连续面板折弯构造失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchedBentPanelError {
    /// 中性层局部坐标系退化或不正交。
    InvalidFrame,
    /// 折弯线、移动方向或折弯定义无效。
    InvalidBend,
    /// 无法按折弯带分割中性层面板。
    Partition,
    /// 分割结果包含当前装配路径不支持的多个区域。
    MultipleRegions,
    /// 折弯区域沿轴向不满足等宽棱柱条件。
    NonPrismaticBend,
    /// 固定面板或移动面板的精确拉伸失败。
    Extrude,
    /// 分区结果没有唯一的面板连接面。
    MissingConnection,
    /// 解析折弯带 B-Rep 构造失败。
    BendBRep,
    /// 释放槽布局或面板切除失败。
    Relief,
    /// 三段 B-Rep 无法焊接为连续实体。
    Join,
    /// 面来源映射在拓扑合并后丢失。
    Provenance,
}

impl fmt::Display for SketchedBentPanelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidFrame => "成形面板中性层坐标系退化",
            Self::InvalidBend => "成形面板折弯输入无效",
            Self::Partition => "成形面板无法按折弯切线分区",
            Self::MultipleRegions => "当前连续实体装配要求固定区、折弯区和移动区各为一个连续区域",
            Self::NonPrismaticBend => "折弯区域沿轴向不是等宽棱柱，不能使用圆柱折弯带",
            Self::Extrude => "固定或移动面板精确拉伸失败",
            Self::MissingConnection => "面板分区没有产生唯一连接面",
            Self::BendBRep => "解析折弯带构造失败",
            Self::Relief => "折弯释放槽布局或面板切除失败",
            Self::Join => "固定面板、折弯带和移动面板无法焊接为连续实体",
            Self::Provenance => "连续折弯实体的面来源映射丢失",
        })
    }
}

/// 从中性层轮廓直接构造固定面板、解析折弯带和移动面板组成的连续实体。
pub fn build_sketched_bent_panel_brep(
    input: &SketchedBentPanelInput,
) -> Result<SketchedBentPanelBRep, SketchedBentPanelError> {
    let u = unit(input.plane_u).ok_or(SketchedBentPanelError::InvalidFrame)?;
    let v = unit(input.plane_v).ok_or(SketchedBentPanelError::InvalidFrame)?;
    if u.dot(v).abs() > TOLERANCE {
        return Err(SketchedBentPanelError::InvalidFrame);
    }
    let normal = unit(u.cross(v)).ok_or(SketchedBentPanelError::InvalidFrame)?;
    let axis_2d = unit2(sub2(input.bend_line_end, input.bend_line_start))
        .ok_or(SketchedBentPanelError::InvalidBend)?;
    let moving_2d =
        unit2(input.moving_side_direction).ok_or(SketchedBentPanelError::InvalidBend)?;
    let world = |point: [f32; 2]| input.plane_origin + u * point[0] + v * point[1];
    let moving_world = u * moving_2d[0] + v * moving_2d[1];
    let initial = calculate_sketched_bend(
        SketchedBendInput {
            bend_line_start: world(input.bend_line_start),
            bend_line_end: world(input.bend_line_end),
            sheet_normal: normal,
            moving_side_direction: moving_world,
        },
        input.definition,
    )
    .map_err(|_| SketchedBentPanelError::InvalidBend)?;
    let project = |point: XYZ<f32>| {
        let delta = point - input.plane_origin;
        [delta.dot(u), delta.dot(v)]
    };
    let initial_partition = partition_flat_panel_by_bend_strip(
        &input.neutral_loops,
        FlatBendStrip {
            fixed_tangent_start: project(initial.fixed_tangent_start),
            fixed_tangent_end: project(initial.fixed_tangent_end),
            moving_tangent_start: project(initial.moving_flat_tangent_start),
            moving_tangent_end: project(initial.moving_flat_tangent_end),
            moving_side_direction: moving_2d,
        },
        TOLERANCE,
    )
    .map_err(|_| SketchedBentPanelError::Partition)?;
    let ([_], [initial_bend], [_]) = (
        initial_partition.fixed_regions.as_slice(),
        initial_partition.bend_regions.as_slice(),
        initial_partition.moving_regions.as_slice(),
    ) else {
        return Err(SketchedBentPanelError::MultipleRegions);
    };
    if !initial_bend.holes.is_empty() {
        return Err(SketchedBentPanelError::NonPrismaticBend);
    }
    let fixed_reference = project(initial.fixed_tangent_start);
    let (minimum, maximum) = bend_span(
        initial_bend,
        fixed_reference,
        axis_2d,
        moving_2d,
        initial.bend_allowance,
    )?;
    let local_start = add2(input.bend_line_start, scale2(axis_2d, minimum));
    let local_end = add2(input.bend_line_start, scale2(axis_2d, maximum));
    let full_layout = calculate_sketched_bend(
        SketchedBendInput {
            bend_line_start: world(local_start),
            bend_line_end: world(local_end),
            sheet_normal: normal,
            moving_side_direction: moving_world,
        },
        input.definition,
    )
    .map_err(|_| SketchedBentPanelError::InvalidBend)?;
    let relief = calculate_bend_reliefs(BendReliefInput {
        bend_span: [0.0, maximum - minimum],
        bend_zone: [0.0, full_layout.bend_allowance],
        rule: input.rule,
    })
    .map_err(|_| SketchedBentPanelError::Relief)?;
    let cutout_origin = project(full_layout.fixed_tangent_start);
    let cutouts = relief
        .profiles
        .iter()
        .map(|profile| {
            profile
                .boundary
                .iter()
                .map(|point| {
                    add2(
                        cutout_origin,
                        add2(scale2(axis_2d, point[0]), scale2(moving_2d, point[1])),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let partition = partition_flat_panel_by_bend_strip_with_cutouts(
        &input.neutral_loops,
        FlatBendStrip {
            fixed_tangent_start: project(initial.fixed_tangent_start),
            fixed_tangent_end: project(initial.fixed_tangent_end),
            moving_tangent_start: project(initial.moving_flat_tangent_start),
            moving_tangent_end: project(initial.moving_flat_tangent_end),
            moving_side_direction: moving_2d,
        },
        &cutouts,
        TOLERANCE,
    )
    .map_err(|_| SketchedBentPanelError::Relief)?;
    let ([fixed], [bend], [moving]) = (
        partition.fixed_regions.as_slice(),
        partition.bend_regions.as_slice(),
        partition.moving_regions.as_slice(),
    ) else {
        return Err(SketchedBentPanelError::MultipleRegions);
    };
    if !bend.holes.is_empty() {
        return Err(SketchedBentPanelError::NonPrismaticBend);
    }
    let effective_start = add2(local_start, scale2(axis_2d, relief.retained_axis_range[0]));
    let effective_end = add2(local_start, scale2(axis_2d, relief.retained_axis_range[1]));
    let layout = calculate_sketched_bend(
        SketchedBendInput {
            bend_line_start: world(effective_start),
            bend_line_end: world(effective_end),
            sheet_normal: normal,
            moving_side_direction: moving_world,
        },
        input.definition,
    )
    .map_err(|_| SketchedBentPanelError::InvalidBend)?;
    let radial_fixed = unit(layout.fixed_tangent_start - layout.bend_center_axis_start)
        .ok_or(SketchedBentPanelError::InvalidBend)?;
    let radial_moving = unit(layout.moving_formed_tangent_start - layout.bend_center_axis_start)
        .ok_or(SketchedBentPanelError::InvalidBend)?;
    let fixed_line = project(layout.fixed_tangent_start);
    let moving_line = project(layout.moving_flat_tangent_start);
    let on_line = |origin: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        distance_to_line(a, origin, moving_2d) <= TOLERANCE
            && distance_to_line(b, origin, moving_2d) <= TOLERANCE
    };
    let fixed_base = -input.rule.k_factor * input.rule.thickness;
    let fixed_profile = profile::region(
        "fixed",
        fixed,
        |point| world(point) + radial_fixed * fixed_base,
        |a, b| on_line(fixed_line, a, b),
    );
    let fixed_solid = extrude_exact_regions(
        &[fixed_profile],
        input.plane_origin + radial_fixed * fixed_base,
        u,
        v,
        radial_fixed * input.rule.thickness,
        TOLERANCE,
    )
    .map_err(|_| SketchedBentPanelError::Extrude)?;
    let transform_point = |point: XYZ<f32>| {
        layout.moving_formed_tangent_start
            + rotate(
                point - layout.moving_flat_tangent_start,
                layout.axis_direction,
                input.definition.bend_angle_radians,
            )
    };
    let moving_profile = profile::region(
        "moving",
        moving,
        |point| transform_point(world(point)) + radial_moving * fixed_base,
        |a, b| on_line(moving_line, a, b),
    );
    let moving_origin = transform_point(input.plane_origin) + radial_moving * fixed_base;
    let moving_solid = extrude_exact_regions(
        &[moving_profile],
        moving_origin,
        rotate(
            u,
            layout.axis_direction,
            input.definition.bend_angle_radians,
        ),
        rotate(
            v,
            layout.axis_direction,
            input.definition.bend_angle_radians,
        ),
        radial_moving * input.rule.thickness,
        TOLERANCE,
    )
    .map_err(|_| SketchedBentPanelError::Extrude)?;
    let bend_solid = build_sketched_bend_brep("bend", &layout, input.rule)
        .map_err(|_| SketchedBentPanelError::BendBRep)?;
    assemble(fixed_solid, bend_solid, moving_solid, layout)
}

fn assemble(
    fixed: ExactExtrudeResult,
    bend: ExactExtrudeResult,
    moving: ExactExtrudeResult,
    layout: SketchedBendLayout,
) -> Result<SketchedBentPanelBRep, SketchedBentPanelError> {
    let fixed_face = unique_side(&fixed, "/connection")?;
    let bend_fixed = unique_side(&bend, "/fixed_connection")?;
    let bend_moving = unique_side(&bend, "/moving_connection")?;
    let moving_face = unique_side(&moving, "/connection")?;
    let mut face_seeds = seeds(&fixed, "fixed");
    let mut bend_seeds = seeds(&bend, "bend");
    let first = join_brep_on_coincident_faces(
        &fixed.topology,
        fixed_face,
        &bend.topology,
        bend_fixed,
        TOLERANCE,
    )
    .map_err(|_| SketchedBentPanelError::Join)?;
    remap(&mut face_seeds, &first.target_faces);
    remap(&mut bend_seeds, &first.tool_faces);
    let joined_moving = first
        .tool_faces
        .iter()
        .find(|(source, _)| *source == bend_moving)
        .map(|(_, result)| *result)
        .ok_or(SketchedBentPanelError::Provenance)?;
    face_seeds.extend(bend_seeds);
    let mut moving_seeds = seeds(&moving, "moving");
    let second = join_brep_on_coincident_faces(
        &first.topology,
        joined_moving,
        &moving.topology,
        moving_face,
        TOLERANCE,
    )
    .map_err(|_| SketchedBentPanelError::Join)?;
    remap(&mut face_seeds, &second.target_faces);
    remap(&mut moving_seeds, &second.tool_faces);
    face_seeds.extend(moving_seeds);
    face_seeds.retain(|item| item.face_id != FaceId(usize::MAX));
    Ok(SketchedBentPanelBRep {
        topology: second.topology,
        faces: face_seeds,
        layout,
    })
}

fn unique_side(
    result: &ExactExtrudeResult,
    suffix: &str,
) -> Result<FaceId, SketchedBentPanelError> {
    let matches = result
        .edges
        .iter()
        .filter(|item| item.source_name.ends_with(suffix))
        .map(|item| item.side_face)
        .collect::<Vec<_>>();
    if matches.len() == 1 {
        Ok(matches[0])
    } else {
        Err(SketchedBentPanelError::MissingConnection)
    }
}

fn seeds(result: &ExactExtrudeResult, prefix: &str) -> Vec<BentPanelFaceProvenance> {
    let mut output = result
        .edges
        .iter()
        .map(|item| BentPanelFaceProvenance {
            source_name: item.source_name.clone(),
            face_id: item.side_face,
        })
        .collect::<Vec<_>>();
    for region in &result.regions {
        output.push(BentPanelFaceProvenance {
            source_name: format!("{prefix}/base"),
            face_id: region.base_face,
        });
        output.push(BentPanelFaceProvenance {
            source_name: format!("{prefix}/top"),
            face_id: region.top_face,
        });
    }
    output
}

fn remap(seeds: &mut [BentPanelFaceProvenance], mapping: &[(FaceId, FaceId)]) {
    for seed in seeds {
        seed.face_id = mapping
            .iter()
            .find(|(source, _)| *source == seed.face_id)
            .map_or(FaceId(usize::MAX), |(_, target)| *target);
    }
}

fn bend_span(
    bend: &FlatPanelRegion,
    line: [f32; 2],
    axis: [f32; 2],
    moving: [f32; 2],
    width: f32,
) -> Result<(f32, f32), SketchedBentPanelError> {
    let fixed = bend
        .outer
        .iter()
        .filter(|point| dot2(sub2(**point, line), moving).abs() <= TOLERANCE)
        .map(|point| dot2(sub2(*point, line), axis))
        .collect::<Vec<_>>();
    let moved = bend
        .outer
        .iter()
        .filter(|point| (dot2(sub2(**point, line), moving) - width).abs() <= TOLERANCE)
        .map(|point| dot2(sub2(*point, line), axis))
        .collect::<Vec<_>>();
    if fixed.len() < 2 || moved.len() < 2 {
        return Err(SketchedBentPanelError::NonPrismaticBend);
    }
    let range = |values: &[f32]| {
        (
            *values.iter().min_by(|a, b| a.total_cmp(b)).unwrap_or(&0.0),
            *values.iter().max_by(|a, b| a.total_cmp(b)).unwrap_or(&0.0),
        )
    };
    let (a0, a1) = range(&fixed);
    let (b0, b1) = range(&moved);
    if (a0 - b0).abs() > TOLERANCE || (a1 - b1).abs() > TOLERANCE || a1 - a0 <= TOLERANCE {
        return Err(SketchedBentPanelError::NonPrismaticBend);
    }
    Ok((a0, a1))
}

fn rotate(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let c = angle.cos();
    let s = angle.sin();
    value * c + axis.cross(value) * s + axis * axis.dot(value) * (1.0 - c)
}
fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > TOLERANCE).then(|| value / length)
}
fn unit2(value: [f32; 2]) -> Option<[f32; 2]> {
    let length = dot2(value, value).sqrt();
    (length.is_finite() && length > TOLERANCE).then(|| scale2(value, 1.0 / length))
}
fn distance_to_line(point: [f32; 2], origin: [f32; 2], normal: [f32; 2]) -> f32 {
    dot2(sub2(point, origin), normal).abs()
}
fn dot2(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn add2(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub2(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn scale2(a: [f32; 2], value: f32) -> [f32; 2] {
    [a[0] * value, a[1] * value]
}
