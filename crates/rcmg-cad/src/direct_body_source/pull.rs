//! 同一闭体的面推拉：原精确挤出作为工具，正并集/负差集由唯一BRep布尔完成。
use super::{
    DirectBodySourceError as Error, canonical, extrude, identity, index, profile, types::*,
};
use crate::{BooleanOperandSide, ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation};
use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
use rcmg_topo::FaceId;
mod generated;
mod retained;

/// 沿源面的有效外法向推拉本实体；正值添加材料，负值切除材料。
/// 本合同不接世界距离：实例镜像不改变局部正负，App须用真实face frame换算。
/// 一次结果须仍为单一非空实体；分体/整件消除明确拒绝，不创建附加对象。
pub fn pull_solid_face(
    source: &DirectBodySource,
    face_id: &str,
    distance: f32,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodySolidEditResult, Error> {
    super::surface_work::apply(
        source,
        face_id,
        distance,
        allocator,
        super::surface_work::Operation::SolidPull,
    )
}

pub(super) fn in_scope<P: rcmg_mesh::PolygonBoundaryPolicy>(
    source: &DirectBodySource,
    decoded: super::DecodedDirectBody,
    face_id: &str,
    distance: f32,
    allocator: &mut impl FnMut() -> String,
    retained_vertices: &[String],
) -> Result<DirectBodySolidEditResult, Error> {
    if !distance.is_finite() || distance.abs() <= source.tolerance {
        return Err(Error::InvalidDistance);
    }
    decoded.surface_edit_scope()?;
    if decoded.topology.solids.len() != 1 {
        return Err(Error::NotSingleSolid);
    }
    let face = index::locate(&decoded.index, face_id, DirectBodyElementKind::Face)?;
    let prepared = profile::from_face::<P>(source, &decoded.topology, FaceId(face))?;
    let tool = extrude::build::<P>(
        &prepared,
        decoded.topology.faces[face].orientation,
        distance,
        source.tolerance,
    )?;
    let top = tool
        .regions
        .first()
        .ok_or(Error::NotSingleOpenFace)?
        .top_face;
    let options = ExactAnalyticBooleanPipelineOptions {
        geometric_tolerance: source.tolerance,
        ..Default::default()
    };
    let operation = if distance > 0.0 {
        ExactBooleanOperation::Union
    } else {
        ExactBooleanOperation::Difference
    };
    let mut result = crate::exact_brep_boolean::execute_brep_boolean_preserving_partitions(
        &decoded.topology,
        &tool.topology,
        operation,
        options,
    )
    .map_err(|error| Error::Boolean(Box::new(error)))?;
    if result.topology.solids.len() != 1 {
        return Err(Error::NotSingleSolid);
    }
    canonical::family_with_boundary::<P>(
        &mut result.topology,
        source.tolerance,
        direct_body_source_version_capabilities(source.version)?.analytic_curves,
    )?;
    // 同一本次Boolean已获证的完整圆侧壁frontier才规整；其它原裁剪/折痕保留原结果。
    let (result, healed_side) = generated::run(
        result,
        generated::Request {
            source,
            target: &decoded.topology,
            selected: FaceId(face),
            prepared: &prepared,
            tool: &tool,
            protected: retained_vertices,
            distance,
        },
    )?;
    // 只消费Boolean原复制/压实链的整行来源；无证据元素仍重新命名，不按坐标保名。
    let mut successors = BTreeMap::<usize, BTreeSet<usize>>::new();
    let mut primary = BTreeSet::new();
    for (next, sources) in result.face_sources.iter().enumerate() {
        for original in sources {
            match original.operand {
                BooleanOperandSide::Target => {
                    successors.entry(original.face.0).or_default().insert(next);
                }
                BooleanOperandSide::Tool if original.face == top => {
                    primary.insert(next);
                }
                _ => {}
            }
        }
    }
    let mut preserved = identity::Preserved::new();
    retained::insert(source, &result, &mut preserved)?;
    for (&original, results) in &successors {
        if results.len() == 1 {
            let next = *results.first().expect("已知唯一后继");
            let only_original = result.face_sources[next]
                .iter()
                .all(|item| item.operand == BooleanOperandSide::Target && item.face.0 == original);
            let certified_extension = healed_side == Some(original)
                && result.face_sources[next]
                    .iter()
                    .filter(|item| item.operand == BooleanOperandSide::Target)
                    .all(|item| item.face.0 == original);
            if only_original || certified_extension {
                let old = source
                    .faces
                    .get(original)
                    .ok_or(Error::InvalidTopology("布尔面谱系越界"))?;
                preserved.insert((DirectBodyElementKind::Face, next), old.id.clone());
            }
        }
    }
    if source.shells.len() == 1 && result.topology.shells.len() == 1 {
        preserved.insert(
            (DirectBodyElementKind::Shell, 0),
            source.shells[0].id.clone(),
        );
    }
    preserved.insert(
        (DirectBodyElementKind::Solid, 0),
        source.solids[0].id.clone(),
    );
    let next = identity::encode(source, &result.topology, &preserved, allocator)?;
    let modified = successors
        .into_iter()
        .map(|(old, results)| {
            let original = source
                .faces
                .get(old)
                .ok_or(Error::InvalidTopology("布尔面谱系越界"))?;
            Ok(DirectBodyElementEvolution {
                source: DirectBodyElementRef {
                    kind: DirectBodyElementKind::Face,
                    id: original.id.clone(),
                },
                results: results
                    .into_iter()
                    .map(|at| DirectBodyElementRef {
                        kind: DirectBodyElementKind::Face,
                        id: next.faces[at].id.clone(),
                    })
                    .collect(),
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let primary_faces = primary
        .into_iter()
        .map(|at| next.faces[at].id.clone())
        .collect();
    let evolution = identity::evolution(source, &next, modified);
    Ok(DirectBodySolidEditResult {
        source: next,
        evolution,
        primary_faces,
    })
}
