//! 沿同CDT相邻图传播原材料身份；内部Line不改变域，不逐三角射线扫环。
use super::{
    backend::{Prepared, key},
    *,
};
use alloc::{collections::VecDeque, vec, vec::Vec};
use spade::Triangulation;

struct Link<R> {
    to: usize,
    next: Option<usize>,
    regions: Option<[Option<R>; 2]>,
}
fn push<R>(
    heads: &mut [Option<usize>],
    links: &mut Vec<Link<R>>,
    from: usize,
    to: usize,
    regions: Option<[Option<R>; 2]>,
) {
    let next = heads[from];
    heads[from] = Some(links.len());
    links.push(Link { to, next, regions });
}

pub(super) fn assign<R: Clone + Eq, E>(
    prepared: &Prepared<R>,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<Option<R>>, PlanarConstraintWorkError<E>> {
    use PlanarConstraintError as Error;
    let mesh = &prepared.mesh;
    let mut heads = vec![None; mesh.num_all_faces()];
    let mut links = Vec::new();
    links
        .try_reserve_exact(
            mesh.num_undirected_edges()
                .checked_mul(2)
                .ok_or(Error::Capacity)?,
        )
        .map_err(|_| Error::Allocation)?;
    for undirected in mesh.undirected_edges() {
        work(1).map_err(PlanarConstraintWorkError::Stopped)?;
        let edge = undirected.as_directed();
        let a = edge.from().data().source;
        let b = edge.to().data().source;
        let mut regions = prepared
            .facts
            .get(&key(a, b))
            .and_then(|f| f.regions.clone());
        if let (true, Some(pair)) = (a > b, &mut regions) {
            pair.swap(0, 1);
        }
        let left = edge.face().index();
        let right = edge.rev().face().index();
        let reverse = regions.as_ref().map(|p| [p[1].clone(), p[0].clone()]);
        push(&mut heads, &mut links, left, right, regions);
        push(&mut heads, &mut links, right, left, reverse);
    }
    let mut labels = vec![None; mesh.num_all_faces()];
    let outside = mesh.outer_face().index();
    labels[outside] = Some(None);
    let mut queue = VecDeque::from([outside]);
    while let Some(from) = queue.pop_front() {
        let current = labels[from]
            .as_ref()
            .ok_or(Error::ConflictingRegions)?
            .clone();
        let mut next = heads[from];
        while let Some(at) = next {
            work(1).map_err(PlanarConstraintWorkError::Stopped)?;
            let link = &links[at];
            next = link.next;
            let target = if let Some([left, right]) = &link.regions {
                if current != *left {
                    return Err(Error::ConflictingRegions.into());
                }
                right.clone()
            } else {
                current.clone()
            };
            match &labels[link.to] {
                Some(previous) if previous != &target => {
                    return Err(Error::ConflictingRegions.into());
                }
                Some(_) => {}
                None => {
                    labels[link.to] = Some(target);
                    queue.push_back(link.to);
                }
            }
        }
    }
    labels
        .into_iter()
        .map(|v| v.ok_or_else(|| Error::ConflictingRegions.into()))
        .collect()
}
