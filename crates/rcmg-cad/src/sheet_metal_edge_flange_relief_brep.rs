//! 带端部释放槽的边线法兰连续精确 B-Rep。

mod profile;

use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

use crate::exact_face_join::join_brep_on_coincident_faces;
use crate::sheet_metal::SheetMetalRule;
use crate::sheet_metal_bend::{
    BendLineReference, SketchedBendDefinition, SketchedBendInput, calculate_sketched_bend,
};
use crate::sheet_metal_bend_brep::build_sketched_bend_brep;
use crate::sheet_metal_edge_flange::EdgeFlangeLayout;
use crate::sheet_metal_panel_partition::{
    FlatBendStrip, partition_flat_panel_by_bend_strip_with_cutouts,
};
use crate::sheet_metal_relief::{BendReliefInput, calculate_bend_reliefs};
use crate::{ExactExtrudeResult, extrude_exact_regions};

const TOLERANCE: f32 = 1.0e-5;

/// 带释放槽法兰实体及其上游连接信息。
#[derive(Debug, Clone)]
pub struct EdgeFlangeReliefBRep {
    #[doc = "包含端部卸料槽的完整边法兰拓扑。"] pub topology: BRepTopology,
    #[doc = "结果中连接基板的法兰端面。"] pub base_connection_face: FaceId,
    /// 移动法兰厚度外侧宽面，可用于后续端部延伸和转角处理。
    pub flange_broad_face: FaceId,
    #[doc = "去除卸料槽后保留的轴向参数区间。"] pub retained_axis_range: [f32; 2],
    #[doc = "施加卸料槽前法兰的轴向总长度。"] pub original_axis_length: f32,
}

/// 带卸料槽边法兰的精确构造失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeFlangeReliefBRepError {
    #[doc = "边法兰布局或局部坐标系无效。"] InvalidLayout,
    #[doc = "卸料槽轮廓计算失败。"] Relief,
    #[doc = "法兰平面区域分割失败。"] Partition,
    #[doc = "分割产生多个不允许的独立材料区域。"] MultipleRegions,
    #[doc = "法兰平面区域精确拉伸失败。"] Extrude,
    #[doc = "折弯带精确构造失败。"] Bend,
    #[doc = "结果中未找到预期的连接面。"] MissingConnection,
    #[doc = "基板、折弯带与法兰体连接失败。"] Join,
}

impl fmt::Display for EdgeFlangeReliefBRepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLayout => "边线法兰布局退化",
            Self::Relief => "边线法兰释放槽布局失败",
            Self::Partition => "边线法兰释放槽无法形成有效材料分区",
            Self::MultipleRegions => "释放槽使边线法兰产生不支持的断开区域",
            Self::Extrude => "带释放槽移动法兰精确拉伸失败",
            Self::Bend => "边线法兰解析折弯带构造失败",
            Self::MissingConnection => "边线法兰缺少唯一切线连接面",
            Self::Join => "移动法兰与解析折弯带无法焊接",
        })
    }
}

impl std::error::Error for EdgeFlangeReliefBRepError {}

