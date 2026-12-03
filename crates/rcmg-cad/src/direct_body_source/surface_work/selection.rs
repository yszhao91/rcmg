//! 目标根只做域资格投影；闭包提取/压实只有公共Topo一份正文。
use super::super::{DecodedDirectBody, DirectBodySourceError as Error, surface_scope::*};
use alloc::vec::Vec;
use rcmg_topo::exact_validation::ExactBRepRootPolicy;
use rcmg_topo::{ExactBRepExtraction, ExactCompactionMap, FaceId, extract_exact_brep_from_roots};

pub(super) const MAX_ENTRIES: usize = 100_000;
pub(super) struct Selection {
    pub target: DirectBodySurfaceTarget,
    pub shared_vertices: Vec<usize>,
    pub work: ExactBRepExtraction,
    pub rest: ExactBRepExtraction,
    pub rest_roots: Vec<rcmg_topo::ExactTopologyEntity>,
}

pub(super) fn prepare(decoded: &DecodedDirectBody, face: FaceId) -> Result<Selection, Error> {
    let target = decoded.surface_edit_target(face)?;
    let policy = ExactBRepRootPolicy::AllowClosedShellRoots;
    let work =
        extract_exact_brep_from_roots(&decoded.topology, &[target.root], policy, MAX_ENTRIES)
            .map_err(|e| Error::SurfaceWork(alloc::boxed::Box::new(e)))?;
    let rest_roots: Vec<rcmg_topo::ExactTopologyEntity> = decoded
        .roots
        .iter()
        .copied()
        .filter(|root| *root != target.root)
        .collect();
    let rest = extract_exact_brep_from_roots(&decoded.topology, &rest_roots, policy, MAX_ENTRIES)
        .map_err(|e| Error::SurfaceWork(alloc::boxed::Box::new(e)))?;
    let shared_vertices = work
        .report
        .map
        .vertices
        .iter()
        .zip(&rest.report.map.vertices)
        .enumerate()
        .filter(|(_, (a, b))| a.is_some() && b.is_some())
        .map(|(at, _)| at)
        .collect::<Vec<_>>();
    if shared_higher(&work.report.map, &rest.report.map)
        || (!shared_vertices.is_empty()
            && target.scope != DirectBodySurfaceEditScope::SingleOpenShell)
    {
        return Err(Error::SurfaceWorkSharedTopology);
    }
    Ok(Selection {
        target,
        shared_vertices,
        work,
        rest,
        rest_roots,
    })
}

fn overlaps<T>(a: &[Option<T>], b: &[Option<T>]) -> bool {
    a.iter().zip(b).any(|(a, b)| a.is_some() && b.is_some())
}
fn shared_higher(a: &ExactCompactionMap, b: &ExactCompactionMap) -> bool {
    overlaps(&a.edges, &b.edges)
        || overlaps(&a.loops, &b.loops)
        || overlaps(&a.faces, &b.faces)
        || overlaps(&a.shells, &b.shells)
        || overlaps(&a.solids, &b.solids)
}

/// 与提交共用工作域证书；不把只读资格变成另一个几何准入实现。
pub(super) fn certify(
    decoded: &DecodedDirectBody,
    face: FaceId,
    tolerance: f32,
) -> Result<(), Error> {
    super::super::validate::tolerance(tolerance)?;
    let original = decoded
        .topology
        .faces
        .get(face.0)
        .ok_or(Error::InvalidTopology("推拉目标面越界"))?;
    if !matches!(original.surface, rcmg_topo::SurfaceGeometry::Plane(_)) {
        return Err(Error::UnsupportedGeometry("推拉目标面不是Plane"));
    }
    if decoded.surface_edit_scope().is_ok() {
        if !decoded.topology.solids.is_empty() || decoded.topology.faces.len() == 1 {
            return Ok(());
        }
        return super::super::open_pull::certify_open_shell_face_context(
            &decoded.topology,
            face,
            tolerance,
        );
    }
    let selection = prepare(decoded, face)?;
    if selection.target.scope == DirectBodySurfaceEditScope::SingleSolid
        || selection.work.topology.faces.len() == 1
    {
        return Ok(());
    }
    let face = selection.work.report.map.faces[face.0]
        .ok_or(Error::InvalidTopology("推拉工作域缺失原选面"))?;
    super::super::open_pull::certify_open_shell_face_context(
        &selection.work.topology,
        face,
        tolerance,
    )
}
