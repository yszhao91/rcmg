//! 一个目标根上的原推拉器；非参与显式根逐行保留后原子合回。
use super::{DirectBodySourceError as Error, identity, index, roots, types::*};
use alloc::{boxed::Box, string::String, vec, vec::Vec};
use rcmg_topo::FaceId;
mod names;
mod selection;
mod tables;

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Auto,
    Extrude,
    OpenPull,
    SolidPull,
}
pub(super) type Edit = DirectBodySolidEditResult;

/// 按目标Face真实根分派原修改器；整个源的其它Face/Solid不改变本笔语义。
pub fn pull_direct_body_face(
    source: &DirectBodySource,
    face: &str,
    distance: f32,
    allocate: &mut impl FnMut() -> String,
) -> Result<DirectBodySolidEditResult, Error> {
    apply(source, face, distance, allocate, Operation::Auto)
}

pub(super) fn single(edit: Edit) -> Result<DirectBodyEditResult, Error> {
    let [primary_face]: [String; 1] = edit
        .primary_faces
        .try_into()
        .map_err(|_| Error::InvalidTopology("单面推拉回执缺失唯一顶盖"))?;
    Ok(DirectBodyEditResult {
        source: edit.source,
        evolution: edit.evolution,
        primary_face,
    })
}

fn run(
    source: &DirectBodySource,
    decoded: DecodedDirectBody,
    face: &str,
    distance: f32,
    allocate: &mut impl FnMut() -> String,
    retained_vertices: &[String],
    operation: Operation,
) -> Result<Edit, Error> {
    // 调用方已完成完整Source decode与原工作根提取；不能只看target三条边授予严格路径。
    let linear_scope = decoded
        .topology
        .edges
        .iter()
        .all(|edge| matches!(edge.curve, rcmg_topo::CurveGeometry::Line { .. }))
        && decoded
            .topology
            .faces
            .iter()
            .all(|face| matches!(face.surface, rcmg_topo::SurfaceGeometry::Plane(_)));
    if linear_scope {
        run_with_boundary::<rcmg_mesh::CertifiedF32Boundary>(
            source,
            decoded,
            face,
            distance,
            allocate,
            retained_vertices,
            operation,
        )
    } else {
        run_with_boundary::<rcmg_mesh::MetricBoundary>(
            source,
            decoded,
            face,
            distance,
            allocate,
            retained_vertices,
            operation,
        )
    }
}

fn run_with_boundary<P: rcmg_mesh::PolygonBoundaryPolicy>(
    source: &DirectBodySource,
    decoded: DecodedDirectBody,
    face: &str,
    distance: f32,
    allocate: &mut impl FnMut() -> String,
    retained_vertices: &[String],
    operation: Operation,
) -> Result<Edit, Error> {
    let operation = if matches!(operation, Operation::Auto) {
        let target = decoded.surface_edit_target(FaceId(index::locate(
            &decoded.index,
            face,
            DirectBodyElementKind::Face,
        )?))?;
        if target.scope == super::surface_scope::DirectBodySurfaceEditScope::SingleSolid {
            Operation::SolidPull
        } else if target.face_count == 1 {
            Operation::Extrude
        } else {
            Operation::OpenPull
        }
    } else {
        operation
    };
    match operation {
        Operation::Extrude | Operation::OpenPull => {
            let edit = if matches!(operation, Operation::Extrude) {
                super::extrude::in_scope::<P>(
                    source,
                    decoded,
                    face,
                    distance,
                    allocate,
                    retained_vertices,
                )?
            } else {
                super::open_pull::in_scope::<P>(
                    source,
                    decoded,
                    face,
                    distance,
                    allocate,
                    retained_vertices,
                )?
            };
            Ok(Edit {
                source: edit.source,
                evolution: edit.evolution,
                primary_faces: vec![edit.primary_face],
            })
        }
        Operation::SolidPull => {
            super::pull::in_scope::<P>(source, decoded, face, distance, allocate, retained_vertices)
        }
        Operation::Auto => Err(Error::InvalidTopology("推拉工作域分派未收敛")),
    }
}

