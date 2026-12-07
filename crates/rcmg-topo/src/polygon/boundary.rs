//! 按左侧材料追踪净边界；不把两个仅在一点接触的材料强接成一个环。
use super::{classify, types::*};
use alloc::{collections::BTreeMap, vec, vec::Vec};
use rcmg_core::XY;
use rcmg_geometry::{AngularNearest2, Polygon2, winding_number};

pub(super) fn assemble(
    nodes: &[XY<f64>],
    edges: Vec<Atom>,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<PolygonSet, PolygonError> {
    let mut outgoing: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, e) in edges.iter().enumerate() {
        outgoing.entry(e.from).or_default().push(i);
    }
    let mut used = vec![false; edges.len()];
    let mut outers = Vec::new();
    let mut holes = Vec::new();
    for first in 0..edges.len() {
        if used[first] {
            continue;
        }
        let mut vertices = Vec::new();
        let mut sources = Vec::new();
        let mut at = first;
        loop {
            work.add(1)?;
            if used[at] {
                return Err(PolygonError::InvalidTopology);
            }
            used[at] = true;
            let e = &edges[at];
            vertices.push(nodes[e.from]);
            sources.push(e.sources.clone());
            if e.to == edges[first].from {
                break;
            }
            let mut first: Option<usize> = None;
            let mut picker: Option<AngularNearest2<usize>> = None;
            for &id in outgoing.get(&e.to).ok_or(PolygonError::InvalidTopology)? {
                work.add(1)?;
                if used[id] {
                    continue;
                }
                if let Some(best) = first {
                    // 普通单出口节点不做角计算；分叉复用Geometry中吸收的成熟旋向选择。
                    if picker.is_none() {
                        picker = Some(
                            AngularNearest2::new(
                                nodes[e.to],
                                nodes[e.from],
                                nodes[edges[best].to],
                                best,
                                true,
                            )
                            .map_err(|_| PolygonError::NumericResolution)?,
                        );
                    }
                    work.add(1)?;
                    picker
                        .as_mut()
                        .expect("已构造角查询")
                        .consider(nodes[edges[id].to], id)
                        .map_err(|_| PolygonError::NumericResolution)?;
                } else {
                    first = Some(id);
                }
            }
            at = picker
                .map(AngularNearest2::into_best)
                .or(first)
                .ok_or(PolygonError::InvalidTopology)?;
        }
        let signed = classify::area(&vertices)?;
        if signed == 0. {
            return Err(PolygonError::NumericResolution);
        }
        let ring = PolygonBoundary {
            polygon: Polygon2::new(vertices),
            sources,
        };
        if signed > 0. {
            outers.push((signed, ring))
        } else {
            holes.push(ring)
        }
    }
    let mut regions: Vec<_> = outers
        .iter()
        .map(|(_, r)| PolygonRegion {
            outer: r.clone(),
            holes: Vec::new(),
        })
        .collect();
    for hole in holes {
        let p = hole.polygon.vertices[0];
        let mut owner = None;
        for (index, (size, outer)) in outers.iter().enumerate() {
            work.add(outer.polygon.vertices.len())?;
            let contains = winding_number(
                [p.x, p.y],
                outer.polygon.vertices.iter().map(|v| [v.x, v.y]),
            )
            .map_err(|_| PolygonError::NumericResolution)?;
            if contains.count != 0 && owner.is_none_or(|(_, old)| size < &old) {
                owner = Some((index, *size));
            }
        }
        let (index, _) = owner.ok_or(PolygonError::InvalidTopology)?;
        regions[index].holes.push(hole);
    }
    Ok(PolygonSet {
        regions,
        work_units: work.count,
    })
}
