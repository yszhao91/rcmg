//! 持久根与公共稠密根的薄适配；v1读路径绝不升级作者或补持久字段。
use super::{DirectBodySourceError as Error, index, types::*, validate};
use alloc::vec::Vec;
use rcmg_topo::ExactTopologyEntity as Entity;
use rcmg_topo::exact_validation::{
    ExactBRepRootOwnership, ExactBRepRootPolicy, infer_exact_brep_roots,
    infer_exact_brep_roots_with_policy, validate_exact_brep_roots_with_policy,
};
use rcmg_topo::{BRepTopology, EdgeId, FaceId, LoopId, ShellId, VertexId};

pub(super) fn decode(
    source: &DirectBodySource,
    topology: &BRepTopology,
    index: &DirectBodyIndex,
) -> Result<ExactBRepRootOwnership, Error> {
    match source.version {
        LEGACY_DIRECT_BODY_SOURCE_VERSION => {
            if source.roots.is_some() {
                return Err(Error::InvalidRootEncoding("v1不能携带roots"));
            }
            // 先唯一旧验证：孤立物不能被infer入口收留。
            validate::brep(topology, source.tolerance)?;
            infer_exact_brep_roots(topology).map_err(Error::Roots)
        }
        DIRECT_BODY_SOURCE_VERSION
        | ANALYTIC_DIRECT_BODY_SOURCE_VERSION
        | NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION => {
            let roots = source
                .roots
                .as_ref()
                .ok_or(Error::InvalidRootEncoding("v2必须显式roots"))?;
            let dense = roots
                .iter()
                .map(|root| {
                    let at = index::locate(index, &root.id, root.kind)?;
                    Ok(match root.kind {
                        DirectBodyElementKind::Vertex => Entity::Vertex(VertexId(at)),
                        DirectBodyElementKind::Edge => Entity::Edge(EdgeId(at)),
                        DirectBodyElementKind::Loop => Entity::Loop(LoopId(at)),
                        DirectBodyElementKind::Face => Entity::Face(FaceId(at)),
                        DirectBodyElementKind::Shell => Entity::Shell(ShellId(at)),
                        DirectBodyElementKind::Solid => Entity::Solid(at),
                    })
                })
                .collect::<Result<Vec<_>, Error>>()?;
            let ownership = validate_exact_brep_roots_with_policy(
                topology,
                &dense,
                ExactBRepRootPolicy::AllowClosedShellRoots,
            )
            .map_err(Error::Roots)?;
            if direct_body_source_version_capabilities(source.version)?.analytic_curves {
                validate::analytic_with_roots(topology, source.tolerance, &ownership)?;
            } else {
                validate::with_roots(topology, source.tolerance, &ownership)?;
            }
            Ok(ownership)
        }
        other => Err(Error::UnsupportedVersion(other)),
    }
}

pub(super) fn stable(
    source: &DirectBodySource,
    roots: &[Entity],
) -> Result<Vec<DirectBodyElementRef>, Error> {
    roots
        .iter()
        .map(|&root| {
            use DirectBodyElementKind::*;
            let (kind, id) = match root {
                Entity::Vertex(at) => (Vertex, source.vertices.get(at.0).map(|v| &v.id)),
                Entity::Edge(at) => (Edge, source.edges.get(at.0).map(|v| &v.id)),
                Entity::Loop(at) => (Loop, source.loops.get(at.0).map(|v| &v.id)),
                Entity::Face(at) => (Face, source.faces.get(at.0).map(|v| &v.id)),
                Entity::Shell(at) => (Shell, source.shells.get(at.0).map(|v| &v.id)),
                Entity::Solid(at) => (Solid, source.solids.get(at).map(|v| &v.id)),
                _ => return Err(Error::InvalidRootEncoding("非几何子形不能作根")),
            };
            Ok(DirectBodyElementRef {
                kind,
                id: id.ok_or(Error::InvalidRootEncoding("根位置失效"))?.clone(),
            })
        })
        .collect()
}

/// v2/v3显式几何作者根；最大性/引用关系仍只有公共Topo正文。
pub(super) fn explicit_ownership(
    topology: &BRepTopology,
    roots: Option<&[Entity]>,
) -> Result<ExactBRepRootOwnership, Error> {
    let policy = ExactBRepRootPolicy::AllowClosedShellRoots;
    match roots {
        Some(roots) => validate_exact_brep_roots_with_policy(topology, roots, policy),
        None => infer_exact_brep_roots_with_policy(topology, policy),
    }
    .map_err(Error::Roots)
}

impl DirectBodySource {
    /// 显式生成升级候选，不在Deserialize/只读查询/普通保存中调用。
    /// 调用者必须经原Provider一次提交source/definition/doc revision与历史。
    pub fn upgraded_to_current(&self) -> Result<Self, Error> {
        let decoded = self.to_brep()?;
        if matches!(
            self.version,
            DIRECT_BODY_SOURCE_VERSION
                | ANALYTIC_DIRECT_BODY_SOURCE_VERSION
                | NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
        ) {
            return Ok(self.clone());
        }
        let mut candidate = self.clone();
        candidate.version = DIRECT_BODY_SOURCE_VERSION;
        candidate.roots = Some(stable(self, &decoded.roots)?);
        candidate.to_brep()?;
        Ok(candidate)
    }
}