pub(super) fn apply(
    source: &DirectBodySource,
    face: &str,
    distance: f32,
    allocate: &mut impl FnMut() -> String,
    operation: Operation,
) -> Result<Edit, Error> {
    if !distance.is_finite() || distance.abs() <= source.tolerance {
        return Err(Error::InvalidDistance);
    }
    source_budget(source)?;
    let decoded = source.to_brep()?;
    if decoded.surface_edit_scope().is_ok() {
        // 单根也沿原临时名字事务收齐最终native表/预算，不提前消费外部持久ID。
        let mut names = names::TrialNames::new(source);
        let edit = run(
            source,
            decoded,
            face,
            distance,
            &mut || names.fresh(),
            &[],
            operation,
        )?;
        return finish(source, edit, allocate);
    }
    let at = FaceId(index::locate(
        &decoded.index,
        face,
        DirectBodyElementKind::Face,
    )?);
    let selected = selection::prepare(&decoded, at)?;
    let retained_vertices = selected
        .shared_vertices
        .iter()
        .map(|&at| source.vertices[at].id.clone())
        .collect::<Vec<_>>();
    let mut working = tables::project(source, &selected.work.report.map, &[selected.target.root])?;
    let remaining = tables::project(source, &selected.rest.report.map, &selected.rest_roots)?;
    let mut names = names::TrialNames::new(source);
    // 裸Face是合法真实作者。只在工作域加组织Shell，不造面、不改原V/E/pcurve。
    let synthetic_shell = if matches!(
        selected.target.root,
        rcmg_topo::ExactTopologyEntity::Face(_)
    ) {
        let id = names.fresh();
        working.shells.push(DirectBodyShell {
            id: id.clone(),
            faces: vec![face.into()],
            closed: false,
        });
        working.roots = Some(vec![DirectBodyElementRef {
            kind: DirectBodyElementKind::Shell,
            id: id.clone(),
        }]);
        Some(id)
    } else {
        None
    };
    let mut edit = run(
        &working,
        working.to_brep()?,
        face,
        distance,
        &mut || names.fresh(),
        &retained_vertices,
        operation,
    )?;
    if let Some(id) = synthetic_shell {
        // 工作组织Shell从未存在于原作者，不能写入公开演化的source引用。
        edit.evolution.modified.retain(|item| {
            !(item.source.kind == DirectBodyElementKind::Shell && item.source.id == id)
        });
    }
    // 原worker须以真实provenance保住所共享的原Vertex；缺失也必须拒绝，不能保两套重合点。
    let result_index = index::build(&edit.source)?;
    for &at in &selected.shared_vertices {
        let old = &source.vertices[at];
        let location = index::locate(&result_index, &old.id, DirectBodyElementKind::Vertex)
            .map_err(|_| Error::SurfaceWorkSharedTopology)?;
        let new = &edit.source.vertices[location];
        if old.position.map(f32::to_bits) != new.position.map(f32::to_bits)
            || old.tolerance.to_bits() != new.tolerance.to_bits()
        {
            return Err(Error::SurfaceWorkSharedTopology);
        }
    }
    let replacement_roots = edit
        .source
        .roots
        .clone()
        .ok_or(Error::InvalidRootEncoding("推拉结果缺少显式根"))?;
    let mut ordered = Vec::new();
    for (root, stable) in decoded
        .roots
        .iter()
        .zip(roots::stable(source, &decoded.roots)?)
    {
        if *root == selected.target.root {
            ordered.extend(replacement_roots.iter().cloned());
        } else {
            ordered.push(stable);
        }
    }
    edit.source = tables::merge(remaining, edit.source, ordered)?;
    finish(source, edit, allocate)
}

fn finish(
    source: &DirectBodySource,
    mut edit: Edit,
    allocate: &mut impl FnMut() -> String,
) -> Result<Edit, Error> {
    source_budget(&edit.source)?;
    edit.source.to_brep()?;
    let mapping = names::finish(source, &mut edit.source, allocate)?;
    names::result(&mut edit, &mapping);
    edit.evolution = identity::evolution(source, &edit.source, edit.evolution.modified);
    Ok(edit)
}

fn source_budget(source: &DirectBodySource) -> Result<(), Error> {
    let count = super::entry_count::source(source).map_err(|e| Error::SurfaceWork(Box::new(e)))?;
    if count > selection::MAX_ENTRIES {
        return Err(Error::SurfaceWork(Box::new(
            rcmg_topo::ExactCompactionError::Budget,
        )));
    }
    Ok(())
}

impl DecodedDirectBody {
    /// 目标Face的同一工作域资格；readonly/可见性仍由产品原Owner审核。
    pub fn certify_surface_face_pull(&self, face: FaceId, tolerance: f32) -> Result<(), Error> {
        selection::certify(self, face, tolerance)
    }
}
