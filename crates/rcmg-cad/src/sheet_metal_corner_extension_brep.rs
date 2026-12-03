//! 钣金法兰在角缝方向的局部解析材料延伸。
//!
//! 本模块只处理尚未与相邻法兰合并的独立法兰体。它从选定宽面找到位于名义
//! 角缝上的唯一端边，构造同厚度延伸棱柱，并在端部厚度面上执行拓扑焊接。

extern crate alloc;

use alloc::{format, string::String, vec, vec::Vec};
use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, FaceId, PCurveDomainOptions};

use crate::exact_face_join::join_brep_on_coincident_faces;
use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, extrude_exact_regions};

const TOLERANCE: f32 = 1.0e-5;

/// 延伸后的独立法兰体及来源拓扑演化。
#[derive(Debug, Clone)]
pub struct SheetMetalCornerExtensionResult {
    #[doc = "完成角部延伸后的拓扑。"] pub topology: BRepTopology,
    #[doc = "目标法兰原面到结果面的映射。"] pub target_face_map: Vec<(FaceId, FaceId)>,
    #[doc = "延伸工具原面到结果面的映射。"] pub extension_face_map: Vec<(FaceId, FaceId)>,
    #[doc = "延伸前目标法兰的末端边标识。"] pub original_terminal_edge: EdgeId,
}

/// 钣金角部精确延伸失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetMetalCornerExtensionError {
    #[doc = "输入参数或拓扑为空、退化或不一致。"] InvalidInput,
    #[doc = "指定法兰面不存在或不满足延伸条件。"] InvalidFace,
    #[doc = "未找到目标法兰的末端边。"] MissingTerminalEdge,
    #[doc = "存在多个候选末端边，无法唯一选择。"] AmbiguousTerminalEdge,
    #[doc = "未找到法兰连接面。"] MissingConnectionFace,
    #[doc = "存在多个候选连接面，无法唯一选择。"] AmbiguousConnectionFace,
    #[doc = "延伸工具体拉伸失败。"] Extrude,
    #[doc = "延伸工具体未生成预期连接面。"] MissingToolConnection,
    #[doc = "延伸工具体与目标法兰连接失败。"] Join,
}

impl fmt::Display for SheetMetalCornerExtensionError {
    fn fmt(&self, formatter:&mut fmt::Formatter<'_>)->fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput=>"法兰角部延伸输入无效",
            Self::InvalidFace=>"法兰角部延伸要求有效解析平面宽面",
            Self::MissingTerminalEdge=>"法兰宽面在名义角缝上没有端边",
            Self::AmbiguousTerminalEdge=>"法兰宽面在名义角缝上存在多条候选端边",
            Self::MissingConnectionFace=>"法兰端边缺少厚度连接面",
            Self::AmbiguousConnectionFace=>"法兰端边对应多个厚度连接面",
            Self::Extrude=>"法兰角部延伸棱柱构造失败",
            Self::MissingToolConnection=>"延伸棱柱缺少端部连接面",
            Self::Join=>"法兰与角部延伸材料无法精确焊接",
        })
    }
}

impl std::error::Error for SheetMetalCornerExtensionError {}

/// 沿 `extension_direction` 把法兰名义端边延伸指定长度。
#[allow(clippy::too_many_arguments)]
pub fn extend_sheet_metal_flange_corner(
    topology:&BRepTopology,
    broad_face:FaceId,
    seam_point:XYZ<f32>,
    seam_direction:XYZ<f32>,
    extension_direction:XYZ<f32>,
    extension_length:f32,
    thickness:f32,
    source_prefix:&str,
) -> Result<SheetMetalCornerExtensionResult,SheetMetalCornerExtensionError> {
    validate(topology,broad_face,seam_point,seam_direction,extension_direction,extension_length,thickness)?;
    let seam=unit(seam_direction).ok_or(SheetMetalCornerExtensionError::InvalidInput)?;
    let mut extension=extension_direction-seam*extension_direction.dot(seam);
    extension=unit(extension).ok_or(SheetMetalCornerExtensionError::InvalidInput)?;
    let terminal=terminal_edge(topology,broad_face,seam_point,seam)?;
    let connection=connection_face(topology,broad_face,terminal)?;
    let edge=&topology.edges[terminal.0];
    let mut start=topology.vertices[edge.start_vertex.0].point;
    let mut end=topology.vertices[edge.end_vertex.0].point;
    let probe=crate::probe_analytic_face(topology,broad_face,PCurveDomainOptions::default())
        .map_err(|_|SheetMetalCornerExtensionError::InvalidFace)?;
    let extrusion=probe.outward_normal*-thickness;
    if (end-start).cross(extension).dot(extrusion)<0.0{core::mem::swap(&mut start,&mut end);}
    let far_end=end+extension*extension_length;
    let far_start=start+extension*extension_length;
    let points=[start,end,far_end,far_start];
    let roles=["connection","end_side","outer","start_side"];
    let edges=(0..4).map(|index|profile_edge(
        format!("{source_prefix}/{}",roles[index]),points[index],points[(index+1)%4],
    )).collect();
    let region=ExactProfileRegion{
        source_name:format!("{source_prefix}/region"),
        outer:ExactProfileLoop{source_name:format!("{source_prefix}/outline"),edges},
        holes:vec![],
    };
    let tool=extrude_exact_regions(
        &[region],start,unit(end-start).ok_or(SheetMetalCornerExtensionError::InvalidInput)?,
        extension,extrusion,TOLERANCE,
    ).map_err(|_|SheetMetalCornerExtensionError::Extrude)?;
    let tool_connection=tool.edges.iter().find(|item|item.source_name.ends_with("/connection"))
        .map(|item|item.side_face).ok_or(SheetMetalCornerExtensionError::MissingToolConnection)?;
    let joined=join_brep_on_coincident_faces(
        topology,connection,&tool.topology,tool_connection,TOLERANCE,
    ).map_err(|_|SheetMetalCornerExtensionError::Join)?;
    Ok(SheetMetalCornerExtensionResult{
        topology:joined.topology,
        target_face_map:joined.target_faces,
        extension_face_map:joined.tool_faces,
        original_terminal_edge:terminal,
    })
}

