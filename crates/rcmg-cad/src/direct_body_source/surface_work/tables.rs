//! 稳定来源表按公共映射薄投影；未参与行保持原值，不重新编码几何。
use super::super::{DirectBodySourceError as Error, roots, types::*};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_topo::{ExactCompactionMap, ExactTopologyEntity};

fn rows<T: Clone, U>(source: &[T], map: &[Option<U>]) -> Vec<T> {
    source
        .iter()
        .zip(map)
        .filter(|(_, slot)| slot.is_some())
        .map(|(row, _)| row.clone())
        .collect()
}

pub(super) fn project(
    source: &DirectBodySource,
    map: &ExactCompactionMap,
    selected: &[ExactTopologyEntity],
) -> Result<DirectBodySource, Error> {
    let mut result = DirectBodySource {
        version: source.version,
        tolerance: source.tolerance,
        vertices: rows(&source.vertices, &map.vertices),
        edges: rows(&source.edges, &map.edges),
        loops: rows(&source.loops, &map.loops),
        faces: rows(&source.faces, &map.faces),
        shells: rows(&source.shells, &map.shells),
        solids: rows(&source.solids, &map.solids),
        pcurves: rows(&source.pcurves, &map.pcurves),
        roots: None,
        analytic_curves: None,
        plane_supports: None,
        planar_vertex_parameters: None,
        planar_edge_parameters: None,
    };
    if source.version != LEGACY_DIRECT_BODY_SOURCE_VERSION {
        result.roots = Some(roots::stable(source, selected)?);
    }
    if let Some(supports) = &source.analytic_curves {
        let mut used = BTreeSet::new();
        for edge in &result.edges {
            if let DirectBodyEdgeGeometry::CircularArc { curve_id } = &edge.geometry {
                used.insert(curve_id.as_str());
            }
        }
        for face in &result.faces {
            if let DirectBodyFaceSurface::CurveExtrusion { curve_id, .. } = &face.surface {
                used.insert(curve_id.as_str());
            }
        }
        result.analytic_curves = Some(
            supports
                .iter()
                .filter(|s| used.contains(s.id.as_str()))
                .cloned()
                .collect(),
        );
    }
    super::super::identity::native::project(source, &mut result)?;
    Ok(result)
}

pub(super) fn merge(
    mut rest: DirectBodySource,
    mut work: DirectBodySource,
    ordered_roots: Vec<DirectBodyElementRef>,
) -> Result<DirectBodySource, Error> {
    rest.version = work
        .version
        .max(rest.version)
        .max(DIRECT_BODY_SOURCE_VERSION);
    merge_vertices(&mut rest.vertices, work.vertices)?;
    rest.edges.append(&mut work.edges);
    rest.loops.append(&mut work.loops);
    rest.faces.append(&mut work.faces);
    rest.shells.append(&mut work.shells);
    rest.solids.append(&mut work.solids);
    rest.pcurves.append(&mut work.pcurves);
    rest.roots = Some(ordered_roots);
    if direct_body_source_version_capabilities(rest.version)?.analytic_curves {
        let supports = rest.analytic_curves.get_or_insert_with(Vec::new);
        let mut slots = supports
            .iter()
            .enumerate()
            .map(|(at, support)| (support.id.clone(), at))
            .collect::<BTreeMap<_, _>>();
        for support in work.analytic_curves.into_iter().flatten() {
            if let Some(&at) = slots.get(&support.id) {
                let old = &supports[at];
                if *old != support {
                    return Err(Error::InvalidStableId(support.id));
                }
            } else {
                slots.insert(support.id.clone(), supports.len());
                supports.push(support);
            }
        }
    }
    super::super::identity::native::merge(
        &mut rest,
        work.plane_supports,
        work.planar_vertex_parameters,
        work.planar_edge_parameters,
    )?;
    Ok(rest)
}

/// 只合用已证同一稳定身份且原行完全一致的Vertex；不是空间去重。
fn merge_vertices(
    rest: &mut Vec<DirectBodyVertex>,
    work: Vec<DirectBodyVertex>,
) -> Result<(), Error> {
    let mut slots = rest
        .iter()
        .enumerate()
        .map(|(at, v)| (v.id.clone(), at))
        .collect::<BTreeMap<_, _>>();
    for vertex in work {
        if let Some(&at) = slots.get(&vertex.id) {
            if rest[at] != vertex {
                return Err(Error::SurfaceWorkSharedTopology);
            }
        } else {
            slots.insert(vertex.id.clone(), rest.len());
            rest.push(vertex);
        }
    }
    Ok(())
}
