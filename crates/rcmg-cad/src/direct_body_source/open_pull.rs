//! 开放壳局部推拉：原精确挤出侧面/顶盖替换目标面，原缝合器保留同壳其它面。
use super::{DirectBodySourceError as Error, extrude, identity, index, profile, types::*};
use crate::exact_brep_sewing::{ExactBRepSewingInput, ExactBRepSewingOptions};
use alloc::{string::String, vec, vec::Vec};
use rcmg_topo::{FaceId, ShellId};

mod eligibility;
mod lineage;
mod repartition;
mod sewing;
pub(super) use eligibility::certify_open_shell_face_context;
pub use eligibility::certify_open_shell_face_pull;

/// 在同一开放壳内沿目标面实际法向作有向推拉，不生成底盖、不丢弃其它面。
/// Line/Plane壳按本笔有向扫掠认证；包围盒重叠/未知不视作无碰撞。
/// 单独开放面的首次成闭体仍使用`extrude_open_face`，本入口不偷换该语义。
pub fn pull_open_shell_face(
    source: &DirectBodySource,
    face_id: &str,
    distance: f32,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    super::surface_work::single(super::surface_work::apply(
        source,
        face_id,
        distance,
        allocator,
        super::surface_work::Operation::OpenPull,
    )?)
}

pub(super) fn in_scope<P: rcmg_mesh::PolygonBoundaryPolicy>(
    source: &DirectBodySource,
    decoded: super::DecodedDirectBody,
    face_id: &str,
    distance: f32,
    allocator: &mut impl FnMut() -> String,
    retained_vertices: &[String],
) -> Result<DirectBodyEditResult, Error> {
    if !distance.is_finite() || distance.abs() <= source.tolerance {
        return Err(Error::InvalidDistance);
    }
    decoded.surface_edit_scope()?;
    let at = index::locate(&decoded.index, face_id, DirectBodyElementKind::Face)?;
    let topology = &decoded.topology;
    let context = eligibility::prepare(topology, FaceId(at), source.tolerance)?;
    let prepared = profile::from_face::<P>(source, topology, FaceId(at))?;
    let extruded = extrude::build::<P>(
        &prepared,
        topology.faces[at].orientation,
        distance,
        source.tolerance,
    )?;
    match context.certify_sweep(&extruded.topology, distance) {
        Ok(()) => {}
        Err(Error::OpenShellPullUnsupported(_)) if P::CERTIFIED_F32 => {
            let plan = repartition::prepare(
                &decoded,
                &prepared,
                &extruded,
                FaceId(at),
                source.tolerance,
                &context,
                distance,
            )?
            .ok_or(Error::OpenShellPullUnsupported(
                "扫掠拒绝且没有完整相反侧壁覆盖证书",
            ))?;
            context.certify_repartition(&extruded.topology, distance, &plan)?;
            return repartition::run(
                source,
                &decoded,
                &prepared,
                &extruded,
                FaceId(at),
                plan,
                allocator,
            );
        }
        Err(error) => return Err(error),
    }
    if P::CERTIFIED_F32 {
        let request = repartition::extension::Request {
            source,
            decoded: &decoded,
            prepared: &prepared,
            extruded: &extruded,
            selected: FaceId(at),
            protected: retained_vertices,
        };
        match repartition::extension::prepare(&request, &context, distance)? {
            repartition::extension::Admission::Ready(plan) => {
                return repartition::extension::run(request, plan, allocator);
            }
            repartition::extension::Admission::NotApplied(reason) => reason.trace(),
        }
    }
    let region = extruded
        .regions
        .first()
        .ok_or(Error::InvalidTopology("挤出来源缺少区域"))?;
    let mut generated = vec![region.top_face];
    generated.extend(extruded.edges.iter().map(|edge| edge.side_face));
    let mut sewn = sewing::run::<P>(
        &[
            ExactBRepSewingInput {
                source_name: "original",
                topology,
                faces: topology.shells[0]
                    .faces
                    .iter()
                    .copied()
                    .filter(|face| face.0 != at)
                    .collect(),
            },
            ExactBRepSewingInput {
                source_name: "extrusion",
                topology: &extruded.topology,
                faces: generated,
            },
        ],
        ExactBRepSewingOptions {
            tolerance: source.tolerance,
            require_closed: false,
            create_solids: false,
        },
        &decoded,
        &prepared,
        &extruded,
    )?;
    if sewn.shells.len() != 1
        || sewn.shells[0].closed
        || !sewn.topology.solids.is_empty()
        || sewn.shells[0].shell != ShellId(0)
    {
        return Err(Error::NotSingleOpenShell);
    }
    let (preserved, primary_at, loop_changes) =
        lineage::map(source, &decoded, &prepared, &extruded, &sewn)?;
    lineage::restore_unchanged_vertex_precision(source, &decoded, &mut sewn.topology, &preserved)?;
    // 原typed lineage确认位置未变后恢复作者精度，再在持久ID前复用完整Codec准入。
    let ownership = super::roots::explicit_ownership(&sewn.topology, None)?;
    if direct_body_source_version_capabilities(source.version)?.analytic_curves {
        super::validate::analytic_with_roots(&sewn.topology, source.tolerance, &ownership)?;
    } else {
        super::validate::with_roots(&sewn.topology, source.tolerance, &ownership)?;
    }
    let next = identity::encode(source, &sewn.topology, &preserved, allocator)?;
    let primary_face = next.faces[primary_at.0].id.clone();
    let mut modified = vec![DirectBodyElementEvolution {
        source: DirectBodyElementRef {
            kind: DirectBodyElementKind::Face,
            id: face_id.into(),
        },
        results: vec![DirectBodyElementRef {
            kind: DirectBodyElementKind::Face,
            id: primary_face.clone(),
        }],
    }];
    modified.extend(
        loop_changes
            .into_iter()
            .map(|(old, target)| DirectBodyElementEvolution {
                source: DirectBodyElementRef {
                    kind: DirectBodyElementKind::Loop,
                    id: old,
                },
                results: vec![DirectBodyElementRef {
                    kind: DirectBodyElementKind::Loop,
                    id: next.loops[target.0].id.clone(),
                }],
            }),
    );
    let evolution = identity::evolution(source, &next, modified);
    Ok(DirectBodyEditResult {
        source: next,
        evolution,
        primary_face,
    })
}