/// 构造中部解析折弯带与两端带缺口移动法兰组成的连续实体。
pub fn build_edge_flange_relief_brep(
    source_prefix: &str,
    layout: &EdgeFlangeLayout,
    rule: SheetMetalRule,
) -> Result<EdgeFlangeReliefBRep, EdgeFlangeReliefBRepError> {
    rule.validate().map_err(|_| EdgeFlangeReliefBRepError::InvalidLayout)?;
    let axis_vector = layout.axis_end - layout.axis_start;
    let width = axis_vector.length();
    let axis = unit(axis_vector).ok_or(EdgeFlangeReliefBRepError::InvalidLayout)?;
    let angle = layout.flat_pattern.angle_radians;
    let flat_direction = rotate(layout.flange_direction, axis, -angle);
    let definition = SketchedBendDefinition {
        bend_angle_radians: angle,
        inside_radius: rule.default_inside_radius,
        thickness: rule.thickness,
        k_factor: rule.k_factor,
        line_reference: BendLineReference::FixedTangent,
    };
    let full = calculate_sketched_bend(
        SketchedBendInput {
            bend_line_start: layout.axis_start,
            bend_line_end: layout.axis_end,
            sheet_normal: layout.base_normal,
            moving_side_direction: flat_direction,
        },
        definition,
    ).map_err(|_| EdgeFlangeReliefBRepError::InvalidLayout)?;
    let relief = calculate_bend_reliefs(BendReliefInput {
        bend_span: [0.0, width],
        bend_zone: [0.0, full.bend_allowance],
        rule,
    }).map_err(|_| EdgeFlangeReliefBRepError::Relief)?;
    let fixed_stub = rule.relief_depth.max(rule.thickness);
    let loops = vec![vec![
        [0.0, -fixed_stub], [width, -fixed_stub],
        [width, full.bend_allowance + layout.tangent_length],
        [0.0, full.bend_allowance + layout.tangent_length],
    ]];
    let cutouts = relief.profiles.iter().map(|item| item.boundary.clone()).collect::<Vec<_>>();
    let partition = partition_flat_panel_by_bend_strip_with_cutouts(
        &loops,
        FlatBendStrip {
            fixed_tangent_start: [0.0, 0.0], fixed_tangent_end: [width, 0.0],
            moving_tangent_start: [0.0, full.bend_allowance],
            moving_tangent_end: [width, full.bend_allowance],
            moving_side_direction: [0.0, 1.0],
        },
        &cutouts,
        TOLERANCE,
    ).map_err(|_| EdgeFlangeReliefBRepError::Partition)?;
    let [_] = partition.fixed_regions.as_slice() else {
        return Err(EdgeFlangeReliefBRepError::MultipleRegions);
    };
    let [_] = partition.bend_regions.as_slice() else {
        return Err(EdgeFlangeReliefBRepError::MultipleRegions);
    };
    let [moving] = partition.moving_regions.as_slice() else {
        return Err(EdgeFlangeReliefBRepError::MultipleRegions);
    };
    let effective = calculate_sketched_bend(
        SketchedBendInput {
            bend_line_start: layout.axis_start + axis * relief.retained_axis_range[0],
            bend_line_end: layout.axis_start + axis * relief.retained_axis_range[1],
            sheet_normal: layout.base_normal,
            moving_side_direction: flat_direction,
        },
        definition,
    ).map_err(|_| EdgeFlangeReliefBRepError::InvalidLayout)?;
    let flat_world = |point:[f32;2]| {
        full.fixed_tangent_start + axis * point[0] + flat_direction * point[1]
    };
    let formed = |point:XYZ<f32>| effective.moving_formed_tangent_start
        + rotate(point - effective.moving_flat_tangent_start, axis, angle);
    let radial = unit(effective.moving_formed_tangent_start - effective.bend_center_axis_start)
        .ok_or(EdgeFlangeReliefBRepError::InvalidLayout)?;
    let base_offset = -rule.k_factor * rule.thickness;
    let connection_y = full.bend_allowance;
    let moving_profile = profile::region(
        moving,
        |point| formed(flat_world(point)) + radial * base_offset,
        |a, b| (a[1] - connection_y).abs() <= TOLERANCE
            && (b[1] - connection_y).abs() <= TOLERANCE,
    );
    let moving_solid = extrude_exact_regions(
        &[moving_profile], formed(full.fixed_tangent_start) + radial * base_offset,
        rotate(axis, axis, angle), rotate(flat_direction, axis, angle),
        radial * rule.thickness, TOLERANCE,
    ).map_err(|_| EdgeFlangeReliefBRepError::Extrude)?;
    let bend_solid = build_sketched_bend_brep(source_prefix, &effective, rule)
        .map_err(|_| EdgeFlangeReliefBRepError::Bend)?;
    assemble(bend_solid, moving_solid, relief.retained_axis_range, width)
}

fn assemble(
    bend: ExactExtrudeResult,
    moving: ExactExtrudeResult,
    retained_axis_range: [f32; 2],
    original_axis_length: f32,
) -> Result<EdgeFlangeReliefBRep, EdgeFlangeReliefBRepError> {
    let fixed = unique_side(&bend, "/fixed_connection")?;
    let bend_moving = unique_side(&bend, "/moving_connection")?;
    let flange_moving = unique_side(&moving, "/connection")?;
    let moving_broad = moving.regions.first()
        .map(|region| region.top_face)
        .ok_or(EdgeFlangeReliefBRepError::MissingConnection)?;
    let joined = join_brep_on_coincident_faces(
        &bend.topology, bend_moving, &moving.topology, flange_moving, TOLERANCE,
    ).map_err(|_| EdgeFlangeReliefBRepError::Join)?;
    let base_connection_face = joined.target_faces.iter()
        .find(|(source, _)| *source == fixed)
        .map(|(_, result)| *result)
        .ok_or(EdgeFlangeReliefBRepError::MissingConnection)?;
    let flange_broad_face = joined.tool_faces.iter()
        .find(|(source, _)| *source == moving_broad)
        .map(|(_, result)| *result)
        .ok_or(EdgeFlangeReliefBRepError::MissingConnection)?;
    Ok(EdgeFlangeReliefBRep {
        topology: joined.topology,
        base_connection_face,
        flange_broad_face,
        retained_axis_range,
        original_axis_length,
    })
}

fn unique_side(result:&ExactExtrudeResult,suffix:&str)->Result<FaceId,EdgeFlangeReliefBRepError>{let faces=result.edges.iter().filter(|item|item.source_name.ends_with(suffix)).map(|item|item.side_face).collect::<Vec<_>>();if faces.len()==1{Ok(faces[0])}else{Err(EdgeFlangeReliefBRepError::MissingConnection)}}
fn unit(value:XYZ<f32>)->Option<XYZ<f32>>{let length=value.length();(length.is_finite()&&length>TOLERANCE).then(||value/length)}
fn rotate(value:XYZ<f32>,axis:XYZ<f32>,angle:f32)->XYZ<f32>{let c=angle.cos();let s=angle.sin();value*c+axis.cross(value)*s+axis*axis.dot(value)*(1.0-c)}
