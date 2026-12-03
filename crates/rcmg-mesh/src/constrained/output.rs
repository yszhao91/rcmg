//! 原点/约束行直接投影；不按输出坐标找来源、不制造边或作者身份。
use super::{
    backend::{Prepared, key},
    *,
};
use alloc::vec::Vec;
use spade::Triangulation;

pub(super) fn collect<R: Clone, E>(
    prepared: &Prepared<R>,
    regions: &[Option<R>],
    limit: usize,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<PlanarConstrainedTriangle<R>>, PlanarConstraintWorkError<E>> {
    use PlanarConstraintError as Error;
    let mut output = Vec::new();
    output
        .try_reserve_exact(prepared.mesh.num_inner_faces().min(limit))
        .map_err(|_| Error::Allocation)?;
    for face in prepared.mesh.inner_faces() {
        work(1).map_err(PlanarConstraintWorkError::Stopped)?;
        let Some(region) = &regions[face.index()] else {
            continue;
        };
        if output.len() >= limit {
            return Err(Error::Capacity.into());
        }
        let vertices = face.vertices().map(|v| v.data().source);
        let mut sides: [Vec<PlanarConstraintUse>; 3] = core::array::from_fn(|_| Vec::new());
        for opposite in 0..3 {
            let a = vertices[(opposite + 1) % 3];
            let b = vertices[(opposite + 2) % 3];
            if let Some(fact) = prepared.facts.get(&key(a, b)) {
                work(fact.uses.len()).map_err(PlanarConstraintWorkError::Stopped)?;
                sides[opposite]
                    .try_reserve_exact(fact.uses.len())
                    .map_err(|_| Error::Allocation)?;
                sides[opposite].extend(fact.uses.iter().map(|entry| PlanarConstraintUse {
                    constraint: entry.constraint,
                    reversed: entry.reversed ^ (a > b),
                }));
            }
        }
        output.push(PlanarConstrainedTriangle {
            vertices,
            region: region.clone(),
            sides,
        });
    }
    if output.is_empty() {
        return Err(Error::EmptyMaterial.into());
    }
    Ok(output)
}
