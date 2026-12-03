//! Spade是唯一CDT正文；输入身份、原子约束与来源合并由中性合同核实。
use super::route::{ConstraintExclusion, ConstraintRoute};
use super::*;
use alloc::{collections::BTreeMap, vec::Vec};
use spade::{ConstrainedDelaunayTriangulation, HasPosition, Point2, Triangulation};

#[path = "insertion.rs"]
mod insertion;

pub(super) struct Node {
    point: Point2<f64>,
    pub(super) source: usize,
}
impl HasPosition for Node {
    type Scalar = f64;
    fn position(&self) -> Point2<f64> {
        self.point
    }
}
pub(super) type Cdt = ConstrainedDelaunayTriangulation<Node>;
pub(super) type Key = [usize; 2];
pub(super) fn key(a: usize, b: usize) -> Key {
    [a.min(b), a.max(b)]
}

pub(super) struct Fact<R> {
    // 相对key[0]→key[1]；完整域声明不能由重复行last-wins。
    pub(super) regions: Option<[Option<R>; 2]>,
    pub(super) uses: Vec<PlanarConstraintUse>,
}
pub(crate) struct Prepared<R> {
    pub(super) mesh: Cdt,
    pub(super) facts: BTreeMap<Key, Fact<R>>,
}

pub(super) fn prepare<R: Clone + Eq, E>(
    points: &[[f64; 2]],
    constraints: &[PlanarConstraint<R>],
    limits: PlanarConstraintLimits,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Prepared<R>, PlanarConstraintWorkError<E>> {
    match prepare_routed(points, constraints, limits, false, work)? {
        ConstraintRoute::Ready(prepared) => Ok(prepared),
        // 严格公共入口不会降级；保留每一种旧错误分类。
        ConstraintRoute::NotApplicable(reason) => Err(match reason {
            ConstraintExclusion::RepeatedPoint => PlanarConstraintError::DuplicateVertex,
            ConstraintExclusion::CoordinateRange => PlanarConstraintError::InvalidVertex,
            ConstraintExclusion::NonAtomicConstraint => PlanarConstraintError::NonAtomicConstraint,
            ConstraintExclusion::CrossingConstraint => PlanarConstraintError::CrossingConstraint,
        }
        .into()),
    }
}

/// 两个入口共用准备正文；仅多孔环允许明确的、执行前可证的资格不适用。
pub(super) fn prepare_routed<R: Clone + Eq, E>(
    points: &[[f64; 2]],
    constraints: &[PlanarConstraint<R>],
    limits: PlanarConstraintLimits,
    polygon_route: bool,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<ConstraintRoute<Prepared<R>>, PlanarConstraintWorkError<E>> {
    use PlanarConstraintError as Error;
    if points.len() > limits.max_vertices
        || constraints.len() > limits.max_constraints
        || points.len() > u32::MAX as usize
    {
        return Err(Error::Capacity.into());
    }
    if points.len() < 3 {
        return Err(Error::InvalidVertex.into());
    }
    // 批级拆分准备成本；不逐点计时，具体工作检查仍由插点Owner负责。
    let points_trace = rcmg_core::diagnostics::stage("cdt-prepare-points");
    let (mut mesh, handles) = match insertion::prepare(points, polygon_route, work)? {
        ConstraintRoute::Ready(prepared) => prepared,
        ConstraintRoute::NotApplicable(reason) => {
            return Ok(ConstraintRoute::NotApplicable(reason));
        }
    };
    drop(points_trace);
    let constraints_trace = rcmg_core::diagnostics::stage("cdt-prepare-constraints");
    let mut facts = BTreeMap::<Key, Fact<R>>::new();
    for (constraint, input) in constraints.iter().enumerate() {
        work(1).map_err(PlanarConstraintWorkError::Stopped)?;
        let [a, b] = input.vertices;
        if a == b || a >= points.len() || b >= points.len() {
            return Err(Error::InvalidConstraint.into());
        }
        if polygon_route
            && let Some(reason) =
                super::qualification::constraint(&mesh, handles[a], handles[b], work)?
        {
            return Ok(ConstraintRoute::NotApplicable(reason));
        }
        // 此安全入口不跳过冲突，也不使用精度有警告的add_constraint_and_split。
        let edges = mesh.try_add_constraint(handles[a], handles[b]);
        if edges.is_empty() {
            return Err(Error::CrossingConstraint.into());
        }
        if edges.len() != 1 {
            return Err(Error::NonAtomicConstraint.into());
        }
        let edge = mesh.directed_edge(edges[0]);
        if [edge.from().data().source, edge.to().data().source] != [a, b] {
            return Err(Error::NonAtomicConstraint.into());
        }
        let mut regions = input.regions.clone();
        if let (true, Some(pair)) = (a > b, &mut regions) {
            pair.swap(0, 1);
        }
        let entry = facts.entry(key(a, b)).or_insert_with(|| Fact {
            regions: None,
            uses: Vec::new(),
        });
        if let Some(pair) = regions {
            if entry
                .regions
                .as_ref()
                .is_some_and(|previous| previous != &pair)
            {
                return Err(Error::ConflictingRegions.into());
            }
            entry.regions = Some(pair);
        }
        entry.uses.try_reserve(1).map_err(|_| Error::Allocation)?;
        entry.uses.push(PlanarConstraintUse {
            constraint,
            reversed: a > b,
        });
    }
    drop(constraints_trace);
    Ok(ConstraintRoute::Ready(Prepared { mesh, facts }))
}