fn terminal_edge(
    topology:&BRepTopology,face_id:FaceId,seam_point:XYZ<f32>,seam:XYZ<f32>,
)->Result<EdgeId,SheetMetalCornerExtensionError>{
    let face=&topology.faces[face_id.0];let loop_item=&topology.loops[face.outer_loop.0];
    let candidates=loop_item.edges.iter().filter_map(|item|{
        let edge=&topology.edges[item.edge_id.0];
        if !matches!(&edge.curve,CurveGeometry::Line{..}){return None;}
        let a=topology.vertices[edge.start_vertex.0].point;let b=topology.vertices[edge.end_vertex.0].point;
        let line_distance=|point:XYZ<f32>|{let delta=point-seam_point;(delta-seam*delta.dot(seam)).length()};
        (line_distance(a)<=TOLERANCE&&line_distance(b)<=TOLERANCE
            &&unit(b-a).is_some_and(|direction|direction.dot(seam).abs()>=1.0-TOLERANCE)).then_some(item.edge_id)
    }).collect::<Vec<_>>();
    match candidates.as_slice(){[edge]=>Ok(*edge),[]=>Err(SheetMetalCornerExtensionError::MissingTerminalEdge),_=>Err(SheetMetalCornerExtensionError::AmbiguousTerminalEdge)}
}

fn connection_face(topology:&BRepTopology,broad:FaceId,edge:EdgeId)->Result<FaceId,SheetMetalCornerExtensionError>{
    let candidates=topology.faces.iter().filter(|face|face.id!=broad&&face_uses(topology,face.id,edge)).map(|face|face.id).collect::<Vec<_>>();
    match candidates.as_slice(){[face]=>Ok(*face),[]=>Err(SheetMetalCornerExtensionError::MissingConnectionFace),_=>Err(SheetMetalCornerExtensionError::AmbiguousConnectionFace)}
}
fn face_uses(topology:&BRepTopology,face:FaceId,edge:EdgeId)->bool{let item=&topology.faces[face.0];core::iter::once(item.outer_loop).chain(item.inner_loops.iter().copied()).any(|loop_id|topology.loops[loop_id.0].edges.iter().any(|use_|use_.edge_id==edge))}
fn profile_edge(source_name:String,start:XYZ<f32>,end:XYZ<f32>)->ExactProfileEdge{ExactProfileEdge{source_name,start,end,curve:CurveGeometry::Line{start,end},parameter_range:(0.0,1.0)}}
fn validate(topology:&BRepTopology,face:FaceId,a:XYZ<f32>,b:XYZ<f32>,c:XYZ<f32>,length:f32,thickness:f32)->Result<(),SheetMetalCornerExtensionError>{if topology.validate().is_err()||topology.solids.len()!=1||topology.faces.get(face.0).is_none()||![a,b,c].into_iter().all(finite)||!length.is_finite()||length<=TOLERANCE||!thickness.is_finite()||thickness<=TOLERANCE{Err(SheetMetalCornerExtensionError::InvalidInput)}else{Ok(())}}
fn finite(value:XYZ<f32>)->bool{value.x.is_finite()&&value.y.is_finite()&&value.z.is_finite()}
fn unit(value:XYZ<f32>)->Option<XYZ<f32>>{let length=value.length();(length.is_finite()&&length>TOLERANCE).then(||value/length)}
