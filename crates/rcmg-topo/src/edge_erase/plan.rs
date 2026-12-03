use super::{shells, types::*, walk};
use crate::{BRepTopology, EdgeId, FaceId, FaceOrientation, SurfaceGeometry};
use BRepEdgeEraseError as Error;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};
use rcmg_core::disjoint_set::DisjointSet;

/// 原子计划任意原生边的擦除；曲线形状不决定删除资格。
///
/// 前置条件是调用者已完成原BRep及面域几何验证。仅删除的同向共面边
/// 连通原面域；边界边/非共面边使相邻域失效。未闭合残线保留为根。
/// budget计源表与全部关联；并查集/半边遍历O(N log N)，不逐目标复制模型。
pub fn plan_brep_edge_erase(
    t: &BRepTopology,
    selected: &[EdgeId],
    budget: usize,
) -> Result<BRepEdgeErasePlan, Error> {
    if selected.is_empty() {
        return Err(Error::EmptySelection);
    }
    with_invalid_faces(t, selected, &BTreeSet::new(), budget)
}
/// 同一删边/壳分区正文；强制退役面不能通过合面复活。
pub(super) fn with_invalid_faces(
    t: &BRepTopology,
    selected: &[EdgeId],
    invalid_faces: &BTreeSet<FaceId>,
    budget: usize,
) -> Result<BRepEdgeErasePlan, Error> {
    let count = [
        t.vertices.len(),
        t.edges.len(),
        t.loops.len(),
        t.faces.len(),
        t.shells.len(),
        t.solids.len(),
        t.pcurves.len(),
    ]
    .into_iter()
    .chain(t.loops.iter().map(|x| x.edges.len()))
    .chain(t.faces.iter().map(|x| x.inner_loops.len()))
    .chain(t.shells.iter().map(|x| x.faces.len()))
    .chain(t.solids.iter().map(|x| x.inner_shells.len()))
    .try_fold(0usize, |a, b| a.checked_add(b))
    .ok_or(Error::Budget)?;
    if count > budget || selected.len() > budget {
        return Err(Error::Budget);
    }
    t.validate().map_err(|_| Error::InvalidTopology)?;
    let selected = selected.iter().copied().collect::<BTreeSet<_>>();
    if selected.iter().any(|e| e.0 >= t.edges.len())
        || invalid_faces.iter().any(|f| f.0 >= t.faces.len())
    {
        return Err(Error::InvalidTopology);
    }
    let mut owners = vec![None; t.faces.len()];
    for (s, shell) in t.shells.iter().enumerate() {
        for f in &shell.faces {
            if owners[f.0].replace(s).is_some() {
                return Err(Error::InvalidTopology);
            }
        }
    }
    let darts = walk::Darts::build(t)?;
    let mut groups = DisjointSet::with_len(t.faces.len());
    let mut invalid = invalid_faces.iter().map(|f| f.0).collect::<BTreeSet<_>>();
    let mut winding = BTreeMap::new();
    for edge in &selected {
        match darts.by_edge[edge.0].as_slice() {
            [] => {}
            [a, b]
                if darts.items[*a].face != darts.items[*b].face
                    && !invalid_faces.contains(&FaceId(darts.items[*a].face))
                    && !invalid_faces.contains(&FaceId(darts.items[*b].face))
                    && owners[darts.items[*a].face] == owners[darts.items[*b].face]
                    && darts.items[*a].edge.orientation != darts.items[*b].edge.orientation
                    && compatible(t, darts.items[*a].face, darts.items[*b].face, &mut winding)? =>
            {
                groups
                    .union(darts.items[*a].face, darts.items[*b].face)
                    .map_err(|_| Error::InvalidTopology)?;
            }
            uses => {
                invalid.extend(uses.iter().map(|i| darts.items[*i].face));
            }
        }
    }
    let mut members: BTreeMap<usize, Vec<FaceId>> = BTreeMap::new();
    for f in 0..t.faces.len() {
        members
            .entry(groups.find(f).map_err(|_| Error::InvalidTopology)?)
            .or_default()
            .push(FaceId(f));
    }
    let mut workspace = walk::Workspace::new(darts.items.len());
    let mut merged_domains = Vec::new();
    let mut invalid_faces = Vec::new();
    let mut representatives = (0..t.faces.len()).map(Some).collect::<Vec<_>>();
    for faces in members.values() {
        if faces.iter().any(|f| invalid.contains(&f.0)) {
            for f in faces {
                invalid_faces.push(*f);
                representatives[f.0] = None;
            }
        } else if faces.len() > 1 {
            let mut boundaries = darts.boundaries(faces, &selected, &mut workspace)?;
            if t.faces[faces[0].0].orientation == FaceOrientation::Reversed {
                for ring in &mut boundaries {
                    ring.reverse();
                    for edge in ring {
                        edge.orientation = walk::opposite(edge.orientation);
                    }
                }
            }
            for f in faces {
                representatives[f.0] = Some(faces[0].0);
            }
            merged_domains.push(BRepErasedFaceDomain {
                sources: faces.clone(),
                boundaries,
            });
        }
    }
    let shells = shells::partition(t, &representatives, &merged_domains)?;
    Ok(BRepEdgeErasePlan {
        erased_edges: selected.into_iter().collect(),
        invalid_faces,
        merged_domains,
        shells,
    })
}

fn compatible(
    t: &BRepTopology,
    a: usize,
    b: usize,
    winding: &mut BTreeMap<usize, bool>,
) -> Result<bool, Error> {
    let frame = |f: usize| {
        let SurfaceGeometry::Plane(p) = t.faces[f].surface else {
            return None;
        };
        let v = if t.faces[f].orientation == FaceOrientation::Forward {
            p.v_axis
        } else {
            -p.v_axis
        };
        Some([p.origin, p.u_axis, v])
    };
    let aligned = match (frame(a), frame(b)) {
        (Some(a), Some(b)) => {
            rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32(a, b)
                .map_err(|_| Error::InvalidTopology)?
        }
        _ => false,
    };
    if !aligned {
        return Ok(false);
    }
    // 同向Plane身份不能代替真实原外环方向；反向覆盖的两个面不归并。
    // 每个受选面只借原pcurve域求值一次，不为每条选中边重新离散原大环。
    for f in [a, b] {
        if let alloc::collections::btree_map::Entry::Vacant(entry) = winding.entry(f) {
            let area = crate::ExactParameterFaceDomain::from_topology(t, FaceId(f))
                .and_then(|d| {
                    d.outer
                        .signed_area_expansion(crate::PCurveDomainOptions::default())
                })
                .map_err(|_| Error::InvalidTopology)?;
            if area.sign() == 0 {
                return Err(Error::InvalidTopology);
            }
            entry.insert(area.sign() > 0);
        }
    }
    Ok(winding[&a] == winding[&b])
}
