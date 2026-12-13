//! 遍历同一Spade拓扑，所有几何坐标均由RCMG Geometry原结果提供。
use super::super::{DelaunayError, build::Work};
use super::{
    Voronoi, VoronoiCellKind, VoronoiDualEdge, VoronoiEdgeGeometry as Geometry, VoronoiError,
    VoronoiIncidence, VoronoiSnapshot,
};
use alloc::vec::Vec;
use rcmg_core::XY;
use rcmg_geometry::{Point2, PredicateSign, Triangle2, incircle_sign};
use spade::Triangulation;

impl Voronoi<'_> {
    /// 导出primal+dual同一修订。预算按原图记录加3/外心（点+两坐标包围）、
    /// 1/对偶边、2/单元（累计结束/种类）、1/有向引用；不是总内存/毫秒。
    pub fn snapshot(&self, max_records: usize) -> Result<VoronoiSnapshot, VoronoiError> {
        self.snapshot_with(max_records, |_| true)
    }
    /// 可在原图/外心/对偶/单元的公开记录之间取消，不返回部分图。
    pub fn snapshot_with(
        &self,
        max_records: usize,
        mut control: impl FnMut(usize) -> bool,
    ) -> Result<VoronoiSnapshot, VoronoiError> {
        let graph = self.graph;
        let primal = graph.snapshot_with(max_records, &mut control)?;
        let counts = [
            primal.points_m.len(),
            primal.source_ends.len(),
            primal.source_ids.len(),
            primal.edges.len(),
            primal.triangles.len(),
            primal.opposite_halfedges.len(),
            primal.hull.len(),
        ];
        let prefix = counts.into_iter().try_fold(0usize, |a, b| {
            a.checked_add(b).ok_or(DelaunayError::Capacity)
        })?;
        let f = primal.triangles.len();
        let e = primal.edges.len();
        let n = primal.points_m.len();
        let extra = f
            .checked_mul(3)
            .and_then(|x| e.checked_mul(3).and_then(|y| x.checked_add(y)))
            .and_then(|x| n.checked_mul(2).and_then(|y| x.checked_add(y)))
            .ok_or(DelaunayError::Capacity)?;
        if prefix
            .checked_add(extra)
            .is_none_or(|total| total > max_records)
            || e >= u32::MAX as usize
        {
            return Err(DelaunayError::Capacity.into());
        }
        let mut work = Work::new(max_records, &mut control);
        work.add(prefix)?;
        let mut out = VoronoiSnapshot {
            primal,
            vertices: Vec::with_capacity(f),
            dual_edges: Vec::with_capacity(e),
            cell_ends: Vec::with_capacity(n),
            cell_kinds: Vec::with_capacity(n),
            incidences: Vec::with_capacity(2 * e),
        };
        for (index, face) in graph.backend.inner_faces().enumerate() {
            work.add(3)?;
            if face.index() != index + 1 {
                return Err(DelaunayError::InconsistentState.into());
            }
            let [a, b, c] = face.vertices().map(|v| {
                let p = v.data().point_m;
                Point2::new(p.x, p.y)
            });
            out.vertices.push(
                Triangle2::new(a, b, c)
                    .circumcenter_checked()
                    .map_err(VoronoiError::Construction)?,
            );
        }
        for (index, edge) in graph.backend.undirected_edges().enumerate() {
            work.add(1)?;
            if edge.index() != index {
                return Err(DelaunayError::InconsistentState.into());
            }
            let dual = edge.as_voronoi_edge().as_directed();
            let from = dual
                .from()
                .as_delaunay_face()
                .map(|f| (f.index() - 1) as u32);
            let to = dual.to().as_delaunay_face().map(|f| (f.index() - 1) as u32);
            let d = dual.direction_vector();
            let direction_m = XY::new(d.x, d.y);
            let geometry = match (from, to) {
                (Some(a), Some(b)) => Geometry::Segment { vertices: [a, b] },
                (Some(vertex), None) => Geometry::Ray {
                    vertex,
                    direction_m: -direction_m,
                },
                (None, Some(vertex)) => Geometry::Ray {
                    vertex,
                    direction_m,
                },
                (None, None) => {
                    let [a, b] = edge.vertices().map(|v| v.data().point_m);
                    Geometry::Line {
                        origin_m: XY::new(a.x * 0.5 + b.x * 0.5, a.y * 0.5 + b.y * 0.5),
                        direction_m,
                    }
                }
            };
            let zero_length = if let (Some(a), Some(b)) = (from, to) {
                let first = out.primal.triangles[a as usize];
                let second = out.primal.triangles[b as usize];
                let other = *second
                    .iter()
                    .find(|v| !first.contains(v))
                    .ok_or(DelaunayError::InconsistentState)?;
                let p = |v: u32| {
                    let p = out.primal.points_m[v as usize];
                    [p.x, p.y]
                };
                incircle_sign(p(first[0]), p(first[1]), p(first[2]), p(other))
                    .map_err(VoronoiError::Predicate)?
                    .sign
                    == PredicateSign::Zero
            } else {
                false
            };
            out.dual_edges.push(VoronoiDualEdge {
                primal_edge: index as u32,
                geometry,
                zero_length,
            });
        }
        for vertex in graph.backend.vertices() {
            work.add(2)?;
            let mut unbounded = false;
            for edge in vertex.out_edges() {
                work.add(1)?;
                unbounded |= edge.is_part_of_convex_hull();
                let index = edge.as_undirected().index();
                let base = edge.as_undirected().as_directed();
                // dual.from是原边左面，几何CCW单元边界朝向相反。
                // 后端direction_vector只保证平行，不能当成无限射线朝向。
                let canonical_reversed = match out.dual_edges[index].geometry {
                    Geometry::Segment { .. } => true,
                    Geometry::Ray { .. } => base.face().as_inner().is_some(),
                    Geometry::Line { .. } => false,
                };
                out.incidences.push(VoronoiIncidence {
                    edge: index as u32,
                    reversed: (edge.fix() != base.fix()) ^ canonical_reversed,
                });
            }
            out.cell_ends
                .push(u32::try_from(out.incidences.len()).map_err(|_| DelaunayError::Capacity)?);
            out.cell_kinds.push(if n == 1 {
                VoronoiCellKind::WholePlane
            } else if unbounded {
                VoronoiCellKind::Unbounded
            } else {
                VoronoiCellKind::Bounded
            });
        }
        work.add(0)?;
        Ok(out)
    }
}
