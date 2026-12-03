//! 已有平面闭环印刻；原Topo分裂器保留原壳/实体，不添加悬浮面。
use super::{DirectBodySourceError as Error, identity, index, profile, types::*};
use alloc::{string::String, vec, vec::Vec};
use rcmg_topo::FaceId;
pub(super) mod area;
pub(super) mod loop_split;

/// 在指定作者面的原生UV中画严格内部Line区域，创建可继续推拉的内侧面。
/// 曲面、触边、跨边界和未闭合开放链不属于首片能力；输入不包含实例TRS。
/// App必须先用其checked逆变换把镜像/非均匀实例命中点转成源局部，再投影本面UV。
/// 新孔环只分割原面形成内侧patch，印刻本身不删除原材料。
/// 接受一个合法开放壳或一个闭合实体；开放壳分成多面后不隐式支持局部拉伸。
pub fn imprint_planar_face(
    source: &DirectBodySource,
    face_id: &str,
    outer: &[[f32; 2]],
    holes: &[Vec<[f32; 2]>],
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    let mut decoded = source.to_brep()?;
    decoded.surface_edit_scope()?;
    let at = index::locate(&decoded.index, face_id, DirectBodyElementKind::Face)?;
    let topology = &decoded.topology;
    let open_shell =
        topology.solids.is_empty() && topology.shells.len() == 1 && !topology.shells[0].closed;
    if topology.solids.len() != 1 && !open_shell {
        return Err(Error::NotSinglePlanarBody);
    }
    let audit = area::PartitionAudit::new(topology, FaceId(at), source.tolerance)?;
    let plane = *source.faces[at]
        .plane()
        .ok_or(Error::UnsupportedGeometry("印刻目标不是Plane"))?;
    let region = profile::requested(&PlanarFaceRequest {
        plane,
        outer,
        holes,
        tolerance: source.tolerance,
    })?;
    let split = loop_split::split(
        &mut decoded.topology,
        FaceId(at),
        &region.outer,
        plane,
        source.tolerance,
    )?;
    let mut patches = vec![split.inside_face];
    for hole in &region.holes {
        let boundary = crate::exact_profile_orientation::canonical_loop(
            hole,
            true,
            super::validate::xyz(plane.origin),
            super::validate::xyz(plane.u_axis),
            super::validate::xyz(plane.v_axis),
            source.tolerance,
        )
        .map_err(Error::Kernel)?;
        patches.push(
            loop_split::split(
                &mut decoded.topology,
                split.inside_face,
                &boundary,
                plane,
                source.tolerance,
            )?
            .inside_face,
        );
    }
    audit.validate(
        &decoded.topology,
        core::iter::once(split.outside_face).chain(patches.iter().copied()),
    )?;
    let mut preserved = identity::old_slots(source)?;
    // 原面一分为多，旧稳定引用必须退休；Topo保留的稠密槽不是外部身份继承证书。
    preserved.remove(&(DirectBodyElementKind::Face, at));
    let next = identity::encode(source, &decoded.topology, &preserved, allocator)?;
    let primary_face = next.faces[split.inside_face.0].id.clone();
    let mut results = vec![DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: next.faces[split.outside_face.0].id.clone(),
    }];
    results.extend(patches.into_iter().map(|face| DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: next.faces[face.0].id.clone(),
    }));
    let evolution = identity::evolution(
        source,
        &next,
        vec![DirectBodyElementEvolution {
            source: DirectBodyElementRef {
                kind: DirectBodyElementKind::Face,
                id: face_id.into(),
            },
            results,
        }],
    );
    Ok(DirectBodyEditResult {
        source: next,
        evolution,
        primary_face,
    })
}

/// 兼容单闭体调用方的准入薄适配；分面算法只有`imprint_planar_face`一份。
pub fn imprint_solid_face(
    source: &DirectBodySource,
    face_id: &str,
    outer: &[[f32; 2]],
    holes: &[Vec<[f32; 2]>],
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyEditResult, Error> {
    if source.solids.len() != 1 {
        return Err(Error::NotSingleSolid);
    }
    imprint_planar_face(source, face_id, outer, holes, allocator)
}
